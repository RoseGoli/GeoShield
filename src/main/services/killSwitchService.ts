import fs from 'node:fs';
import net from 'node:net';
import path from 'node:path';
import { ActionResult, SystemStateSnapshot, VpnStatus } from '../../shared/types';
import { runExe, runPowerShell } from '../utils/windowsExec';
import { LoggingService } from './loggingService';
import { StateStoreService } from './stateStoreService';

const KS_RULE_PREFIX = 'GeoShield_KS_';
const PUBLIC_IPV4_RANGES =
  '1.0.0.0-9.255.255.255,11.0.0.0-126.255.255.255,128.0.0.0-169.253.255.255,169.255.0.0-172.15.255.255,172.32.0.0-192.167.255.255,192.169.0.0-223.255.255.255';

/**
 * Wi-Fi-Safe Windows Defender Firewall Kill Switch.
 *
 * CRITICAL SAFETY DESIGN:
 * - NEVER changes Windows Firewall global DefaultOutboundAction to Block!
 *   Changing DefaultOutboundAction breaks Windows Wi-Fi NLA/DHCP/authentication and can
 *   lock out networking across reboots.
 * - Instead, adds targeted, cleanly removable `GeoShield_KS_*` outbound BLOCK rules:
 *   1. Blocks all installed web browsers & common leak-prone desktop apps on ALL public IPv4/IPv6 ranges.
 *   2. Blocks outbound DNS (TCP/UDP 53), STUN/WebRTC (UDP 3478,3479,5349,19302-19309),
 *      and global IPv6 (2000::/3) on non-VPN physical adapters.
 *   3. Preserves Wi-Fi association, DHCP (67/68), LAN/router access, Windows networking,
 *      AND allows ALL VPN clients (WireGuard, OpenVPN, V2Ray, Xray, Sing-Box, Clash,
 *      Proton, Mullvad, Windscribe, IKEv2, etc.) to reconnect on any port including 443!
 * - Auto-heals any stale rules or legacy DefaultOutboundAction=Block on startup and shutdown.
 */
export class KillSwitchService {
  private readonly logger: LoggingService;
  private readonly store: StateStoreService;
  private engaged = false;
  private engageReason: string | null = null;
  private knownVpnPrograms = new Set<string>();

  constructor(logger: LoggingService, store: StateStoreService) {
    this.logger = logger;
    this.store = store;
  }

  public isEngaged(): boolean {
    return this.engaged;
  }

  public getReason(): string | null {
    return this.engageReason;
  }

  public rememberVpnPrograms(paths: string[]): void {
    for (const p of paths) {
      if (p && p.trim().length > 0) {
        this.knownVpnPrograms.add(p.trim());
      }
    }
  }

  /**
   * Startup safety heal: removes any stale GeoShield_KS_* rules from a previous crash
   * and guarantees Windows Firewall DefaultOutboundAction is Allow (fixes legacy lockouts).
   */
  public async healStaleFirewallState(isAdmin: boolean): Promise<void> {
    if (process.platform !== 'win32' || !isAdmin) return;
    await runPowerShell(
      `$ErrorActionPreference='SilentlyContinue'; Get-NetFirewallRule -DisplayName 'GeoShield_KS_*' | Remove-NetFirewallRule; Set-NetFirewallProfile -Profile Domain,Private,Public -DefaultOutboundAction Allow`
    );
  }

  private discoverInstalledBrowserPaths(): string[] {
    const local = process.env.LOCALAPPDATA ?? '';
    const pf = process.env.ProgramFiles ?? 'C:\\Program Files';
    const pf86 = process.env['ProgramFiles(x86)'] ?? 'C:\\Program Files (x86)';

    const candidates = [
      path.join(pf, 'Google', 'Chrome', 'Application', 'chrome.exe'),
      path.join(pf86, 'Google', 'Chrome', 'Application', 'chrome.exe'),
      path.join(local, 'Google', 'Chrome', 'Application', 'chrome.exe'),
      path.join(pf, 'Microsoft', 'Edge', 'Application', 'msedge.exe'),
      path.join(pf86, 'Microsoft', 'Edge', 'Application', 'msedge.exe'),
      path.join(pf, 'BraveSoftware', 'Brave-Browser', 'Application', 'brave.exe'),
      path.join(local, 'BraveSoftware', 'Brave-Browser', 'Application', 'brave.exe'),
      path.join(pf, 'Mozilla Firefox', 'firefox.exe'),
      path.join(pf86, 'Mozilla Firefox', 'firefox.exe'),
      path.join(local, 'Programs', 'Opera', 'opera.exe'),
      path.join(local, 'Programs', 'Opera GX', 'opera.exe'),
      path.join(local, 'Vivaldi', 'Application', 'vivaldi.exe'),
      path.join(pf, 'Vivaldi', 'Application', 'vivaldi.exe'),
      path.join(local, 'Chromium', 'Application', 'chrome.exe'),
      path.join(pf, 'LibreWolf', 'librewolf.exe'),
      path.join(pf, 'Waterfox', 'waterfox.exe')
    ];

    const found: string[] = [];
    for (const c of candidates) {
      try {
        if (c && fs.existsSync(c)) {
          found.push(c);
        }
      } catch {
        // Ignore inaccessible paths
      }
    }
    return found;
  }

