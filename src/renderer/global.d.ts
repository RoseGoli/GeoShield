import type {
  ActionResult,
  AppSettings,
  DashboardState,
  LogEntry,
  ManualOverrideConfig,
  ProtectionProfile
} from '../shared/types';

export interface GeoShieldWindowApi {
  getState: () => Promise<DashboardState>;
  setProtection: (enabled: boolean) => Promise<ActionResult>;
  refreshAll: (applyProtections?: boolean) => Promise<ActionResult>;
  runLeakTest: () => Promise<ActionResult>;
  updateSettings: (partial: Partial<AppSettings>) => Promise<ActionResult>;
  applyManualOverride: (override: ManualOverrideConfig) => Promise<ActionResult>;
  runProfile: (profileId: string) => Promise<ActionResult>;
  saveProfile: (profile: ProtectionProfile) => Promise<ActionResult>;
  deleteProfile: (profileId: string) => Promise<ActionResult>;
  reorderProfiles: (orderedIds: string[]) => Promise<ActionResult>;
  unlockKillSwitch: () => Promise<ActionResult>;
  checkUpdates: () => Promise<ActionResult>;
  installUpdate: () => Promise<ActionResult>;
  restoreOriginal: () => Promise<ActionResult>;
  relaunchAdmin: () => Promise<ActionResult>;
  clearLogs: () => Promise<void>;
  exportLogs: () => Promise<ActionResult>;
  openCompanionFolder: () => Promise<ActionResult>;
  minimizeWindow: () => void;
  closeWindow: () => void;
  onStateUpdated: (callback: (state: DashboardState) => void) => () => void;
  onLogAdded: (callback: (entry: LogEntry) => void) => () => void;
}

declare global {
  interface Window {
    geoShield: GeoShieldWindowApi;
  }
}
