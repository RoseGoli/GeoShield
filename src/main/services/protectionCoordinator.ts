import { randomUUID } from 'node:crypto';
import os from 'node:os';
import {
  ActionResult,
  ActiveLocationTarget,
  AppSettings,
  BridgeProfilePayload,
  DashboardState,
  GeoLocationInfo,
  LeakReport,
  ManualOverrideConfig,
  ProtectionProfile,
  SystemStateSnapshot,
  VpnStatus
} from '../../shared/types';
import { LOCATION_PRESETS, findPresetById } from '../../shared/presets';
import { getCountryMetadata, ianaToWindowsTimezone } from '../../shared/timezoneMap';
import { checkIsAdministrator } from '../utils/windowsExec';
import { DnsIpProtectionService } from './dnsIpProtectionService';
import { GeoIpService } from './geoIpService';
import { KillSwitchService } from './killSwitchService';
import { LeakDetectionService } from './leakDetectionService';
import { LocalBridgeServer } from './localBridgeServer';
import { LocationSpoofService } from './locationSpoofService';
import { LoggingService } from './loggingService';
import { RecoveryScriptService } from './recoveryScriptService';
import { StartupService } from './startupService';
import { DEFAULT_SETTINGS, StateStoreService } from './stateStoreService';
import { TimezoneLocaleService } from './timezoneLocaleService';
import { UpdateService } from './updateService';
import { VpnDetectorService } from './vpnDetectorService';
import { WebRtcProtectionService } from './webrtcProtectionService';

export type StateChangeListener = (state: DashboardState) => void;

/**
 * Master orchestrator connecting GeoIP detection, universal VPN monitoring,
 * Kill Switch fail-safe, custom Profiles, OS protections, and rollback safety.
 */
export class ProtectionCoordinator {
  private readonly logger: LoggingService;
  private readonly store: StateStoreService;
  private readonly startupService: StartupService;
  private readonly geoIpService: GeoIpService;
  private readonly vpnDetector: VpnDetectorService;
  private readonly tzLocaleService: TimezoneLocaleService;
  private readonly locationService: LocationSpoofService;
  private readonly webrtcService: WebRtcProtectionService;
  private readonly dnsIpService: DnsIpProtectionService;
  private readonly killSwitchService: KillSwitchService;
  private readonly leakDetector: LeakDetectionService;
  private readonly updateService: UpdateService;
  private readonly recoveryService: RecoveryScriptService;
  private readonly bridgeServer: LocalBridgeServer;

  private isAdmin = false;
  private isBusy = false;
  private isShuttingDown = false;
  private settings: AppSettings = { ...DEFAULT_SETTINGS };
  private snapshot: SystemStateSnapshot | null = null;
  private geoIp: GeoLocationInfo | null = null;
  private vpnStatus: VpnStatus;
  private leakReport: LeakReport;
  private lastKnownIp: string | null = null;
  private hadHealthyVpnSession = false;
  private lastIfaceFingerprint = '';
  private lastFullSyncMs = 0;
  private pollTimer: NodeJS.Timeout | null = null;
  private listeners: Set<StateChangeListener> = new Set();