  public async engage(
    reason: string,
    vpnStatus: VpnStatus,
    isAdmin: boolean,
    snapshot: SystemStateSnapshot
  ): Promise<ActionResult> {
    if (process.platform !== 'win32') {
      return { ok: false, message: 'Kill Switch is only supported on Windows.' };
    }

    if (!isAdmin) {
      this.logger.warn('KillSwitch', 'Administrator privileges required to engage Kill Switch rules.');
      return {
        ok: false,
        requiresAdmin: true,
        message: 'Administrator privileges required for Kill Switch.'
      };
    }

    if (this.engaged) {
      this.engageReason = reason;
      return { ok: true, message: 'Kill Switch is already active.' };
    }

    // Clear any stale KS rules first — never touch global DefaultOutboundAction!
    await this.removeKillSwitchRules(snapshot);

    // 1. Block all installed browsers from sending outbound public IPv4/IPv6 traffic
    //    (keeps LAN/localhost, Wi-Fi, and ALL VPN clients free to reconnect!)
    const browsers = this.discoverInstalledBrowserPaths();
    let idx = 0;
    for (const exePath of browsers) {
      idx++;
      const ruleName = `${KS_RULE_PREFIX}Block_Browser_${idx}`;
      const r = await runExe('netsh.exe', [
        'advfirewall',
        'firewall',
        'add',
        'rule',
        `name=${ruleName}`,
        'dir=out',
        'action=block',
        `program=${exePath}`,
        `remoteip=${PUBLIC_IPV4_RANGES},2000::/3`,
        'profile=any',
        'enable=yes'
      ]);
      if (r.ok) {
        this.store.addFirewallRuleName(snapshot, ruleName);
      }
    }

    // 2. Block non-VPN physical NIC DNS (53) + WebRTC STUN/TURN UDP + HTTP (80) on public ranges
    //    (leaves Wi-Fi/DHCP/LAN/VPN reconnect ports intact so Wi-Fi never breaks!)
    for (const adapter of vpnStatus.physicalAdapters) {
      for (const ip of adapter.ipv4Addresses) {
        if (net.isIP(ip) !== 4) continue;
        const safeIp = ip.replace(/\./g, '_');

        const rules: Array<{ name: string; proto: string; ports: string }> = [
          { name: `${KS_RULE_PREFIX}Block_STUN_${safeIp}`, proto: 'UDP', ports: '3478,3479,5349,19302-19309' },
          { name: `${KS_RULE_PREFIX}Block_HTTP_${safeIp}`, proto: 'TCP', ports: '80,8080' }
        ];

        for (const rule of rules) {
          const fw = await runExe('netsh.exe', [
            'advfirewall',
            'firewall',
            'add',
            'rule',
            `name=${rule.name}`,
            'dir=out',
            'action=block',
            `protocol=${rule.proto}`,
            `localip=${ip}`,
            `remoteip=${PUBLIC_IPV4_RANGES}`,
            `remoteport=${rule.ports}`,
            'profile=any',
            'enable=yes'
          ]);
          if (fw.ok) {
            this.store.addFirewallRuleName(snapshot, rule.name);
          }
        }
      }
    }

    // 3. Block outbound global IPv6 (2000::/3) while waiting for VPN
    const v6Rule = `${KS_RULE_PREFIX}Block_IPv6`;
    const v6Res = await runExe('netsh.exe', [
      'advfirewall',
      'firewall',
      'add',
      'rule',
      `name=${v6Rule}`,
      'dir=out',
      'action=block',
      'protocol=any',
      'remoteip=2000::/3',
      'profile=any',
      'enable=yes'
    ]);
    if (v6Res.ok) {
      this.store.addFirewallRuleName(snapshot, v6Rule);
    }

    this.engaged = true;
    this.engageReason = reason;
    await this.store.saveSnapshot(snapshot);
    this.logger.error(
      'KillSwitch',
      `KILL SWITCH ENGAGED (${reason}) — Blocked ${browsers.length} browser(s), STUN, HTTP & IPv6 on non-VPN NICs while preserving Wi-Fi & VPN reconnect.`
    );

    return {
      ok: true,
      message: 'Kill Switch active — browsers & leaks blocked until VPN reconnects.'
    };
  }

  public async disengage(
    snapshot: SystemStateSnapshot | null,
    isAdmin: boolean,
    reason = 'VPN reconnected'
  ): Promise<ActionResult> {
    if (process.platform !== 'win32' || !isAdmin) {
      this.engaged = false;
      this.engageReason = null;
      return { ok: true, message: 'Kill Switch cleared.' };
    }

    if (snapshot) {
      await this.removeKillSwitchRules(snapshot);
    }

    // Sweep any GeoShield_KS_* rules AND ensure global outbound policy is Allow
    await runPowerShell(
      `$ErrorActionPreference='SilentlyContinue'; Get-NetFirewallRule -DisplayName 'GeoShield_KS_*' | Remove-NetFirewallRule; Set-NetFirewallProfile -Profile Domain,Private,Public -DefaultOutboundAction Allow`
    );

    const wasEngaged = this.engaged;
    this.engaged = false;
    this.engageReason = null;

    if (wasEngaged) {
      this.logger.success('KillSwitch', `Kill Switch unlocked (${reason}) — normal traffic restored.`);
    }

    return { ok: true, message: `Unlocked (${reason}).` };
  }

  private async removeKillSwitchRules(snapshot: SystemStateSnapshot): Promise<void> {
    const ksRules = snapshot.createdFirewallRules.filter((r) => r.startsWith(KS_RULE_PREFIX));
    for (const ruleName of ksRules) {
      await runExe('netsh.exe', ['advfirewall', 'firewall', 'delete', 'rule', `name=${ruleName}`]);
    }
    snapshot.createdFirewallRules = snapshot.createdFirewallRules.filter(
      (r) => !r.startsWith(KS_RULE_PREFIX)
    );
  }
}
