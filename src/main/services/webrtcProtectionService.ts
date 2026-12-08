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

const CHROMIUM_POLICY_KEYS = [
  { browser: 'Google Chrome', key: 'HKLM\\SOFTWARE\\Policies\\Google\\Chrome' },
  { browser: 'Microsoft Edge', key: 'HKLM\\SOFTWARE\\Policies\\Microsoft\\Edge' },
  { browser: 'Brave', key: 'HKLM\\SOFTWARE\\Policies\\BraveSoftware\\Brave' }
];

const FIREFOX_PREF_KEY = 'HKLM\\SOFTWARE\\Policies\\Mozilla\\Firefox\\Preferences';
const STUN_UDP_PORTS = '3478,3479,5349,19302-19309';
const RULE_PREFIX = 'GeoShield_WebRTC_';

/**
 * OS-level WebRTC IP Leak Prevention combining two complementary layers:
 * 1. Official Windows Browser Enterprise Policies (Chrome, Edge, Brave, Firefox)
 *    setting WebRtcIPHandling = "disable_non_proxied_udp" (Strict) or
 *    "default_public_interface_only" (VPN-only). Eliminates local LAN & secondary NIC
 *    ICE candidate leaks inside browsers without requiring a browser extension.
 * 2. Windows Defender Firewall outbound rules blocking UDP STUN/TURN traffic on
 *    physical non-VPN local IP addresses (or globally in Strict Mode), stopping native
 *    desktop apps (Electron, Discord, etc.) from leaking real IPs over STUN.
 *
 * REQUIRES Administrator privileges.
 */
export class WebRtcProtectionService {
  private readonly logger: LoggingService;
  private readonly store: StateStoreService;

  constructor(logger: LoggingService, store: StateStoreService) {
    this.logger = logger;
    this.store = store;
  }

  public async enable(
    strictMode: boolean,
    vpnStatus: VpnStatus,
    isAdmin: boolean,
    snapshot: SystemStateSnapshot
  ): Promise<ActionResult> {
    if (process.platform !== 'win32') {
      return { ok: false, message: 'OS WebRTC protection is only supported on Windows.' };
    }

    if (!isAdmin) {
      this.logger.warn(
        'WebRTC',
        'Administrator privileges are required to apply Windows Firewall rules and Browser WebRTC policies.'
      );
      return {
        ok: false,
        requiresAdmin: true,
        message: 'Run GeoShield as Administrator to enable OS-level WebRTC protection.'
      };
    }

    // Layer 1: Browser OS Enterprise Policies (parallelized for speed)
    const policyValue = strictMode ? 'disable_non_proxied_udp' : 'default_public_interface_only';
    const backups = await Promise.all([
      ...CHROMIUM_POLICY_KEYS.map((t) => queryRegistryValue(t.key, 'WebRtcIPHandling')),
      queryRegistryValue(FIREFOX_PREF_KEY, 'media.peerconnection.ice.default_address_only'),
      queryRegistryValue(FIREFOX_PREF_KEY, 'media.peerconnection.ice.no_host')
    ]);
    for (const b of backups) {
      this.store.addRegistryBackupOnce(snapshot, b);
    }

    await Promise.all([
      ...CHROMIUM_POLICY_KEYS.map((t) => setRegistryValue(t.key, 'WebRtcIPHandling', 'REG_SZ', policyValue)),
      setRegistryValue(FIREFOX_PREF_KEY, 'media.peerconnection.ice.default_address_only', 'REG_DWORD', '1'),
      setRegistryValue(FIREFOX_PREF_KEY, 'media.peerconnection.ice.no_host', 'REG_DWORD', '1'),
      this.removeFirewallRules(snapshot)
    ]);

    // Layer 2: Windows Firewall STUN/TURN Rules
    if (strictMode || !vpnStatus.connected) {
      const ruleName = `${RULE_PREFIX}Block_STUN_Global`;
      const fwRes = await runExe('netsh.exe', [
        'advfirewall',
        'firewall',
        'add',
        'rule',
        `name=${ruleName}`,
        'dir=out',
        'action=block',
        'protocol=UDP',
        `remoteport=${STUN_UDP_PORTS}`,
        'profile=any',
        'enable=yes'
      ]);
      if (fwRes.ok) {
        this.store.addFirewallRuleName(snapshot, ruleName);
      }
    } else {
      const fwOps: Promise<void>[] = [];
      for (const adapter of vpnStatus.physicalAdapters) {
        for (const ip of adapter.ipv4Addresses) {
          if (net.isIP(ip) !== 4) continue;
          const safeName = `${RULE_PREFIX}Block_STUN_Physical_${ip.replace(/\./g, '_')}`;
          fwOps.push(
            runExe('netsh.exe', [
              'advfirewall',
              'firewall',
              'add',
              'rule',
              `name=${safeName}`,
              'dir=out',
              'action=block',
              'protocol=UDP',
              `localip=${ip}`,
              `remoteport=${STUN_UDP_PORTS}`,
              'profile=any',
              'enable=yes'
            ]).then((fwRes) => {
              if (fwRes.ok) this.store.addFirewallRuleName(snapshot, safeName);
            })
          );
        }
      }
      await Promise.all(fwOps);
    }

    this.logger.success('WebRTC', `WebRTC protection enabled (${policyValue}).`);

    return {
      ok: true,
      message: strictMode
        ? 'Strict WebRTC leak protection enabled (Browser Policies + Global STUN Firewall).'
        : 'WebRTC leak protection enabled (Browser Policies + VPN-Scoped STUN Firewall).'
    };
  }

  public async isPolicyActive(): Promise<boolean> {
    if (process.platform !== 'win32') return false;
    const chrome = await queryRegistryValue(CHROMIUM_POLICY_KEYS[0].key, 'WebRtcIPHandling');
    const edge = await queryRegistryValue(CHROMIUM_POLICY_KEYS[1].key, 'WebRtcIPHandling');
    return chrome.existed || edge.existed;
  }

  public async removeFirewallRules(snapshot: SystemStateSnapshot): Promise<void> {
    const webRtcRules = snapshot.createdFirewallRules.filter((r) => r.startsWith(RULE_PREFIX));
    await Promise.all(
      webRtcRules.map((ruleName) =>
        runExe('netsh.exe', ['advfirewall', 'firewall', 'delete', 'rule', `name=${ruleName}`])
      )
    );
    snapshot.createdFirewallRules = snapshot.createdFirewallRules.filter(
      (r) => !r.startsWith(RULE_PREFIX)
    );
  }

  public async disableAndRestore(snapshot: SystemStateSnapshot, isAdmin: boolean): Promise<void> {
    if (process.platform !== 'win32' || !isAdmin) return;

    const targetKeys = new Set([
      ...CHROMIUM_POLICY_KEYS.map((k) => k.key.toUpperCase()),
      FIREFOX_PREF_KEY.toUpperCase()
    ]);

    await Promise.all([
      this.removeFirewallRules(snapshot),
      ...snapshot.registryBackups
        .filter((e) => targetKeys.has(e.keyPath.toUpperCase()))
        .map((e) => restoreRegistryEntry(e))
    ]);

    this.logger.info('WebRTC', 'Removed WebRTC firewall rules and restored browser policies.');
  }
}
