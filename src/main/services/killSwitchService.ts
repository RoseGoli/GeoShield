import {
  ActionResult,
  FirewallProfileBackup,
  SystemStateSnapshot
} from '../../shared/types';
import { runExe, runPowerShell } from '../utils/windowsExec';
import { LoggingService } from './loggingService';
import { StateStoreService } from './stateStoreService';

const KS_RULE_PREFIX = 'GeoShield_KS_';

/**
 * Windows Defender Firewall Kill Switch.
 *
 * When a VPN disconnects or its tunnel becomes corrupted while Protection is ON,
 * GeoShield immediately switches Windows Firewall outbound default policy to BLOCK
 * while whitelisting:
 *  - Loopback (127.0.0.0/8, ::1) so GeoShield's UI and local bridge continue working
 *  - Local LAN & DHCP (RFC1918 + UDP 67/68) so Wi-Fi/Ethernet link stays intact
 *  - All discovered VPN client executables so ANY VPN client can automatically reconnect
 *
 * The moment any VPN adapter comes back up, KillSwitchService automatically unlocks
 * outbound traffic and restores the original Windows Firewall outbound policy.
 *
 * REQUIRES Administrator privileges.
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

  private async captureFirewallProfiles(): Promise<FirewallProfileBackup[]> {
    const res = await runPowerShell(
      `@(Get-NetFirewallProfile | Select-Object Name, @{Name='DefaultOutboundAction';Expression={[string]$_.DefaultOutboundAction}}) | ConvertTo-Json -Compress`
    );
    if (!res.ok || !res.stdout) {
      return [
        { name: 'Domain', defaultOutboundAction: 'Allow' },
        { name: 'Private', defaultOutboundAction: 'Allow' },
        { name: 'Public', defaultOutboundAction: 'Allow' }
      ];
    }
    try {
      const parsed = JSON.parse(res.stdout) as
        | { Name: string; DefaultOutboundAction: string }
        | Array<{ Name: string; DefaultOutboundAction: string }>;
      const rows = Array.isArray(parsed) ? parsed : [parsed];
      return rows.map((r) => ({
        name: r.Name,
        defaultOutboundAction:
          r.DefaultOutboundAction === 'Block' ? 'Block' : 'Allow'
      }));
    } catch {
      return [
        { name: 'Domain', defaultOutboundAction: 'Allow' },
        { name: 'Private', defaultOutboundAction: 'Allow' },
        { name: 'Public', defaultOutboundAction: 'Allow' }
      ];
    }
  }

  public async engage(
    reason: string,
    isAdmin: boolean,
    snapshot: SystemStateSnapshot
  ): Promise<ActionResult> {
    if (process.platform !== 'win32') {
      return { ok: false, message: 'Kill Switch is only supported on Windows.' };
    }

    if (!isAdmin) {
      this.logger.error('KillSwitch', 'Cannot engage Kill Switch without Administrator privileges!');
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

    // 1. Snapshot original firewall outbound actions once before modifying
    if (!snapshot.originalFirewallOutboundProfiles || snapshot.originalFirewallOutboundProfiles.length === 0) {
      snapshot.originalFirewallOutboundProfiles = await this.captureFirewallProfiles();
    }

    // 2. Clean any stale KS rules
    await this.removeKillSwitchRules(snapshot);

    // 3. Add essential ALLOW rules so local bridge, LAN, DHCP, and VPN clients can reconnect
    const allowRules: Array<{ name: string; args: string[] }> = [
      {
        name: `${KS_RULE_PREFIX}Allow_Loopback`,
        args: ['dir=out', 'action=allow', 'remoteip=127.0.0.0/8,::1', 'profile=any', 'enable=yes']
      },
      {
        name: `${KS_RULE_PREFIX}Allow_LAN`,
        args: [
          'dir=out',
          'action=allow',
          'remoteip=10.0.0.0/8,172.16.0.0/12,192.168.0.0/16,169.254.0.0/16,fe80::/10',
          'profile=any',
          'enable=yes'
        ]
      },
      {
        name: `${KS_RULE_PREFIX}Allow_DHCP`,
        args: ['dir=out', 'action=allow', 'protocol=UDP', 'remoteport=67,68', 'profile=any', 'enable=yes']
      },
      // Allow standard VPN handshake protocols (WireGuard / OpenVPN / IKEv2 / L2TP / SSTP)
      {
        name: `${KS_RULE_PREFIX}Allow_VPN_Handshakes`,
        args: [
          'dir=out',
          'action=allow',
          'protocol=UDP',
          'remoteport=500,1194,1701,4500,51820',
          'profile=any',
          'enable=yes'
        ]
      }
    ];

    let idx = 0;
    for (const exePath of this.knownVpnPrograms) {
      idx++;
      allowRules.push({
        name: `${KS_RULE_PREFIX}Allow_VpnClient_${idx}`,
        args: ['dir=out', 'action=allow', `program=${exePath}`, 'profile=any', 'enable=yes']
      });
    }

    for (const rule of allowRules) {
      const r = await runExe('netsh.exe', [
        'advfirewall',
        'firewall',
        'add',
        'rule',
        `name=${rule.name}`,
        ...rule.args
      ]);
      if (r.ok) {
        this.store.addFirewallRuleName(snapshot, rule.name);
      }
    }

    // 4. Switch Windows Defender Firewall outbound policy to Block on all profiles
    const blockRes = await runPowerShell(
      `Set-NetFirewallProfile -Profile Domain,Private,Public -DefaultOutboundAction Block`
    );

    if (!blockRes.ok) {
      this.logger.error('KillSwitch', `Failed to lock firewall outbound policy: ${blockRes.stderr}`);
      await this.removeKillSwitchRules(snapshot);
      return { ok: false, message: `Kill Switch failed: ${blockRes.stderr}` };
    }

    this.engaged = true;
    this.engageReason = reason;
    await this.store.saveSnapshot(snapshot);
    this.logger.error(
      'KillSwitch',
      `KILL SWITCH ENGAGED (${reason}) — Non-VPN internet cut off to prevent real IP leak. Waiting for VPN reconnect...`
    );

    return {
      ok: true,
      message: 'Kill Switch engaged — internet blocked until VPN reconnects.'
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

    // Restore original outbound firewall policy (default Allow)
    const profiles = snapshot?.originalFirewallOutboundProfiles;
    if (profiles && profiles.length > 0) {
      for (const p of profiles) {
        const action = p.defaultOutboundAction === 'Block' ? 'Block' : 'Allow';
        const safeName = ['Domain', 'Private', 'Public'].includes(p.name) ? p.name : null;
        if (safeName) {
          await runPowerShell(`Set-NetFirewallProfile -Name ${safeName} -DefaultOutboundAction ${action}`);
        }
      }
    } else {
      await runPowerShell(
        `Set-NetFirewallProfile -Profile Domain,Private,Public -DefaultOutboundAction Allow`
      );
    }

    if (snapshot) {
      await this.removeKillSwitchRules(snapshot);
    }

    // Also sweep any leftover GeoShield_KS_* rules via PowerShell for crash recovery
    await runPowerShell(
      `Get-NetFirewallRule -DisplayName 'GeoShield_KS_*' -ErrorAction SilentlyContinue | Remove-NetFirewallRule -ErrorAction SilentlyContinue`
    );

    const wasEngaged = this.engaged;
    this.engaged = false;
    this.engageReason = null;

    if (wasEngaged) {
      this.logger.success('KillSwitch', `Kill Switch unlocked (${reason}) — internet restored.`);
    }

    return { ok: true, message: `Internet unlocked (${reason}).` };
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
