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

    // Run all registry reads/writes concurrently (~35ms total instead of ~250ms sequential)
    const [userConsentBackup, machineConsentBackup] = await Promise.all([
      queryRegistryValue(LOCATION_CONSENT_HKCU, 'Value'),
      isAdmin ? queryRegistryValue(LOCATION_CONSENT_HKLM, 'Value') : Promise.resolve(null)
    ]);

    this.store.addRegistryBackupOnce(snapshot, userConsentBackup);
    if (machineConsentBackup) {
      this.store.addRegistryBackupOnce(snapshot, machineConsentBackup);
    }

    const writes: Promise<unknown>[] = [
      setRegistryValue(LOCATION_CONSENT_HKCU, 'Value', 'REG_SZ', 'Deny'),
      setRegistryValue(GEOSHIELD_LOCATION_HKCU, 'City', 'REG_SZ', target.city),
      setRegistryValue(GEOSHIELD_LOCATION_HKCU, 'Country', 'REG_SZ', target.country),
      setRegistryValue(GEOSHIELD_LOCATION_HKCU, 'CountryCode', 'REG_SZ', target.countryCode),
      setRegistryValue(GEOSHIELD_LOCATION_HKCU, 'Latitude', 'REG_SZ', String(target.latitude)),
      setRegistryValue(GEOSHIELD_LOCATION_HKCU, 'Longitude', 'REG_SZ', String(target.longitude)),
      setRegistryValue(GEOSHIELD_LOCATION_HKCU, 'Timezone', 'REG_SZ', target.ianaTimezone)
    ];

    if (isAdmin) {
      writes.push(setRegistryValue(LOCATION_CONSENT_HKLM, 'Value', 'REG_SZ', 'Deny'));
    }

    await Promise.all(writes);

    this.logger.success(
      'Location',
      `Location spoofing active: ${target.city}, ${target.countryCode}.`
    );

    return {
      ok: true,
      message: `Location spoofed to ${target.city}, ${target.countryCode}.`
    };
  }

  public async restore(snapshot: SystemStateSnapshot, isAdmin: boolean): Promise<void> {
    if (process.platform !== 'win32') return;

    const restores: Promise<unknown>[] = [];
    for (const entry of snapshot.registryBackups) {
      const keyUpper = entry.keyPath.toUpperCase();
      if (keyUpper === LOCATION_CONSENT_HKCU.toUpperCase()) {
        restores.push(restoreRegistryEntry(entry));
      } else if (keyUpper === LOCATION_CONSENT_HKLM.toUpperCase() && isAdmin) {
        restores.push(restoreRegistryEntry(entry));
      }
    }
    await Promise.all(restores);
  }
}
