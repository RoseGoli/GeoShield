import { ActionResult, ActiveLocationTarget, SystemStateSnapshot } from '../../shared/types';
import { escapePsSingleQuoted, runExe, runPowerShell } from '../utils/windowsExec';
import { LoggingService } from './loggingService';

/**
 * Manages Windows System Timezone, User GeoID (Region), and optional Locale synchronization.
 * - Reading timezone/GeoID/locale: NO admin required.
 * - Changing User GeoID & User Locale (HKCU): NO admin required.
 * - Changing Windows System Timezone: REQUIRES Administrator (SeTimeZonePrivilege).
 */
export class TimezoneLocaleService {
  private readonly logger: LoggingService;
  private cachedValidTimezones: Set<string> | null = null;

  constructor(logger: LoggingService) {
    this.logger = logger;
  }

  public async getCurrentWindowsTimezone(): Promise<string> {
    if (process.platform !== 'win32') return 'UTC';
    const res = await runExe('tzutil.exe', ['/g']);
    return res.ok && res.stdout ? res.stdout.trim() : 'Unknown';
  }

  public async getCurrentGeoId(): Promise<number | null> {
    if (process.platform !== 'win32') return null;
    const res = await runPowerShell('(Get-WinHomeLocation).GeoId');
    if (!res.ok) return null;
    const num = Number.parseInt(res.stdout.trim(), 10);
    return Number.isFinite(num) ? num : null;
  }

  public async getCurrentLocale(): Promise<string | null> {
    if (process.platform !== 'win32') return null;
    const res = await runPowerShell('(Get-Culture).Name');
    return res.ok && res.stdout ? res.stdout.trim() : null;
  }

  private async isValidWindowsTimezone(tzId: string): Promise<boolean> {
    if (!this.cachedValidTimezones) {
      const res = await runExe('tzutil.exe', ['/l']);
      if (res.ok) {
        const set = new Set<string>();
        for (const line of res.stdout.split(/\r?\n/)) {
          const trimmed = line.trim();
          if (trimmed && !trimmed.startsWith('(')) {
            set.add(trimmed);
          }
        }
        this.cachedValidTimezones = set;
      }
    }
    if (!this.cachedValidTimezones || this.cachedValidTimezones.size === 0) {
      return /^[A-Za-z0-9 .\-()+/]+$/.test(tzId);
    }
    return this.cachedValidTimezones.has(tzId);
  }

  public async applyTimezone(
    targetWindowsTz: string,
    isAdmin: boolean,
    snapshot: SystemStateSnapshot
  ): Promise<ActionResult> {
    if (process.platform !== 'win32') {
      return { ok: false, message: 'Timezone spoofing is only supported on Windows.' };
    }

    const currentTz = await this.getCurrentWindowsTimezone();
    if (!snapshot.originalWindowsTimezone && currentTz !== 'Unknown') {
      snapshot.originalWindowsTimezone = currentTz;
    }

    if (currentTz.toLowerCase() === targetWindowsTz.toLowerCase()) {
      this.logger.info('Timezone', `System timezone already matches "${targetWindowsTz}".`);
      return { ok: true, message: `Timezone already set to ${targetWindowsTz}.` };
    }

    if (!isAdmin) {
      this.logger.warn(
        'Timezone',
        `Cannot change Windows system timezone to "${targetWindowsTz}" without Administrator privileges.`
      );
      return {
        ok: false,
        requiresAdmin: true,
        message: 'Administrator privileges required to change Windows system timezone.'
      };
    }

    const valid = await this.isValidWindowsTimezone(targetWindowsTz);
    if (!valid) {
      this.logger.error('Timezone', `Windows does not recognize timezone ID "${targetWindowsTz}".`);
      return { ok: false, message: `Unsupported Windows timezone ID: ${targetWindowsTz}` };
    }

    const res = await runExe('tzutil.exe', ['/s', targetWindowsTz]);
    if (!res.ok) {
      this.logger.error('Timezone', `tzutil failed: ${res.stderr || res.stdout}`);
      return { ok: false, message: `Failed to set timezone: ${res.stderr || 'Unknown error'}` };
    }

    this.logger.success('Timezone', `System timezone changed from "${currentTz}" to "${targetWindowsTz}".`);
    return { ok: true, message: `Timezone changed to ${targetWindowsTz}.` };
  }