  constructor(
    logger: LoggingService,
    store: StateStoreService,
    startupService: StartupService,
    geoIpService: GeoIpService,
    vpnDetector: VpnDetectorService,
    tzLocaleService: TimezoneLocaleService,
    locationService: LocationSpoofService,
    webrtcService: WebRtcProtectionService,
    dnsIpService: DnsIpProtectionService,
    killSwitchService: KillSwitchService,
    leakDetector: LeakDetectionService,
    updateService: UpdateService,
    recoveryService: RecoveryScriptService
  ) {
    this.logger = logger;
    this.store = store;
    this.startupService = startupService;
    this.geoIpService = geoIpService;
    this.vpnDetector = vpnDetector;
    this.tzLocaleService = tzLocaleService;
    this.locationService = locationService;
    this.webrtcService = webrtcService;
    this.dnsIpService = dnsIpService;
    this.killSwitchService = killSwitchService;
    this.leakDetector = leakDetector;
    this.updateService = updateService;
    this.recoveryService = recoveryService;
    this.bridgeServer = new LocalBridgeServer(logger, () => this.getBridgeProfile());
    this.updateService.subscribe(() => this.emitState());

    const now = new Date().toISOString();
    this.vpnStatus = {
      connected: false,
      adapterName: null,
      adapterDescription: null,
      vpnIpv4: null,
      vpnIpv6: null,
      vpnDnsServers: [],
      vpnProcessPaths: [],
      physicalAdapters: [],
      allAdapters: [],
      checkedAt: now
    };
    this.leakReport = {
      overall: 'unknown',
      vpn: { status: 'unknown', title: 'VPN Tunnel', summary: 'Checking...', details: 'Initial check pending.' },
      webrtc: { status: 'unknown', title: 'WebRTC / STUN', summary: 'Checking...', details: 'Initial check pending.' },
      dns: { status: 'unknown', title: 'DNS Routing', summary: 'Checking...', details: 'Initial check pending.' },
      ipv6: { status: 'unknown', title: 'IPv6 Leak', summary: 'Checking...', details: 'Initial check pending.' },
      timezone: { status: 'unknown', title: 'Timezone Sync', summary: 'Checking...', details: 'Initial check pending.' },
      stunResult: null,
      systemTimezone: 'Checking...',
      targetTimezone: null,
      checkedAt: now
    };
  }

  public subscribe(listener: StateChangeListener): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  private emitState(): void {
    const state = this.getState();
    for (const listener of this.listeners) {
      try {
        listener(state);
      } catch {
        // Ignore disconnected listeners
      }
    }
  }

  public async initialize(): Promise<void> {
    this.isAdmin = await checkIsAdministrator();
    this.settings = await this.store.loadSettings();
    this.settings.startupWithWindows = this.startupService.isEnabled();
    this.snapshot = await this.store.loadSnapshot();

    this.logger.info(
      'System',
      `GeoShield started (${this.isAdmin ? 'Administrator' : 'Standard User'}).`
    );

    // Startup safety heal ONLY if a previous snapshot remained from an unclean shutdown
    if (this.snapshot) {
      await this.killSwitchService.healStaleFirewallState(this.isAdmin);
    }

    if (this.settings.localBridgeEnabled) {
      await this.bridgeServer.start(this.settings.localBridgePort);
    }

    this.emitState();
    this.lastIfaceFingerprint = this.computeInterfaceFingerprint();
    this.lastFullSyncMs = Date.now();
    await this.refreshAll(this.settings.protectionEnabled);
    this.startPolling();

    if (this.settings.autoCheckUpdates) {
      void this.updateService.checkForUpdates();
    }
  }

  public async checkForUpdates(): Promise<ActionResult> {
    return this.updateService.checkForUpdates();
  }

  public async installUpdate(): Promise<ActionResult> {
    return this.updateService.downloadAndApplyUpdate(async () => {
      await this.shutdown();
    });
  }

  private computeInterfaceFingerprint(): string {
    const ifaces = os.networkInterfaces();
    const parts: string[] = [];
    for (const name of Object.keys(ifaces).sort()) {
      const addrs = ifaces[name];
      if (!addrs) continue;
      for (const a of addrs) {
        if (!a.internal) {
          parts.push(`${name}:${a.family}:${a.address}`);
        }
      }
    }
    return parts.join('|');
  }

  private startPolling(): void {
    if (this.pollTimer) {
      clearInterval(this.pollTimer);
    }
    // Lightweight 2s pure-JS network interface fingerprint check (<0.1ms CPU, 0 child processes).
    // Detects VPN drops in under 2 seconds for instant Kill Switch engagement!
    this.pollTimer = setInterval(() => {
      void this.smartBackgroundTick();
    }, 2000);
  }

  private async smartBackgroundTick(): Promise<void> {
    if (this.isBusy || this.isShuttingDown) return;

    const fp = this.computeInterfaceFingerprint();
    const ifaceChanged = fp !== this.lastIfaceFingerprint;
    const elapsedMs = Date.now() - this.lastFullSyncMs;
    const heartbeatMs = this.killSwitchService.isEngaged()
      ? 6000 // Re-check VPN status quickly while waiting for VPN reconnect
      : Math.max(120, this.settings.pollIntervalSeconds * 4) * 1000;

    if (!ifaceChanged && elapsedMs < heartbeatMs) {
      return;
    }

    this.lastIfaceFingerprint = fp;
    this.lastFullSyncMs = Date.now();
    await this.periodicCheck(ifaceChanged);
  }

