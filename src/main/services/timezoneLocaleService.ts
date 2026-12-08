import { ActionResult, ActiveLocationTarget, SystemStateSnapshot } from '../../shared/types';
import { queryRegistryValue, runExe, setRegistryValue } from '../utils/windowsExec';
import { LoggingService } from './loggingService';

const GEO_NATION_KEY = 'HKCU\\Control Panel\\International\\Geo';
const INTL_KEY = 'HKCU\\Control Panel\\International';

/**
 * Fast Windows System Timezone, User GeoID, and Locale synchronization.
 * Uses native `tzutil.exe` and `reg.exe` (~15ms each) instead of slow PowerShell cmdlets (~450ms each).
 */
export class TimezoneLocaleService {
  private readonly logger: LoggingService;
  private cachedValidTimezones: Set<string> | null = null;

  constructor(logger: LoggingService) {
    this.logger = logger;
  }

  public async getCurrentWindowsTimezone(): Promise<string> {
    if (process.platform !== 'win32') return 'UTC';
    const res = await runExe('tzutil.exe', ['/g'], 3000);
    return res.ok && res.stdout ? res.stdout.trim() : 'Unknown';
  }

  public async getCurrentGeoId(): Promise<number | null> {
    if (process.platform !== 'win32') return null;
    const entry = await queryRegistryValue(GEO_NATION_KEY, 'Nation');
    if (!entry.existed || !entry.valueData) return null;
    const num = Number.parseInt(entry.valueData.trim(), 10);
    return Number.isFinite(num) ? num : null;
  }

  public async getCurrentLocale(): Promise<string | null> {
    if (process.platform !== 'win32') return null;
    const entry = await queryRegistryValue(INTL_KEY, 'LocaleName');
    return entry.existed && entry.valueData ? entry.valueData.trim() : null;
  }

  private async isValidWindowsTimezone(tzId: string): Promise<boolean> {
    if (!this.cachedValidTimezones) {
      const res = await runExe('tzutil.exe', ['/l'], 3000);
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
      return { ok: true, message: `Timezone already ${targetWindowsTz}.` };
    }

    if (!isAdmin) {
      this.logger.warn('Timezone', `Admin required to set timezone "${targetWindowsTz}".`);
      return {
        ok: false,
        requiresAdmin: true,
        message: 'Administrator privileges required to change Windows system timezone.'
      };
    }

    const valid = await this.isValidWindowsTimezone(targetWindowsTz);
    if (!valid) {
      this.logger.error('Timezone', `Unsupported Windows timezone ID "${targetWindowsTz}".`);
      return { ok: false, message: `Unsupported Windows timezone ID: ${targetWindowsTz}` };
    }

    const res = await runExe('tzutil.exe', ['/s', targetWindowsTz], 3000);
    if (!res.ok) {
      this.logger.error('Timezone', `tzutil failed: ${res.stderr || res.stdout}`);
      return { ok: false, message: `Failed to set timezone: ${res.stderr || 'Unknown error'}` };
    }

    this.logger.success('Timezone', `Timezone changed: "${currentTz}" -> "${targetWindowsTz}".`);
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

    const ops: Promise<unknown>[] = [];

    if (snapshot.originalGeoId === null) {
      snapshot.originalGeoId = await this.getCurrentGeoId();
    }
    if (snapshot.originalLocale === null) {
      snapshot.originalLocale = await this.getCurrentLocale();
    }

    const geoId = Math.trunc(target.windowsGeoId);
    if (Number.isFinite(geoId) && geoId > 0) {
      ops.push(
        setRegistryValue(GEO_NATION_KEY, 'Nation', 'REG_SZ', String(geoId)),
        setRegistryValue(GEO_NATION_KEY, 'Name', 'REG_SZ', target.countryCode.toUpperCase())
      );
    }

    if (syncLocaleFormat && /^[a-z]{2,3}(-[A-Za-z0-9]{2,8})+$/.test(target.locale)) {
      ops.push(setRegistryValue(INTL_KEY, 'LocaleName', 'REG_SZ', target.locale));
    }

    await Promise.all(ops);
    this.logger.info('Region', `Region set to ${target.country} (GeoID ${geoId}).`);
    return { ok: true, message: `Region updated to ${target.country}.` };
  }

  public async restore(snapshot: SystemStateSnapshot, isAdmin: boolean): Promise<void> {
    if (process.platform !== 'win32') return;

    const tasks: Promise<unknown>[] = [];

    if (snapshot.originalWindowsTimezone && isAdmin) {
      tasks.push(
        (async () => {
          const current = await this.getCurrentWindowsTimezone();
          if (current.toLowerCase() !== snapshot.originalWindowsTimezone!.toLowerCase()) {
            const res = await runExe('tzutil.exe', ['/s', snapshot.originalWindowsTimezone!], 3000);
            if (res.ok) {
              this.logger.success('Restore', `Restored timezone: "${snapshot.originalWindowsTimezone}".`);
            }
          }
        })()
      );
    }

    if (snapshot.originalGeoId !== null && Number.isFinite(snapshot.originalGeoId)) {
      tasks.push(setRegistryValue(GEO_NATION_KEY, 'Nation', 'REG_SZ', String(Math.trunc(snapshot.originalGeoId))));
    }

    if (snapshot.originalLocale && /^[a-z]{2,3}(-[A-Za-z0-9]{2,8})+$/.test(snapshot.originalLocale)) {
      tasks.push(setRegistryValue(INTL_KEY, 'LocaleName', 'REG_SZ', snapshot.originalLocale));
    }

    await Promise.all(tasks);
  }
}
