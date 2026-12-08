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

    // Parallelize backup query + stale rule removal
    const [smhnrBackup] = await Promise.all([
      queryRegistryValue(DNS_CLIENT_POLICY_KEY, 'DisableSmartNameResolution'),
      this.removeFirewallRules(snapshot)
    ]);
    this.store.addRegistryBackupOnce(snapshot, smhnrBackup);

    const ops: Promise<unknown>[] = [
      setRegistryValue(DNS_CLIENT_POLICY_KEY, 'DisableSmartNameResolution', 'REG_DWORD', '1')
    ];

    if (vpnStatus.connected) {
      for (const adapter of vpnStatus.physicalAdapters) {
        for (const ip of adapter.ipv4Addresses) {
          if (net.isIP(ip) !== 4) continue;
          for (const proto of ['UDP', 'TCP']) {
            const ruleName = `${DNS_RULE_PREFIX}Block_${proto}_${ip.replace(/\./g, '_')}`;
            ops.push(
              runExe('netsh.exe', [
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
              ]).then((fwRes) => {
                if (fwRes.ok) this.store.addFirewallRuleName(snapshot, ruleName);
              })
            );
          }
        }
      }
    }

    if (blockIpv6Leak && (!vpnStatus.connected || !vpnStatus.vpnIpv6)) {
      ops.push(
        runExe('netsh.exe', [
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
        ]).then((ipv6Res) => {
          if (ipv6Res.ok) this.store.addFirewallRuleName(snapshot, IPV6_RULE_NAME);
        })
      );
    }

    ops.push(runExe('ipconfig.exe', ['/flushdns']));
    await Promise.all(ops);
    this.logger.success('DNS/IP', 'DNS & IPv6 leak protection active.');

    return { ok: true, message: 'DNS & IPv6 leak protection applied.' };
  }

  public async removeFirewallRules(snapshot: SystemStateSnapshot): Promise<void> {
    const toRemove = snapshot.createdFirewallRules.filter(
      (r) => r.startsWith(DNS_RULE_PREFIX) || r === IPV6_RULE_NAME
    );
    await Promise.all(
      toRemove.map((ruleName) =>
        runExe('netsh.exe', ['advfirewall', 'firewall', 'delete', 'rule', `name=${ruleName}`])
      )
    );
    snapshot.createdFirewallRules = snapshot.createdFirewallRules.filter(
      (r) => !r.startsWith(DNS_RULE_PREFIX) && r !== IPV6_RULE_NAME
    );
  }

  public async disableAndRestore(snapshot: SystemStateSnapshot, isAdmin: boolean): Promise<void> {
    if (process.platform !== 'win32' || !isAdmin) return;

    await Promise.all([
      this.removeFirewallRules(snapshot),
      ...snapshot.registryBackups
        .filter((e) => e.keyPath.toUpperCase() === DNS_CLIENT_POLICY_KEY.toUpperCase())
        .map((e) => restoreRegistryEntry(e)),
      runExe('ipconfig.exe', ['/flushdns'])
    ]);

    this.logger.info('DNS/IP', 'Removed DNS/IPv6 firewall rules and restored DNS policy.');
  }
}