  private async periodicCheck(ifaceChanged = false): Promise<void> {
    if (this.isBusy || this.isShuttingDown) return;
    const prevIp = this.lastKnownIp;
    const prevVpn = this.vpnStatus.connected;

    this.vpnStatus = await this.vpnDetector.detectVpnStatus();
    if (this.vpnStatus.vpnProcessPaths.length > 0) {
      this.killSwitchService.rememberVpnPrograms(this.vpnStatus.vpnProcessPaths);
    }

    // CASE 1: VPN just dropped while Protection + Kill Switch are enabled!
    if (
      !this.isShuttingDown &&
      !this.vpnStatus.connected &&
      this.settings.protectionEnabled &&
      this.settings.killSwitchEnabled &&
      (prevVpn || this.hadHealthyVpnSession)
    ) {
      const snap = await this.ensureSnapshot();
      await this.killSwitchService.engage('VPN tunnel disconnected', this.vpnStatus, this.isAdmin, snap);
      await this.recoveryService.writeAndArm(snap, this.isAdmin);
      this.emitState();
      return;
    }

    // CASE 2: Kill Switch was engaged and VPN has now reconnected!
    if (this.vpnStatus.connected && this.killSwitchService.isEngaged()) {
      this.logger.success(
        'KillSwitch',
        `VPN tunnel "${this.vpnStatus.adapterName}" reconnected — unlocking internet & re-syncing shields...`
      );
      await this.killSwitchService.disengage(this.snapshot, this.isAdmin, `VPN ${this.vpnStatus.adapterName} connected`);
      this.hadHealthyVpnSession = true;
      await this.refreshAll(true);
      return;
    }

    // If still waiting under Kill Switch, keep waiting without leaking HTTP requests
    if (this.killSwitchService.isEngaged()) {
      return;
    }

    if (this.vpnStatus.connected) {
      this.hadHealthyVpnSession = true;
    }

    const newGeo = await this.geoIpService.fetchCurrentGeoIp();

    // CASE 3: Corrupted / stalled VPN tunnel (VPN adapter exists, but connectivity dropped)
    if (
      !this.isShuttingDown &&
      !newGeo &&
      this.vpnStatus.connected &&
      this.settings.protectionEnabled &&
      this.settings.killSwitchEnabled &&
      this.hadHealthyVpnSession
    ) {
      const snap = await this.ensureSnapshot();
      await this.killSwitchService.engage('VPN tunnel unresponsive / corrupted', this.vpnStatus, this.isAdmin, snap);
      await this.recoveryService.writeAndArm(snap, this.isAdmin);
      this.emitState();
      return;
    }

    if (newGeo) {
      this.geoIp = newGeo;
      this.lastKnownIp = newGeo.ip;
    }

    const ipChanged = Boolean(newGeo && prevIp && newGeo.ip !== prevIp);
    const vpnChanged = this.vpnStatus.connected !== prevVpn;

    if (ifaceChanged || ipChanged || vpnChanged) {
      this.logger.info(
        'Monitor',
        `Network updated (VPN=${this.vpnStatus.connected ? this.vpnStatus.adapterName : 'DOWN'}, IP=${this.geoIp?.ip ?? 'N/A'}).`
      );
      if (this.settings.protectionEnabled && this.settings.autoMode) {
        await this.applyAllActiveProtections();
      }
    }

    this.leakReport = await this.leakDetector.runAudit(
      this.geoIp,
      this.vpnStatus,
      this.computeActiveTarget(),
      this.settings
    );
    this.emitState();
  }

