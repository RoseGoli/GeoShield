export type ProtectionLevel = 'protected' | 'warning' | 'leak' | 'unknown';

export type LogSeverity = 'info' | 'success' | 'warn' | 'error';

export interface GeoLocationInfo {
  ip: string;
  ipv6: string | null;
  country: string;
  countryCode: string;
  region: string;
  city: string;
  latitude: number;
  longitude: number;
  ianaTimezone: string;
  windowsTimezone: string | null;
  utcOffset: string;
  isp: string;
  org: string;
  asn: string;
  provider: string;
  fetchedAt: string;
}

export interface LocationPreset {
  id: string;
  label: string;
  country: string;
  countryCode: string;
  city: string;
  latitude: number;
  longitude: number;
  ianaTimezone: string;
  windowsTimezone: string;
  locale: string;
  windowsGeoId: number;
}

export interface ActiveLocationTarget {
  source: 'vpn-auto' | 'manual-preset' | 'manual-custom';
  country: string;
  countryCode: string;
  city: string;
  latitude: number;
  longitude: number;
  ianaTimezone: string;
  windowsTimezone: string;
  locale: string;
  windowsGeoId: number;
}

export interface NetworkAdapterSummary {
  name: string;
  description: string;
  status: string;
  ipv4Addresses: string[];
  ipv6Addresses: string[];
  dnsServers: string[];
  isVpn: boolean;
  vpnReason?: string;
}

export interface VpnStatus {
  connected: boolean;
  adapterName: string | null;
  adapterDescription: string | null;
  vpnIpv4: string | null;
  vpnIpv6: string | null;
  vpnDnsServers: string[];
  vpnProcessPaths: string[];
  physicalAdapters: NetworkAdapterSummary[];
  allAdapters: NetworkAdapterSummary[];
  checkedAt: string;
}

export interface StunProbeResult {
  success: boolean;
  server: string;
  reflexiveIp: string | null;
  reflexivePort: number | null;
  latencyMs: number;
  error?: string;
}

export interface LeakVectorStatus {
  status: ProtectionLevel;
  title: string;
  summary: string;
  details: string;
}

export interface LeakReport {
  overall: ProtectionLevel;
  vpn: LeakVectorStatus;
  webrtc: LeakVectorStatus;
  dns: LeakVectorStatus;
  ipv6: LeakVectorStatus;
  timezone: LeakVectorStatus;
  stunResult: StunProbeResult | null;
  systemTimezone: string;
  targetTimezone: string | null;
  checkedAt: string;
}

export interface ManualOverrideConfig {
  presetId: string | null;
  country: string;
  countryCode: string;
  city: string;
  latitude: number;
  longitude: number;
  ianaTimezone: string;
  locale: string;
}

export interface ProtectionProfile {
  id: string;
  name: string;
  mode: 'auto' | 'manual';
  location: ManualOverrideConfig;
  killSwitchEnabled: boolean;
  webrtcStrictMode: boolean;
  blockIpv6Leak: boolean;
  localeSyncEnabled: boolean;
  dnsIpProtectionEnabled: boolean;
  locationSpoofingEnabled: boolean;
  timezoneSpoofingEnabled: boolean;
}

export type UpdateStatus = 'idle' | 'checking' | 'available' | 'up-to-date' | 'downloading' | 'installing' | 'error';

export interface UpdateState {
  status: UpdateStatus;
  currentVersion: string;
  latestVersion: string | null;
  releaseNotes: string | null;
  releaseUrl: string | null;
  downloadProgress: number;
  message: string;
  checkedAt: string | null;
}

