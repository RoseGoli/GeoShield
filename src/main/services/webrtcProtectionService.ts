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

    // Layer 1: Browser OS Enterprise Policies
    const policyValue = strictMode ? 'disable_non_proxied_udp' : 'default_public_interface_only';
    for (const target of CHROMIUM_POLICY_KEYS) {
      const backup = await queryRegistryValue(target.key, 'WebRtcIPHandling');
      this.store.addRegistryBackupOnce(snapshot, backup);
      const res = await setRegistryValue(target.key, 'WebRtcIPHandling', 'REG_SZ', policyValue);
      if (res.ok) {
        this.logger.info('WebRTC', `Applied ${target.browser} policy: WebRtcIPHandling = ${policyValue}.`);
      }
    }

    // Firefox Windows GPO policy for WebRTC ICE restriction
    const ffPrefsJson = JSON.stringify({
      'media.peerconnection.ice.default_address_only': { Value: true, Status: 'locked' },
      'media.peerconnection.ice.no_host': { Value: true, Status: 'locked' },
      ...(strictMode
        ? { 'media.peerconnection.ice.proxy_only_if_behind_proxy': { Value: true, Status: 'locked' } }
        : {})
    });
    const ffBackup = await queryRegistryValue(FIREFOX_PREF_KEY, 'GeoShieldWebRtc');
    this.store.addRegistryBackupOnce(snapshot, ffBackup);
    // Firefox expects individual preference values or Preferences JSON depending on version;
    // writing standard Preferences\media.peerconnection.* under HKLM\SOFTWARE\Policies\Mozilla\Firefox\Preferences
    const ffDefaultOnlyBackup = await queryRegistryValue(
      FIREFOX_PREF_KEY,
      'media.peerconnection.ice.default_address_only'
    );
    this.store.addRegistryBackupOnce(snapshot, ffDefaultOnlyBackup);
    await setRegistryValue(
      FIREFOX_PREF_KEY,
      'media.peerconnection.ice.default_address_only',
      'REG_DWORD',
      '1'
    );

    const ffNoHostBackup = await queryRegistryValue(
      FIREFOX_PREF_KEY,
      'media.peerconnection.ice.no_host'
    );
    this.store.addRegistryBackupOnce(snapshot, ffNoHostBackup);
    await setRegistryValue(FIREFOX_PREF_KEY, 'media.peerconnection.ice.no_host', 'REG_DWORD', '1');
    void ffPrefsJson;

    // Layer 2: Windows Firewall STUN/TURN Rules
    await this.removeFirewallRules(snapshot);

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
        this.logger.success(
          'WebRTC',
          strictMode
            ? `Strict Firewall rule enabled: blocked outbound STUN/TURN UDP (${STUN_UDP_PORTS}).`
            : `VPN disconnected — blocked outbound STUN/TURN UDP (${STUN_UDP_PORTS}) as fail-safe.`
        );
      } else {
        this.logger.error('WebRTC', `Failed to create firewall rule: ${fwRes.stderr || fwRes.stdout}`);
      }
    } else {
      // VPN is connected & non-strict mode: block STUN/TURN exclusively on physical non-VPN local IPs
      let createdCount = 0;
      for (const adapter of vpnStatus.physicalAdapters) {
        for (const ip of adapter.ipv4Addresses) {
          if (net.isIP(ip) !== 4) continue;
          const safeName = `${RULE_PREFIX}Block_STUN_Physical_${ip.replace(/\./g, '_')}`;
          const fwRes = await runExe('netsh.exe', [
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
          ]);
          if (fwRes.ok) {
            this.store.addFirewallRuleName(snapshot, safeName);
            createdCount++;
          }
        }
      }
      this.logger.success(
        'WebRTC',
        `VPN-only STUN firewall active: blocked STUN UDP on ${createdCount} physical interface IP(s); allowed via ${vpnStatus.adapterName}.`
      );
    }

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
    for (const ruleName of webRtcRules) {
      await runExe('netsh.exe', ['advfirewall', 'firewall', 'delete', 'rule', `name=${ruleName}`]);
    }
    snapshot.createdFirewallRules = snapshot.createdFirewallRules.filter(
      (r) => !r.startsWith(RULE_PREFIX)
    );
  }

  public async disableAndRestore(snapshot: SystemStateSnapshot, isAdmin: boolean): Promise<void> {
    if (process.platform !== 'win32' || !isAdmin) return;

    await this.removeFirewallRules(snapshot);

    const targetKeys = new Set([
      ...CHROMIUM_POLICY_KEYS.map((k) => k.key.toUpperCase()),
      FIREFOX_PREF_KEY.toUpperCase()
    ]);

    for (const entry of snapshot.registryBackups) {
      if (targetKeys.has(entry.keyPath.toUpperCase())) {
        await restoreRegistryEntry(entry);
      }
    }

    this.logger.info('WebRTC', 'Removed GeoShield WebRTC firewall rules and restored browser policies.');
  }
}