  public computeActiveTarget(): ActiveLocationTarget | null {
    if (!this.settings.autoMode) {
      const m = this.settings.manualOverride;
      const preset = findPresetById(m.presetId);
      const meta = getCountryMetadata(m.countryCode);
      const winTz = preset?.windowsTimezone ?? ianaToWindowsTimezone(m.ianaTimezone) ?? 'UTC';

      return {
        source: preset ? 'manual-preset' : 'manual-custom',
        country: m.country,
        countryCode: m.countryCode,
        city: m.city,
        latitude: m.latitude,
        longitude: m.longitude,
        ianaTimezone: m.ianaTimezone,
        windowsTimezone: winTz,
        locale: m.locale || meta.locale,
        windowsGeoId: preset?.windowsGeoId ?? meta.windowsGeoId
      };
    }

    if (!this.geoIp) return null;
    const meta = getCountryMetadata(this.geoIp.countryCode);
    const winTz = this.geoIp.windowsTimezone ?? ianaToWindowsTimezone(this.geoIp.ianaTimezone) ?? 'UTC';

    return {
      source: 'vpn-auto',
      country: this.geoIp.country,
      countryCode: this.geoIp.countryCode,
      city: this.geoIp.city,
      latitude: this.geoIp.latitude,
      longitude: this.geoIp.longitude,
      ianaTimezone: this.geoIp.ianaTimezone,
      windowsTimezone: winTz,
      locale: meta.locale,
      windowsGeoId: meta.windowsGeoId
    };
  }

  public getBridgeProfile(): BridgeProfilePayload {
    const target = this.computeActiveTarget();
    const active = this.settings.protectionEnabled;
    return {
      active,
      locationSpoofingEnabled: active && this.settings.locationSpoofingEnabled,
      timezoneSpoofingEnabled: active && this.settings.timezoneSpoofingEnabled,
      webrtcProtectionEnabled: active && this.settings.webrtcProtectionEnabled,
      latitude: target?.latitude ?? null,
      longitude: target?.longitude ?? null,
      accuracyMeters: 25,
      ianaTimezone: target?.ianaTimezone ?? null,
      country: target?.country ?? null,
      countryCode: target?.countryCode ?? null,
      city: target?.city ?? null,
      locale: target?.locale ?? null,
      updatedAt: new Date().toISOString()
    };
  }

  private async ensureSnapshot(): Promise<SystemStateSnapshot> {
    if (!this.snapshot) {
      const [tz, geoId, locale] = await Promise.all([
        this.tzLocaleService.getCurrentWindowsTimezone(),
        this.tzLocaleService.getCurrentGeoId(),
        this.tzLocaleService.getCurrentLocale()
      ]);
      this.snapshot = {
        capturedAt: new Date().toISOString(),
        originalWindowsTimezone: tz,
        originalGeoId: geoId,
        originalLocale: locale,
        registryBackups: [],
        createdFirewallRules: [],
        dnsModifiedAdapters: []
      };
      await this.store.saveSnapshot(this.snapshot);
      this.logger.info('Snapshot', 'Captured original OS state snapshot.');
    }
    return this.snapshot;
  }

  public async refreshAll(applyProtections = false): Promise<ActionResult> {
    this.isBusy = true;
    this.emitState();
    try {
      const [vpn, fetched] = await Promise.all([
        this.vpnDetector.detectVpnStatus(),
        this.killSwitchService.isEngaged() ? Promise.resolve(null) : this.geoIpService.fetchCurrentGeoIp()
      ]);
      this.vpnStatus = vpn;
      if (this.vpnStatus.vpnProcessPaths.length > 0) {
        this.killSwitchService.rememberVpnPrograms(this.vpnStatus.vpnProcessPaths);
      }

      if (this.vpnStatus.connected) {
        this.hadHealthyVpnSession = true;
        if (this.killSwitchService.isEngaged()) {
          await this.killSwitchService.disengage(
            this.snapshot,
            this.isAdmin,
            `VPN ${this.vpnStatus.adapterName} connected`
          );
        }
      }

      if (fetched) {
        this.geoIp = fetched;
        this.lastKnownIp = fetched.ip;
      }

      if (applyProtections && this.settings.protectionEnabled) {
        await this.applyAllActiveProtections();
      }

      this.leakReport = await this.leakDetector.runAudit(
        this.geoIp,
        this.vpnStatus,
        this.computeActiveTarget(),
        this.settings
      );

      return { ok: true, message: 'Status synchronized.' };
    } finally {
      this.isBusy = false;
      this.emitState();
    }
  }

