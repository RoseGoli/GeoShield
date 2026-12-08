import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import fsp from 'node:fs/promises';
import path from 'node:path';
import { SystemStateSnapshot } from '../../shared/types';
import { deleteRegistryValue, escapePsSingleQuoted, setRegistryValue } from '../utils/windowsExec';
import { LoggingService } from './loggingService';

const RUNONCE_HKLM = 'HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\RunOnce';
const RUNONCE_HKCU = 'HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\RunOnce';
const RUNONCE_VALUE_NAME = 'GeoShieldSafetyRestore';

/**
 * Generates a self-contained PowerShell recovery script (`restore-defaults.ps1`)
 * and registers it in Windows `RunOnce` whenever GeoShield modifies OS settings.
 *
 * - On normal app close / Protection OFF: GeoShield restores settings and removes RunOnce.
 * - On Windows PC shutdown: Executed synchronously in ~500ms via `execFileSync`.
 * - On sudden power loss / crash / force-kill: Windows automatically executes it at next boot,
 *   guaranteeing the PC is NEVER left with modified timezone, DNS, browser policies, or firewall rules.
 */
export class RecoveryScriptService {
  private readonly logger: LoggingService;
  private readonly baseDir: string;
  private readonly scriptPath: string;
  private readonly snapshotPath: string;

  constructor(userDataPath: string, logger: LoggingService) {
    this.logger = logger;
    this.baseDir = path.join(userDataPath, 'GeoShieldData');
    this.scriptPath = path.join(this.baseDir, 'restore-defaults.ps1');
    this.snapshotPath = path.join(this.baseDir, 'original_snapshot.json');
  }

  public getScriptPath(): string {
    return this.scriptPath;
  }

  public async writeAndArm(snapshot: SystemStateSnapshot, isAdmin: boolean): Promise<void> {
    if (process.platform !== 'win32') return;
    await fsp.mkdir(this.baseDir, { recursive: true });

    const lines: string[] = [
      "$ErrorActionPreference = 'SilentlyContinue'",
      '# 1. Remove ALL GeoShield firewall rules and guarantee default outbound Allow',
      "Get-NetFirewallRule -DisplayName 'GeoShield_*' | Remove-NetFirewallRule",
      'Set-NetFirewallProfile -Profile Domain,Private,Public -DefaultOutboundAction Allow'
    ];

    if (snapshot.originalWindowsTimezone && /^[A-Za-z0-9 .\-()+/]+$/.test(snapshot.originalWindowsTimezone)) {
      lines.push(`& tzutil.exe /s '${escapePsSingleQuoted(snapshot.originalWindowsTimezone)}'`);
    }

    if (snapshot.originalGeoId !== null && Number.isFinite(snapshot.originalGeoId)) {
      lines.push(`Set-WinHomeLocation -GeoId ${Math.trunc(snapshot.originalGeoId)}`);
    }

    if (snapshot.originalLocale && /^[a-z]{2,3}(-[A-Za-z0-9]{2,8})+$/.test(snapshot.originalLocale)) {
      lines.push(`Set-Culture -CultureInfo '${escapePsSingleQuoted(snapshot.originalLocale)}'`);
    }

    for (const entry of snapshot.registryBackups) {
      const k = escapePsSingleQuoted(entry.keyPath);
      const v = escapePsSingleQuoted(entry.valueName);
      if (!entry.existed) {
        lines.push(`& reg.exe delete '${k}' /v '${v}' /f | Out-Null`);
      } else {
        const t = entry.valueType === 'REG_DWORD' ? 'REG_DWORD' : 'REG_SZ';
        const d = escapePsSingleQuoted(entry.valueData ?? '');
        lines.push(`& reg.exe add '${k}' /v '${v}' /t ${t} /d '${d}' /f | Out-Null`);
      }
    }

    lines.push('& ipconfig.exe /flushdns | Out-Null');
    lines.push(`Remove-Item -Path '${escapePsSingleQuoted(this.snapshotPath)}' -Force`);
    lines.push(`Remove-Item -Path '${escapePsSingleQuoted(this.scriptPath)}' -Force`);

    await fsp.writeFile(this.scriptPath, lines.join('\r\n'), 'utf8');

    const cmd = `powershell.exe -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File "${this.scriptPath}"`;
    await setRegistryValue(RUNONCE_HKCU, RUNONCE_VALUE_NAME, 'REG_SZ', cmd);
    if (isAdmin) {
      await setRegistryValue(RUNONCE_HKLM, RUNONCE_VALUE_NAME, 'REG_SZ', cmd);
    }
  }

  public async disarm(isAdmin: boolean): Promise<void> {
    if (process.platform !== 'win32') return;
    await deleteRegistryValue(RUNONCE_HKCU, RUNONCE_VALUE_NAME);
    if (isAdmin) {
      await deleteRegistryValue(RUNONCE_HKLM, RUNONCE_VALUE_NAME);
    }
    try {
      await fsp.unlink(this.scriptPath);
    } catch {
      // Already removed
    }
  }

  /**
   * Synchronous emergency restore designed for Windows shutdown / session-end events
   * where async promises would be killed before finishing.
   */
  public runSyncOnShutdown(): void {
    if (process.platform !== 'win32') return;
    try {
      if (fs.existsSync(this.scriptPath)) {
        execFileSync(
          'powershell.exe',
          ['-NoProfile', '-WindowStyle', 'Hidden', '-ExecutionPolicy', 'Bypass', '-File', this.scriptPath],
          { timeout: 6000, windowsHide: true, stdio: 'ignore' }
        );
        // Clear RunOnce keys since restore already succeeded synchronously
        try {
          execFileSync('reg.exe', ['delete', RUNONCE_HKCU, '/v', RUNONCE_VALUE_NAME, '/f'], {
            timeout: 2000,
            windowsHide: true,
            stdio: 'ignore'
          });
        } catch {
          // Ignore
        }
        try {
          execFileSync('reg.exe', ['delete', RUNONCE_HKLM, '/v', RUNONCE_VALUE_NAME, '/f'], {
            timeout: 2000,
            windowsHide: true,
            stdio: 'ignore'
          });
        } catch {
          // Ignore
        }
      }
    } catch (err) {
      this.logger.warn('Recovery', `Shutdown sync restore interrupted (RunOnce will finish at next boot): ${String(err)}`);
    }
  }
}
