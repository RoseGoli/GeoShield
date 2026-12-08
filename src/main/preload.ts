import { contextBridge, ipcRenderer } from 'electron';
import type {
  ActionResult,
  AppSettings,
  DashboardState,
  IPC_CHANNELS as SharedIpcChannels,
  LogEntry,
  ManualOverrideConfig,
  ProtectionProfile
} from '../shared/types';

const IPC_CHANNELS = {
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
} as const satisfies typeof SharedIpcChannels;

export interface GeoShieldApi {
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

const api: GeoShieldApi = {
  getState: () => ipcRenderer.invoke(IPC_CHANNELS.GET_STATE),
  setProtection: (enabled) => ipcRenderer.invoke(IPC_CHANNELS.SET_PROTECTION, enabled),
  refreshAll: (applyProtections = false) =>
    ipcRenderer.invoke(IPC_CHANNELS.REFRESH_ALL, applyProtections),
  runLeakTest: () => ipcRenderer.invoke(IPC_CHANNELS.RUN_LEAK_TEST),
  updateSettings: (partial) => ipcRenderer.invoke(IPC_CHANNELS.UPDATE_SETTINGS, partial),
  applyManualOverride: (override) =>
    ipcRenderer.invoke(IPC_CHANNELS.APPLY_MANUAL_OVERRIDE, override),
  runProfile: (profileId) => ipcRenderer.invoke(IPC_CHANNELS.RUN_PROFILE, profileId),
  saveProfile: (profile) => ipcRenderer.invoke(IPC_CHANNELS.SAVE_PROFILE, profile),
  deleteProfile: (profileId) => ipcRenderer.invoke(IPC_CHANNELS.DELETE_PROFILE, profileId),
  reorderProfiles: (orderedIds) => ipcRenderer.invoke(IPC_CHANNELS.REORDER_PROFILES, orderedIds),
  unlockKillSwitch: () => ipcRenderer.invoke(IPC_CHANNELS.UNLOCK_KILL_SWITCH),
  checkUpdates: () => ipcRenderer.invoke(IPC_CHANNELS.CHECK_UPDATES),
  installUpdate: () => ipcRenderer.invoke(IPC_CHANNELS.INSTALL_UPDATE),
  restoreOriginal: () => ipcRenderer.invoke(IPC_CHANNELS.RESTORE_ORIGINAL),
  relaunchAdmin: () => ipcRenderer.invoke(IPC_CHANNELS.RELAUNCH_ADMIN),
  clearLogs: () => ipcRenderer.invoke(IPC_CHANNELS.CLEAR_LOGS),
  exportLogs: () => ipcRenderer.invoke(IPC_CHANNELS.EXPORT_LOGS),
  openCompanionFolder: () => ipcRenderer.invoke(IPC_CHANNELS.OPEN_COMPANION_FOLDER),
  minimizeWindow: () => ipcRenderer.send(IPC_CHANNELS.WINDOW_MINIMIZE),
  closeWindow: () => ipcRenderer.send(IPC_CHANNELS.WINDOW_CLOSE),
  onStateUpdated: (callback) => {
    const handler = (_event: Electron.IpcRendererEvent, state: DashboardState): void => {
      callback(state);
    };
    ipcRenderer.on(IPC_CHANNELS.STATE_UPDATED, handler);
    return () => ipcRenderer.removeListener(IPC_CHANNELS.STATE_UPDATED, handler);
  },
  onLogAdded: (callback) => {
    const handler = (_event: Electron.IpcRendererEvent, entry: LogEntry): void => {
      callback(entry);
    };
    ipcRenderer.on(IPC_CHANNELS.LOG_ADDED, handler);
    return () => ipcRenderer.removeListener(IPC_CHANNELS.LOG_ADDED, handler);
  }
};

contextBridge.exposeInMainWorld('geoShield', api);