  public async runLeakTest(): Promise<ActionResult> {
    this.isBusy = true;
    this.emitState();
    try {
      this.logger.info('LeakTest', 'Running VPN / WebRTC STUN / DNS / IPv6 / Timezone audit...');
      this.vpnStatus = await this.vpnDetector.detectVpnStatus();
      if (!this.killSwitchService.isEngaged()) {
        const fetched = await this.geoIpService.fetchCurrentGeoIp();
        if (fetched) this.geoIp = fetched;
      }
      this.leakReport = await this.leakDetector.runAudit(
        this.geoIp,
        this.vpnStatus,
        this.computeActiveTarget(),
        this.settings
      );
      this.logger.info('LeakTest', `Audit complete: ${this.leakReport.overall.toUpperCase()}.`);
      return { ok: true, message: `Leak audit: ${this.leakReport.overall.toUpperCase()}.` };
    } finally {
      this.isBusy = false;
      this.emitState();
    }
  }

  public async setProtectionEnabled(enabled: boolean): Promise<ActionResult> {
    if (enabled) {
      this.isBusy = true;
      this.emitState();
      try {
        this.settings.protectionEnabled = true;
        this.settings.locationSpoofingEnabled = true;
        this.settings.timezoneSpoofingEnabled = true;
        this.settings.webrtcProtectionEnabled = true;
        this.settings.dnsIpProtectionEnabled = true;
        await this.store.saveSettings(this.settings);

        this.vpnStatus = await this.vpnDetector.detectVpnStatus();
        if (this.vpnStatus.vpnProcessPaths.length > 0) {
          this.killSwitchService.rememberVpnPrograms(this.vpnStatus.vpnProcessPaths);
        }

        // If Kill Switch is enabled and NO VPN is connected when enabling Protection,
        // lock down browsers/leaks safely and wait for VPN to connect!
        if (!this.vpnStatus.connected && this.settings.killSwitchEnabled) {
          const snap = await this.ensureSnapshot();
          await this.applyAllActiveProtections();
          const ksRes = await this.killSwitchService.engage(
            'Waiting for VPN connection',
            this.vpnStatus,
            this.isAdmin,
            snap
          );
          await this.recoveryService.writeAndArm(snap, this.isAdmin);
          return {
            ok: ksRes.ok,
            requiresAdmin: ksRes.requiresAdmin,
            message: ksRes.requiresAdmin
              ? 'Administrator privileges required.'
              : 'Kill Switch active — waiting for VPN to connect.'
          };
        }

        if (this.vpnStatus.connected) {
          this.hadHealthyVpnSession = true;
          if (this.killSwitchService.isEngaged()) {
            await this.killSwitchService.disengage(this.snapshot, this.isAdmin, 'VPN connected');
          }
        }

        const fetched = await this.geoIpService.fetchCurrentGeoIp();
        if (fetched) {
          this.geoIp = fetched;
          this.lastKnownIp = fetched.ip;
        }

        const applyRes = await this.applyAllActiveProtections();

        this.leakReport = await this.leakDetector.runAudit(
          this.geoIp,
          this.vpnStatus,
          this.computeActiveTarget(),
          this.settings
        );

        this.logger.success('Protection', 'Protection enabled — all shields active.');
        return {
          ok: applyRes.ok,
          requiresAdmin: applyRes.requiresAdmin,
          message: applyRes.requiresAdmin
            ? 'Administrator privileges required for OS shields.'
            : 'Protection enabled.'
        };
      } finally {
        this.isBusy = false;
        this.emitState();
      }
    }

    return this.restoreAllOriginalSettings();
  }

  public async unlockKillSwitch(): Promise<ActionResult> {
    this.isBusy = true;
    this.emitState();
    try {
      this.hadHealthyVpnSession = false;
      const res = await this.killSwitchService.disengage(
        this.snapshot,
        this.isAdmin,
        'Unlocked manually by user'
      );
      if (this.snapshot) {
        await this.store.saveSnapshot(this.snapshot);
      }
      return res;
    } finally {
      this.isBusy = false;
      this.emitState();
    }
  }

