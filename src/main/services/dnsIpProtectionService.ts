import net from 'node:net';
import { ActionResult, SystemStateSnapshot, VpnStatus } from '../../shared/types';
import {
  queryRegistryValue,
  restoreRegistryEntry,
  runExe,
  setRegistryValue
} from '../utils/windowsExec';
import { LoggingService } from './loggingService';
import { StateStoreService } from './stateStoreService';

const DNS_CLIENT_POLICY_KEY = 'HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows NT\\DNSClient';
const DNS_RULE_PREFIX = 'GeoShield_DNS_';
const IPV6_RULE_NAME = 'GeoShield_IPv6_Block_Outbound';

/**
 * OS-level DNS & IPv6 Leak Prevention for Windows 10/11.
 *
 * 1. Disables Windows Smart Multi-Homed Name Resolution (DisableSmartNameResolution = 1),
 *    which otherwise sends parallel DNS queries over physical Wi-Fi/Ethernet adapters
 *    even when a VPN tunnel is active.
 * 2. Adds Windows Firewall outbound rules blocking TCP/UDP port 53 originating from
 *    physical non-VPN adapter IPs so DNS can ONLY leave through the VPN interface.
 * 3. Optionally blocks outbound global-unicast IPv6 (2000::/3) when connected to an
 *    IPv4-only VPN tunnel so IPv6 traffic cannot leak around the VPN.
 * 4. Flushes the Windows DNS resolver cache immediately.
 *
 * REQUIRES Administrator privileges.
 */
export class DnsIpProtectionService {
  private readonly logger: LoggingService;
  private readonly store: StateStoreService;

  constructor(logger: LoggingService, store: StateStoreService) {
    this.logger = logger;
    this.store = store;
  }

  public async isSmartMultiHomedDisabled(): Promise<boolean> {
    if (process.platform !== 'win32') return false;
    const entry = await queryRegistryValue(DNS_CLIENT_POLICY_KEY, 'DisableSmartNameResolution');
    return entry.existed && entry.valueData === '1';
  }

  public async enable(
    blockIpv6Leak: boolean,
    vpnStatus: VpnStatus,
    isAdmin: boolean,
    snapshot: SystemStateSnapshot
  ): Promise<ActionResult> {
    if (process.platform !== 'win32') {
      return { ok: false, message: 'DNS/IP leak protection is only supported on Windows.' };
    }

    if (!isAdmin) {
      this.logger.warn(
        'DNS/IP',
        'Administrator privileges are required to enforce DNS & IPv6 leak firewall rules.'
      );
      return {
        ok: false,
        requiresAdmin: true,
        message: 'Run GeoShield as Administrator to enable OS-level DNS & IPv6 leak protection.'
      };
    }

    // 1. Disable Smart Multi-Homed Name Resolution
    const smhnrBackup = await queryRegistryValue(DNS_CLIENT_POLICY_KEY, 'DisableSmartNameResolution');
    this.store.addRegistryBackupOnce(snapshot, smhnrBackup);
    const regRes = await setRegistryValue(
      DNS_CLIENT_POLICY_KEY,
      'DisableSmartNameResolution',
      'REG_DWORD',
      '1'
    );
    if (regRes.ok) {
      this.logger.success('DNS', 'Disabled Windows Smart Multi-Homed Name Resolution (prevents parallel NIC DNS leaks).');
    }

    // 2. Remove stale GeoShield DNS/IPv6 firewall rules before recreating for current NICs
    await this.removeFirewallRules(snapshot);

    // 3. Block outbound DNS (UDP + TCP port 53) on physical non-VPN local IPs when VPN is active
    if (vpnStatus.connected) {
      let blockedNicIps = 0;
      for (const adapter of vpnStatus.physicalAdapters) {
        for (const ip of adapter.ipv4Addresses) {
          if (net.isIP(ip) !== 4) continue;
          for (const proto of ['UDP', 'TCP']) {
            const ruleName = `${DNS_RULE_PREFIX}Block_${proto}_${ip.replace(/\./g, '_')}`;
            const fwRes = await runExe('netsh.exe', [
              'advfirewall',
              'firewall',
              'add',
              'rule',
              `name=${ruleName}`,
              'dir=out',
              'action=block',
              `protocol=${proto}`,
              `localip=${ip}`,
              'remoteport=53',
              'profile=any',
              'enable=yes'
            ]);
            if (fwRes.ok) {
              this.store.addFirewallRuleName(snapshot, ruleName);
            }
          }
          blockedNicIps++;
        }
      }
      this.logger.success(
        'DNS',
        `Forced DNS through VPN (${vpnStatus.adapterName}): blocked non-VPN DNS on ${blockedNicIps} physical IP(s).`
      );
    } else {
      this.logger.warn(
        'DNS',
        'VPN is not currently connected — Smart Multi-Homed disabled, but non-VPN DNS block deferred until VPN connects so internet is not broken.'
      );
    }

    // 4. Block global IPv6 outbound traffic if requested and VPN lacks IPv6
    if (blockIpv6Leak && (!vpnStatus.connected || !vpnStatus.vpnIpv6)) {
      const ipv6Res = await runExe('netsh.exe', [
        'advfirewall',
        'firewall',
        'add',
        'rule',
        `name=${IPV6_RULE_NAME}`,
        'dir=out',
        'action=block',
        'protocol=any',
        'remoteip=2000::/3',
        'profile=any',
        'enable=yes'
      ]);
      if (ipv6Res.ok) {
        this.store.addFirewallRuleName(snapshot, IPV6_RULE_NAME);
        this.logger.success('IPv6', 'Blocked outbound global IPv6 (2000::/3) to prevent IPv6 leaks.');
      } else {
        this.logger.warn('IPv6', `Could not add IPv6 firewall rule: ${ipv6Res.stderr || ipv6Res.stdout}`);
      }
    }

    // 5. Flush Windows DNS cache
    await runExe('ipconfig.exe', ['/flushdns']);
    this.logger.info('DNS', 'Flushed Windows DNS resolver cache.');

    return { ok: true, message: 'DNS & IPv6 leak protection applied.' };
  }

  public async removeFirewallRules(snapshot: SystemStateSnapshot): Promise<void> {
    const toRemove = snapshot.createdFirewallRules.filter(
      (r) => r.startsWith(DNS_RULE_PREFIX) || r === IPV6_RULE_NAME
    );
    for (const ruleName of toRemove) {
      await runExe('netsh.exe', ['advfirewall', 'firewall', 'delete', 'rule', `name=${ruleName}`]);
    }
    snapshot.createdFirewallRules = snapshot.createdFirewallRules.filter(
      (r) => !r.startsWith(DNS_RULE_PREFIX) && r !== IPV6_RULE_NAME
    );
  }

  public async disableAndRestore(snapshot: SystemStateSnapshot, isAdmin: boolean): Promise<void> {
    if (process.platform !== 'win32' || !isAdmin) return;

    await this.removeFirewallRules(snapshot);

    for (const entry of snapshot.registryBackups) {
      if (entry.keyPath.toUpperCase() === DNS_CLIENT_POLICY_KEY.toUpperCase()) {
        await restoreRegistryEntry(entry);
      }
    }

    await runExe('ipconfig.exe', ['/flushdns']);
    this.logger.info('DNS/IP', 'Removed DNS/IPv6 firewall rules and restored Windows DNSClient policy.');
  }
}