  public async applyRegionAndLocale(
    target: ActiveLocationTarget,
    syncLocaleFormat: boolean,
    snapshot: SystemStateSnapshot
  ): Promise<ActionResult> {
    if (process.platform !== 'win32') {
      return { ok: false, message: 'Region/Locale spoofing is only supported on Windows.' };
    }

    if (snapshot.originalGeoId === null) {
      snapshot.originalGeoId = await this.getCurrentGeoId();
    }
    if (snapshot.originalLocale === null) {
      snapshot.originalLocale = await this.getCurrentLocale();
    }

    const geoId = Math.trunc(target.windowsGeoId);
    if (Number.isFinite(geoId) && geoId > 0) {
      const geoRes = await runPowerShell(`Set-WinHomeLocation -GeoId ${geoId}`);
      if (geoRes.ok) {
        this.logger.success(
          'Region',
          `Windows Home Location (GeoID) set to ${target.country} (GeoID ${geoId}).`
        );
      } else {
        this.logger.warn('Region', `Failed to set Windows GeoID ${geoId}: ${geoRes.stderr}`);
      }
    }

    if (syncLocaleFormat && /^[a-z]{2,3}(-[A-Za-z0-9]{2,8})+$/.test(target.locale)) {
      const safeLocale = escapePsSingleQuoted(target.locale);
      const locRes = await runPowerShell(`Set-Culture -CultureInfo '${safeLocale}'`);
      if (locRes.ok) {
        this.logger.success('Locale', `Windows user locale format set to "${target.locale}".`);
      } else {
        this.logger.warn('Locale', `Could not set locale "${target.locale}": ${locRes.stderr}`);
      }
    }

    return { ok: true, message: `Region updated to ${target.country}.` };
  }

  public async restore(snapshot: SystemStateSnapshot, isAdmin: boolean): Promise<void> {
    if (process.platform !== 'win32') return;

    if (snapshot.originalWindowsTimezone) {
      const current = await this.getCurrentWindowsTimezone();
      if (current.toLowerCase() !== snapshot.originalWindowsTimezone.toLowerCase()) {
        if (isAdmin) {
          const res = await runExe('tzutil.exe', ['/s', snapshot.originalWindowsTimezone]);
          if (res.ok) {
            this.logger.success(
              'Restore',
              `Restored original Windows timezone: "${snapshot.originalWindowsTimezone}".`
            );
          } else {
            this.logger.error('Restore', `Failed to restore timezone: ${res.stderr}`);
          }
        } else {
          this.logger.warn(
            'Restore',
            `Admin required to restore original timezone "${snapshot.originalWindowsTimezone}".`
          );
        }
      }
    }

    if (snapshot.originalGeoId !== null && Number.isFinite(snapshot.originalGeoId)) {
      const res = await runPowerShell(`Set-WinHomeLocation -GeoId ${Math.trunc(snapshot.originalGeoId)}`);
      if (res.ok) {
        this.logger.success('Restore', `Restored original Windows GeoID: ${snapshot.originalGeoId}.`);
      }
    }

    if (snapshot.originalLocale && /^[a-z]{2,3}(-[A-Za-z0-9]{2,8})+$/.test(snapshot.originalLocale)) {
      const safeLoc = escapePsSingleQuoted(snapshot.originalLocale);
      const res = await runPowerShell(`Set-Culture -CultureInfo '${safeLoc}'`);
      if (res.ok) {
        this.logger.success('Restore', `Restored original Windows Locale: "${snapshot.originalLocale}".`);
      }
    }
  }
}