  public async runProfile(profileId: string): Promise<ActionResult> {
    const profile = this.settings.profiles.find((p) => p.id === profileId);
    if (!profile) {
      return { ok: false, message: 'Profile not found.' };
    }

    this.logger.info('Profile', `Running profile "${profile.name}"...`);
    this.settings.activeProfileId = profile.id;
    this.settings.autoMode = profile.mode === 'auto';
    this.settings.manualOverride = { ...profile.location };
    this.settings.killSwitchEnabled = profile.killSwitchEnabled;
    this.settings.webrtcStrictMode = profile.webrtcStrictMode;
    this.settings.blockIpv6Leak = profile.blockIpv6Leak;
    this.settings.localeSyncEnabled = profile.localeSyncEnabled;
    this.settings.dnsIpProtectionEnabled = profile.dnsIpProtectionEnabled;
    this.settings.locationSpoofingEnabled = profile.locationSpoofingEnabled;
    this.settings.timezoneSpoofingEnabled = profile.timezoneSpoofingEnabled;
    this.settings.protectionEnabled = true;

    await this.store.saveSettings(this.settings);
    const res = await this.setProtectionEnabled(true);
    return {
      ok: res.ok,
      requiresAdmin: res.requiresAdmin,
      message: res.ok ? `Profile "${profile.name}" active.` : res.message
    };
  }

  public async saveProfile(profile: ProtectionProfile): Promise<ActionResult> {
    const cleanName = profile.name.trim();
    if (!cleanName) {
      return { ok: false, message: 'Profile name is required.' };
    }

    const id = profile.id && profile.id.trim().length > 0 ? profile.id.trim() : `profile-${randomUUID().slice(0, 8)}`;
    const normalized: ProtectionProfile = {
      ...profile,
      id,
      name: cleanName,
      location: { ...profile.location }
    };

    const idx = this.settings.profiles.findIndex((p) => p.id === id);
    if (idx >= 0) {
      this.settings.profiles[idx] = normalized;
      this.logger.info('Profile', `Updated profile "${normalized.name}".`);
    } else {
      this.settings.profiles.push(normalized);
      this.logger.success('Profile', `Created profile "${normalized.name}".`);
    }

    await this.store.saveSettings(this.settings);
    this.emitState();
    return { ok: true, message: `Saved profile "${normalized.name}".` };
  }

  public async deleteProfile(profileId: string): Promise<ActionResult> {
    if (this.settings.profiles.length <= 1) {
      return { ok: false, message: 'At least one profile must remain.' };
    }
    const existing = this.settings.profiles.find((p) => p.id === profileId);
    if (!existing) {
      return { ok: false, message: 'Profile not found.' };
    }

    this.settings.profiles = this.settings.profiles.filter((p) => p.id !== profileId);
    if (this.settings.activeProfileId === profileId) {
      this.settings.activeProfileId = this.settings.profiles[0]?.id ?? null;
    }

    await this.store.saveSettings(this.settings);
    this.logger.info('Profile', `Deleted profile "${existing.name}".`);
    this.emitState();
    return { ok: true, message: `Deleted "${existing.name}".` };
  }

  public async reorderProfiles(orderedIds: string[]): Promise<ActionResult> {
    if (!Array.isArray(orderedIds) || orderedIds.length === 0) {
      return { ok: false, message: 'Invalid profile order.' };
    }
    const byId = new Map(this.settings.profiles.map((p) => [p.id, p]));
    const reordered: ProtectionProfile[] = [];
    for (const id of orderedIds) {
      const found = byId.get(id);
      if (found) {
        reordered.push(found);
        byId.delete(id);
      }
    }
    // Preserve any profiles not present in orderedIds
    for (const remaining of byId.values()) {
      reordered.push(remaining);
    }

    this.settings.profiles = reordered;
    await this.store.saveSettings(this.settings);
    this.logger.info('Profile', 'Updated profile display order.');
    this.emitState();
    return { ok: true, message: 'Profile order updated.' };
  }