export interface AppSettings {
  protectionEnabled: boolean;
  autoMode: boolean;
  killSwitchEnabled: boolean;
  autoCheckUpdates: boolean;
  locationSpoofingEnabled: boolean;
  webrtcProtectionEnabled: boolean;
  webrtcStrictMode: boolean;
  timezoneSpoofingEnabled: boolean;
  dnsIpProtectionEnabled: boolean;
  blockIpv6Leak: boolean;
  localeSyncEnabled: boolean;
  startupWithWindows: boolean;
  minimizeToTray: boolean;
  restoreOnExit: boolean;
  warnWhenVpnDisconnected: boolean;
  localBridgeEnabled: boolean;
  localBridgePort: number;
  pollIntervalSeconds: number;
  manualOverride: ManualOverrideConfig;
  activeProfileId: string | null;
  profiles: ProtectionProfile[];
}

export interface RegistryBackupEntry {
  keyPath: string;
  valueName: string;
  existed: boolean;
  valueType?: 'REG_SZ' | 'REG_DWORD';
  valueData?: string;
}

export interface FirewallProfileBackup {
  name: string;
  defaultOutboundAction: string;
}

export interface SystemStateSnapshot {
  capturedAt: string;
  originalWindowsTimezone: string | null;
  originalGeoId: number | null;
  originalLocale: string | null;
  registryBackups: RegistryBackupEntry[];
  createdFirewallRules: string[];
  originalFirewallOutboundProfiles?: FirewallProfileBackup[];
  dnsModifiedAdapters: Array<{
    interfaceAlias: string;
    originalDnsServers: string[];
  }>;
}

export interface LogEntry {
  id: string;
  timestamp: string;
  severity: LogSeverity;
  category: string;
  message: string;
}

export interface DashboardState {
  isAdmin: boolean;
  isBusy: boolean;
  killSwitchEngaged: boolean;
  killSwitchReason: string | null;
  waitingForVpn: boolean;
  updateState: UpdateState;
  settings: AppSettings;
  geoIp: GeoLocationInfo | null;
  activeTarget: ActiveLocationTarget | null;
  vpnStatus: VpnStatus;
  leakReport: LeakReport;
  hasSnapshot: boolean;
  bridgeRunning: boolean;
  bridgeUrl: string;
  logs: LogEntry[];
  presets: LocationPreset[];
}

export interface ActionResult {
  ok: boolean;
  message: string;
  requiresAdmin?: boolean;
}

export interface BridgeProfilePayload {
  active: boolean;
  locationSpoofingEnabled: boolean;
  timezoneSpoofingEnabled: boolean;
  webrtcProtectionEnabled: boolean;
  latitude: number | null;
  longitude: number | null;
  accuracyMeters: number;
  ianaTimezone: string | null;
  country: string | null;
  countryCode: string | null;
  city: string | null;
  locale: string | null;
  updatedAt: string;
}

export const IPC_CHANNELS = {
  GET_STATE: 'geoshield:get-state',
  SET_PROTECTION: 'geoshield:set-protection',
  REFRESH_ALL: 'geoshield:refresh-all',
  RUN_LEAK_TEST: 'geoshield:run-leak-test',
  UPDATE_SETTINGS: 'geoshield:update-settings',
  APPLY_MANUAL_OVERRIDE: 'geoshield:apply-manual-override',
  RUN_PROFILE: 'geoshield:run-profile',
  SAVE_PROFILE: 'geoshield:save-profile',
  DELETE_PROFILE: 'geoshield:delete-profile',
  REORDER_PROFILES: 'geoshield:reorder-profiles',
  UNLOCK_KILL_SWITCH: 'geoshield:unlock-kill-switch',
  CHECK_UPDATES: 'geoshield:check-updates',
  INSTALL_UPDATE: 'geoshield:install-update',
  RESTORE_ORIGINAL: 'geoshield:restore-original',
  RELAUNCH_ADMIN: 'geoshield:relaunch-admin',
  CLEAR_LOGS: 'geoshield:clear-logs',
  EXPORT_LOGS: 'geoshield:export-logs',
  OPEN_COMPANION_FOLDER: 'geoshield:open-companion-folder',
  WINDOW_MINIMIZE: 'geoshield:window-minimize',
  WINDOW_CLOSE: 'geoshield:window-close',
  STATE_UPDATED: 'geoshield:state-updated',
  LOG_ADDED: 'geoshield:log-added'
} as const;
