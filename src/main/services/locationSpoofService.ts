import { ActionResult, ActiveLocationTarget, SystemStateSnapshot } from '../../shared/types';
import {
  queryRegistryValue,
  restoreRegistryEntry,
  setRegistryValue
} from '../utils/windowsExec';
import { LoggingService } from './loggingService';
import { StateStoreService } from './stateStoreService';

const LOCATION_CONSENT_HKLM =
  'HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\location';
const LOCATION_CONSENT_HKCU =
  'HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\location';
const GEOSHIELD_LOCATION_HKCU = 'HKCU\\Software\\GeoShield\\ActiveLocation';

/**
 * Coordinates OS-level Location Spoofing & Hardware Sensor Leakage Prevention.
 *
 * Realistic Windows OS Architecture:
 * 1. Disables hardware Wi-Fi/GPS Location ConsentStore fallback (HKCU & optionally HKLM)
 *    so Windows Location Service cannot leak real physical BSSID/GPS coordinates to apps.
 * 2. Updates Windows User GeoID (via TimezoneLocaleService) so Win32/UWP GetUserGeoName matches.
 * 3. Writes spoofed coordinates to HKCU\Software\GeoShield\ActiveLocation and exposes them
 *    through the Local Bridge (127.0.0.1:47821) for the bundled Chromium/Edge/Brave Companion
 *    extension (since injecting arbitrary GPS coordinates directly into Windows Location Framework
 *    requires a signed UMDF2 Virtual Location Sensor driver).
 */
export class LocationSpoofService {
  private readonly logger: LoggingService;
  private readonly store: StateStoreService;

  constructor(logger: LoggingService, store: StateStoreService) {
    this.logger = logger;
    this.store = store;
  }

  public async enable(
    target: ActiveLocationTarget,
    isAdmin: boolean,
    snapshot: SystemStateSnapshot
  ): Promise<ActionResult> {
    if (process.platform !== 'win32') {
      return { ok: false, message: 'Location spoofing is only supported on Windows.' };
    }

    // 1. Snapshot and deny per-user Windows Location hardware access so physical Wi-Fi triangulation can't leak
    const userConsentBackup = await queryRegistryValue(LOCATION_CONSENT_HKCU, 'Value');
    this.store.addRegistryBackupOnce(snapshot, userConsentBackup);
    await setRegistryValue(LOCATION_CONSENT_HKCU, 'Value', 'REG_SZ', 'Deny');

    // 2. If running as Administrator, also harden machine-wide Location ConsentStore
    if (isAdmin) {
      const machineConsentBackup = await queryRegistryValue(LOCATION_CONSENT_HKLM, 'Value');
      this.store.addRegistryBackupOnce(snapshot, machineConsentBackup);
      const res = await setRegistryValue(LOCATION_CONSENT_HKLM, 'Value', 'REG_SZ', 'Deny');
      if (res.ok) {
        this.logger.info('Location', 'Blocked Windows hardware Location Sensor fallback (HKLM ConsentStore = Deny).');
      }
    } else {
      this.logger.info(
        'Location',
        'Blocked per-user Windows Location fallback (HKCU). Run as Admin to enforce machine-wide HKLM sensor lock.'
      );
    }

    // 3. Persist active spoofed coordinates in HKCU for local tools/diagnostics
    await setRegistryValue(GEOSHIELD_LOCATION_HKCU, 'City', 'REG_SZ', target.city);
    await setRegistryValue(GEOSHIELD_LOCATION_HKCU, 'Country', 'REG_SZ', target.country);
    await setRegistryValue(GEOSHIELD_LOCATION_HKCU, 'CountryCode', 'REG_SZ', target.countryCode);
    await setRegistryValue(GEOSHIELD_LOCATION_HKCU, 'Latitude', 'REG_SZ', String(target.latitude));
    await setRegistryValue(GEOSHIELD_LOCATION_HKCU, 'Longitude', 'REG_SZ', String(target.longitude));
    await setRegistryValue(GEOSHIELD_LOCATION_HKCU, 'Timezone', 'REG_SZ', target.ianaTimezone);

    this.logger.success(
      'Location',
      `Location spoofing active: ${target.city}, ${target.countryCode} (${target.latitude.toFixed(4)}, ${target.longitude.toFixed(4)}).`
    );

    return {
      ok: true,
      message: `Location spoofed to ${target.city}, ${target.countryCode}.`
    };
  }

  public async restore(snapshot: SystemStateSnapshot, isAdmin: boolean): Promise<void> {
    if (process.platform !== 'win32') return;

    for (const entry of snapshot.registryBackups) {
      const keyUpper = entry.keyPath.toUpperCase();
      if (keyUpper === LOCATION_CONSENT_HKCU.toUpperCase()) {
        await restoreRegistryEntry(entry);
        this.logger.info('Restore', 'Restored per-user Windows Location consent setting.');
      } else if (keyUpper === LOCATION_CONSENT_HKLM.toUpperCase() && isAdmin) {
        await restoreRegistryEntry(entry);
        this.logger.info('Restore', 'Restored machine-wide Windows Location consent setting.');
      }
    }
  }
}