  public async updateSettings(partial: Partial<AppSettings>): Promise<ActionResult> {
    this.isBusy = true;
    this.emitState();
    const prev = { ...this.settings };
    this.settings = {
      ...this.settings,
      ...partial,
      manualOverride: partial.manualOverride
        ? { ...this.settings.manualOverride, ...partial.manualOverride }
        : this.settings.manualOverride
    };

    try {
      await this.store.saveSettings(this.settings);

      if (partial.startupWithWindows !== undefined && partial.startupWithWindows !== prev.startupWithWindows) {
        this.startupService.setEnabled(this.settings.startupWithWindows);
      }

      if (partial.localBridgeEnabled !== undefined && partial.localBridgeEnabled !== prev.localBridgeEnabled) {
        if (this.settings.localBridgeEnabled) {
          await this.bridgeServer.start(this.settings.localBridgePort);
        } else {
          await this.bridgeServer.stop();
        }
      }

      if (prev.killSwitchEnabled && !this.settings.killSwitchEnabled && this.killSwitchService.isEngaged()) {
        await this.killSwitchService.disengage(this.snapshot, this.isAdmin, 'Kill Switch disabled');
      }

      if (prev.webrtcProtectionEnabled && !this.settings.webrtcProtectionEnabled && this.snapshot) {
        await this.webrtcService.disableAndRestore(this.snapshot, this.isAdmin);
        await this.store.saveSnapshot(this.snapshot);
      }

      if (prev.dnsIpProtectionEnabled && !this.settings.dnsIpProtectionEnabled && this.snapshot) {
        await this.dnsIpService.disableAndRestore(this.snapshot, this.isAdmin);
        await this.store.saveSnapshot(this.snapshot);
      }

      if (prev.locationSpoofingEnabled && !this.settings.locationSpoofingEnabled && this.snapshot) {
        await this.locationService.restore(this.snapshot, this.isAdmin);
        await this.store.saveSnapshot(this.snapshot);
      }

      if (prev.timezoneSpoofingEnabled && !this.settings.timezoneSpoofingEnabled && this.snapshot) {
        await this.tzLocaleService.restore(this.snapshot, this.isAdmin);
        await this.store.saveSnapshot(this.snapshot);
      }

      const result = this.settings.protectionEnabled
        ? await this.applyAllActiveProtections()
        : { ok: true, message: 'Settings saved.' };

      if (!this.killSwitchService.isEngaged()) {
        this.leakReport = await this.leakDetector.runAudit(
          this.geoIp,
          this.vpnStatus,
          this.computeActiveTarget(),
          this.settings
        );
      }

      return result;
    } finally {
      this.isBusy = false;
      this.emitState();
    }
  }

  public async applyManualOverride(override: ManualOverrideConfig): Promise<ActionResult> {
    this.logger.info('Override', `Manual location set: ${override.city}, ${override.countryCode}.`);
    return this.updateSettings({
      autoMode: false,
      activeProfileId: null,
      manualOverride: override
    });
  }

  private async applyAllActiveProtections(): Promise<ActionResult> {
    if (!this.settings.protectionEnabled) {
      return { ok: true, message: 'Protection is off.' };
    }

    const snapshot = await this.ensureSnapshot();
    const target = this.computeActiveTarget();
    let requiresAdmin = false;
    const messages: string[] = [];

    // Run all active protection modules concurrently for instant toggling
    const tasks: Promise<void>[] = [];

    if (this.settings.timezoneSpoofingEnabled && target) {
      tasks.push(
        this.tzLocaleService.applyTimezone(target.windowsTimezone, this.isAdmin, snapshot).then((r) => {
          if (r.requiresAdmin) requiresAdmin = true;
          messages.push(r.message);
        })
      );
    }

    if (this.settings.locationSpoofingEnabled && target) {
      tasks.push(
        Promise.all([
          this.locationService.enable(target, this.isAdmin, snapshot),
          this.tzLocaleService.applyRegionAndLocale(target, this.settings.localeSyncEnabled, snapshot)
        ]).then(([locRes]) => {
          messages.push(locRes.message);
        })
      );
    }

    if (this.settings.webrtcProtectionEnabled) {
      tasks.push(
        this.webrtcService
          .enable(this.settings.webrtcStrictMode, this.vpnStatus, this.isAdmin, snapshot)
          .then((r) => {
            if (r.requiresAdmin) requiresAdmin = true;
            messages.push(r.message);
          })
      );
    }

    if (this.settings.dnsIpProtectionEnabled) {
      tasks.push(
        this.dnsIpService
          .enable(this.settings.blockIpv6Leak, this.vpnStatus, this.isAdmin, snapshot)
          .then((r) => {
            if (r.requiresAdmin) requiresAdmin = true;
            messages.push(r.message);
          })
      );
    }

    await Promise.all(tasks);
    await Promise.all([
      this.store.saveSnapshot(snapshot),
      this.recoveryService.writeAndArm(snapshot, this.isAdmin)
    ]);
    return {
      ok: !requiresAdmin,
      requiresAdmin,
      message: messages.join(' ')
    };
  }

