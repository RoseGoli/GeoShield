import fs from 'node:fs/promises';
import path from 'node:path';
import {
  AppSettings,
  ProtectionProfile,
  RegistryBackupEntry,
  SystemStateSnapshot
} from '../../shared/types';

export const DEFAULT_PROFILES: ProtectionProfile[] = [
  {
    id: 'profile-auto-default',
    name: 'Auto VPN Shield',
    mode: 'auto',
    location: {
      presetId: 'ch-zrh',
      country: 'Switzerland',
      countryCode: 'CH',
      city: 'Zurich',
      latitude: 47.3769,
      longitude: 8.5417,
      ianaTimezone: 'Europe/Zurich',
      locale: 'de-CH'
    },
    killSwitchEnabled: true,
    webrtcStrictMode: false,
    blockIpv6Leak: true,
    localeSyncEnabled: false,
    dnsIpProtectionEnabled: true,
    locationSpoofingEnabled: true,
    timezoneSpoofingEnabled: true
  },
  {
    id: 'profile-max-stealth',
    name: 'Max Privacy (Strict)',
    mode: 'auto',
    location: {
      presetId: 'is-rek',
      country: 'Iceland',
      countryCode: 'IS',
      city: 'Reykjavik',
      latitude: 64.1466,
      longitude: -21.9426,
      ianaTimezone: 'Atlantic/Reykjavik',
      locale: 'is-IS'
    },
    killSwitchEnabled: true,
    webrtcStrictMode: true,
    blockIpv6Leak: true,
    localeSyncEnabled: true,
    dnsIpProtectionEnabled: true,
    locationSpoofingEnabled: true,
    timezoneSpoofingEnabled: true
  },
  {
    id: 'profile-us-ny',
    name: 'US — New York',
    mode: 'manual',
    location: {
      presetId: 'us-nyc',
      country: 'United States',
      countryCode: 'US',
      city: 'New York',
      latitude: 40.7128,
      longitude: -74.006,
      ianaTimezone: 'America/New_York',
      locale: 'en-US'
    },
    killSwitchEnabled: true,
    webrtcStrictMode: false,
    blockIpv6Leak: true,
    localeSyncEnabled: false,
    dnsIpProtectionEnabled: true,
    locationSpoofingEnabled: true,
    timezoneSpoofingEnabled: true
  }
];

export const DEFAULT_SETTINGS: AppSettings = {
  protectionEnabled: true,
  autoMode: true,
  killSwitchEnabled: true,
  locationSpoofingEnabled: true,
  webrtcProtectionEnabled: true,
  webrtcStrictMode: false,
  timezoneSpoofingEnabled: true,
  dnsIpProtectionEnabled: true,
  blockIpv6Leak: true,
  localeSyncEnabled: false,
  startupWithWindows: false,
  minimizeToTray: true,
  restoreOnExit: true,
  warnWhenVpnDisconnected: true,
  localBridgeEnabled: true,
  localBridgePort: 47821,
  pollIntervalSeconds: 60,
  manualOverride: {
    presetId: 'ch-zrh',
    country: 'Switzerland',
    countryCode: 'CH',
    city: 'Zurich',
    latitude: 47.3769,
    longitude: 8.5417,
    ianaTimezone: 'Europe/Zurich',
    locale: 'de-CH'
  },
  activeProfileId: 'profile-auto-default',
  profiles: DEFAULT_PROFILES
};

export class StateStoreService {
  private readonly baseDir: string;
  private readonly settingsPath: string;
  private readonly snapshotPath: string;

  constructor(userDataPath: string) {
    this.baseDir = path.join(userDataPath, 'GeoShieldData');
    this.settingsPath = path.join(this.baseDir, 'settings.json');
    this.snapshotPath = path.join(this.baseDir, 'original_snapshot.json');
  }

  private async ensureDir(): Promise<void> {
    await fs.mkdir(this.baseDir, { recursive: true });
  }

  public async loadSettings(): Promise<AppSettings> {
    try {
      const raw = await fs.readFile(this.settingsPath, 'utf8');
      const parsed = JSON.parse(raw) as Partial<AppSettings>;
      const profiles =
        Array.isArray(parsed.profiles) && parsed.profiles.length > 0
          ? parsed.profiles
          : DEFAULT_PROFILES.map((p) => ({ ...p, location: { ...p.location } }));

      return {
        ...DEFAULT_SETTINGS,
        ...parsed,
        manualOverride: {
          ...DEFAULT_SETTINGS.manualOverride,
          ...(parsed.manualOverride ?? {})
        },
        profiles
      };
    } catch {
      return {
        ...DEFAULT_SETTINGS,
        manualOverride: { ...DEFAULT_SETTINGS.manualOverride },
        profiles: DEFAULT_PROFILES.map((p) => ({ ...p, location: { ...p.location } }))
      };
    }
  }

  public async saveSettings(settings: AppSettings): Promise<void> {
    await this.ensureDir();
    const tmpPath = `${this.settingsPath}.tmp`;
    await fs.writeFile(tmpPath, JSON.stringify(settings, null, 2), 'utf8');
    await fs.rename(tmpPath, this.settingsPath);
  }

  public async loadSnapshot(): Promise<SystemStateSnapshot | null> {
    try {
      const raw = await fs.readFile(this.snapshotPath, 'utf8');
      return JSON.parse(raw) as SystemStateSnapshot;
    } catch {
      return null;
    }
  }

  public async saveSnapshot(snapshot: SystemStateSnapshot): Promise<void> {
    await this.ensureDir();
    const tmpPath = `${this.snapshotPath}.tmp`;
    await fs.writeFile(tmpPath, JSON.stringify(snapshot, null, 2), 'utf8');
    await fs.rename(tmpPath, this.snapshotPath);
  }

  public async clearSnapshot(): Promise<void> {
    try {
      await fs.unlink(this.snapshotPath);
    } catch {
      // Snapshot already absent
    }
  }

  public addRegistryBackupOnce(snapshot: SystemStateSnapshot, entry: RegistryBackupEntry): void {
    const exists = snapshot.registryBackups.some(
      (b) =>
        b.keyPath.toLowerCase() === entry.keyPath.toLowerCase() &&
        b.valueName.toLowerCase() === entry.valueName.toLowerCase()
    );
    if (!exists) {
      snapshot.registryBackups.push(entry);
    }
  }

  public addFirewallRuleName(snapshot: SystemStateSnapshot, ruleName: string): void {
    if (!snapshot.createdFirewallRules.includes(ruleName)) {
      snapshot.createdFirewallRules.push(ruleName);
    }
  }
}