  public async restoreAllOriginalSettings(keepProtectionPreference = false): Promise<ActionResult> {
    this.isBusy = true;
    this.emitState();
    try {
      this.logger.info('Restore', 'Restoring original Windows settings...');
      this.hadHealthyVpnSession = false;

      const snap = this.snapshot;
      const restoreOps: Promise<unknown>[] = [
        this.killSwitchService.disengage(snap, this.isAdmin, 'Restoring defaults'),
        this.recoveryService.disarm(this.isAdmin)
      ];

      if (snap) {
        restoreOps.push(
          this.webrtcService.disableAndRestore(snap, this.isAdmin),
          this.dnsIpService.disableAndRestore(snap, this.isAdmin),
          this.locationService.restore(snap, this.isAdmin),
          this.tzLocaleService.restore(snap, this.isAdmin)
        );
      }

      await Promise.all(restoreOps);

      if (snap) {
        await this.store.clearSnapshot();
        this.snapshot = null;
      }

      if (!keepProtectionPreference) {
        this.settings.protectionEnabled = false;
        await this.store.saveSettings(this.settings);
      }

      if (!this.isShuttingDown) {
        this.leakReport = await this.leakDetector.runAudit(
          this.geoIp,
          this.vpnStatus,
          this.computeActiveTarget(),
          this.settings
        );
      }

      this.logger.success('Restore', 'Original Windows settings restored cleanly.');
      return { ok: true, message: 'Original settings restored.' };
    } finally {
      this.isBusy = false;
      this.emitState();
    }
  }

  public markSystemShuttingDown(): void {
    this.isShuttingDown = true;
    if (this.pollTimer) {
      clearInterval(this.pollTimer);
      this.pollTimer = null;
    }
  }

  public emergencySyncShutdownRestore(): void {
    this.markSystemShuttingDown();
    this.recoveryService.runSyncOnShutdown();
  }

  public async shutdown(): Promise<void> {
    this.markSystemShuttingDown();
    // Always disengage Kill Switch on exit; restore all original OS settings when restoreOnExit is ON
    if (this.settings.restoreOnExit && this.snapshot) {
      await this.restoreAllOriginalSettings(true);
    } else if (this.killSwitchService.isEngaged()) {
      await this.killSwitchService.disengage(this.snapshot, this.isAdmin, 'GeoShield exiting');
    }
    await this.bridgeServer.stop();
  }

  public getState(): DashboardState {
    return {
      isAdmin: this.isAdmin,
      isBusy: this.isBusy,
      killSwitchEngaged: this.killSwitchService.isEngaged(),
      killSwitchReason: this.killSwitchService.getReason(),
      waitingForVpn: this.killSwitchService.isEngaged() && !this.vpnStatus.connected,
      updateState: this.updateService.getState(),
      settings: {
        ...this.settings,
        manualOverride: { ...this.settings.manualOverride },
        profiles: this.settings.profiles.map((p) => ({ ...p, location: { ...p.location } }))
      },
      geoIp: this.geoIp,
      activeTarget: this.computeActiveTarget(),
      vpnStatus: this.vpnStatus,
      leakReport: this.leakReport,
      hasSnapshot: this.snapshot !== null,
      bridgeRunning: this.bridgeServer.isRunning(),
      bridgeUrl: this.bridgeServer.getUrl(),
      logs: this.logger.getEntries(),
      presets: LOCATION_PRESETS
    };
  }
}
