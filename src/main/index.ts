import path from 'node:path';
import { app, BrowserWindow, dialog, ipcMain, powerMonitor, shell } from 'electron';
import { AppSettings, IPC_CHANNELS, ManualOverrideConfig, ProtectionProfile } from '../shared/types';
import { checkIsAdministrator, relaunchAsAdministrator } from './utils/windowsExec';
import { DnsIpProtectionService } from './services/dnsIpProtectionService';
import { GeoIpService } from './services/geoIpService';
import { KillSwitchService } from './services/killSwitchService';
import { LeakDetectionService } from './services/leakDetectionService';
import { LocationSpoofService } from './services/locationSpoofService';
import { LoggingService } from './services/loggingService';
import { ProtectionCoordinator } from './services/protectionCoordinator';
import { RecoveryScriptService } from './services/recoveryScriptService';
import { StartupService } from './services/startupService';
import { StateStoreService } from './services/stateStoreService';
import { StunClientService } from './services/stunClientService';
import { TimezoneLocaleService } from './services/timezoneLocaleService';
import { TrayService } from './services/trayService';
import { UpdateService } from './services/updateService';
import { VpnDetectorService } from './services/vpnDetectorService';
import { WebRtcProtectionService } from './services/webrtcProtectionService';

// Lean Electron flags + CalculateNativeWinOcclusion disabled to prevent Windows DWM
// black-screen framebuffer eviction after minimizing or hiding to tray.
app.disableHardwareAcceleration();
app.commandLine.appendSwitch('js-flags', '--max-old-space-size=80');
app.commandLine.appendSwitch(
  'disable-features',
  'CalculateNativeWinOcclusion,AutofillServerCommunication,MediaRouter,HardwareMediaKeyHandling,WebBluetooth,WebUSB'
);

let mainWindow: BrowserWindow | null = null;
let trayService: TrayService | null = null;
let coordinator: ProtectionCoordinator | null = null;
let logger: LoggingService | null = null;
let unsubState: (() => void) | null = null;
let unsubLog: (() => void) | null = null;
let allowWindowClose = false;
let shutdownStarted = false;
let shutdownCompleted = false;

// Prevent unhandled errors from crashing the app and leaving firewall rules orphaned
process.on('uncaughtException', (err) => {
  logger?.error('System', `Uncaught error: ${err.message}`);
});
process.on('unhandledRejection', (reason) => {
  logger?.warn('System', `Unhandled async error: ${String(reason)}`);
});

const gotLock = app.requestSingleInstanceLock();
if (!gotLock) {
  app.quit();
} else {
  app.on('second-instance', () => {
    if (!mainWindow || mainWindow.isDestroyed()) {
      mainWindow = createWindow();
    }
    if (mainWindow.isMinimized()) mainWindow.restore();
    mainWindow.show();
    mainWindow.focus();
  });
}

function getAppAssetPath(relativePath: string): string {
  return path.resolve(__dirname, '..', '..', relativePath);
}

function createWindow(): BrowserWindow {
  const startMinimized = process.argv.includes('--minimized');
  const win = new BrowserWindow({
    width: 372,
    height: 604,
    resizable: false,
    maximizable: false,
    fullscreenable: false,
    backgroundColor: '#111318',
    icon: getAppAssetPath(path.join('assets', 'icon.png')),
    frame: false,
    show: !startMinimized,
    title: 'GeoShield',
    webPreferences: {
      preload: path.join(__dirname, 'preload.js'),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
      spellcheck: false,
      backgroundThrottling: false
    }
  });

  win.setMenuBarVisibility(false);
  const rendererHtml = path.join(__dirname, '..', 'renderer', 'index.html');
  void win.loadFile(rendererHtml);

  const forceRepaint = (): void => {
    if (win.isDestroyed()) return;
    win.webContents.invalidate();
    void win.webContents
      .executeJavaScript(
        'document.documentElement.style.opacity="0.999";requestAnimationFrame(()=>{document.documentElement.style.opacity="";});'
      )
      .catch(() => {});
    if (coordinator) {
      win.webContents.send(IPC_CHANNELS.STATE_UPDATED, coordinator.getState());
    }
  };

  win.once('ready-to-show', () => {
    if (!startMinimized && !win.isDestroyed()) {
      win.show();
      win.focus();
    }
  });

  win.on('show', forceRepaint);
  win.on('restore', forceRepaint);
  win.on('focus', () => {
    if (!win.isDestroyed()) {
      win.webContents.invalidate();
    }
  });

  win.webContents.on('render-process-gone', () => {
    if (!win.isDestroyed()) {
      logger?.warn('UI', 'Renderer surface reset detected — reloading UI cleanly.');
      void win.loadFile(rendererHtml);
    }
  });

  win.on('close', (event) => {
    const state = coordinator?.getState();
    if (!allowWindowClose && state?.settings.minimizeToTray) {
      event.preventDefault();
      win.hide();
      logger?.info('System', 'Minimized to system tray.');
    }
  });

  // Windows logoff / shutdown signal: synchronously restore OS settings before termination
  win.on('session-end', () => {
    allowWindowClose = true;
    coordinator?.emergencySyncShutdownRestore();
  });

  win.on('closed', () => {
    mainWindow = null;
  });

  return win;
}

function wireIpcHandlers(): void {
  ipcMain.handle(IPC_CHANNELS.GET_STATE, () => coordinator?.getState());

  ipcMain.handle(IPC_CHANNELS.SET_PROTECTION, async (_e, enabled: boolean) => {
    if (!coordinator) return { ok: false, message: 'Not initialized' };
    return coordinator.setProtectionEnabled(Boolean(enabled));
  });

  ipcMain.handle(IPC_CHANNELS.REFRESH_ALL, async (_e, applyProtections: boolean) => {
    if (!coordinator) return { ok: false, message: 'Not initialized' };
    return coordinator.refreshAll(Boolean(applyProtections));
  });

  ipcMain.handle(IPC_CHANNELS.RUN_LEAK_TEST, async () => {
    if (!coordinator) return { ok: false, message: 'Not initialized' };
    return coordinator.runLeakTest();
  });

  ipcMain.handle(IPC_CHANNELS.UPDATE_SETTINGS, async (_e, partial: Partial<AppSettings>) => {
    if (!coordinator) return { ok: false, message: 'Not initialized' };
    return coordinator.updateSettings(partial);
  });

  ipcMain.handle(
    IPC_CHANNELS.APPLY_MANUAL_OVERRIDE,
    async (_e, override: ManualOverrideConfig) => {
      if (!coordinator) return { ok: false, message: 'Not initialized' };
      return coordinator.applyManualOverride(override);
    }
  );

  ipcMain.handle(IPC_CHANNELS.RUN_PROFILE, async (_e, profileId: string) => {
    if (!coordinator) return { ok: false, message: 'Not initialized' };
    return coordinator.runProfile(profileId);
  });

  ipcMain.handle(IPC_CHANNELS.SAVE_PROFILE, async (_e, profile: ProtectionProfile) => {
    if (!coordinator) return { ok: false, message: 'Not initialized' };
    return coordinator.saveProfile(profile);
  });

  ipcMain.handle(IPC_CHANNELS.DELETE_PROFILE, async (_e, profileId: string) => {
    if (!coordinator) return { ok: false, message: 'Not initialized' };
    return coordinator.deleteProfile(profileId);
  });

  ipcMain.handle(IPC_CHANNELS.REORDER_PROFILES, async (_e, orderedIds: string[]) => {
    if (!coordinator) return { ok: false, message: 'Not initialized' };
    return coordinator.reorderProfiles(orderedIds);
  });

  ipcMain.handle(IPC_CHANNELS.UNLOCK_KILL_SWITCH, async () => {
    if (!coordinator) return { ok: false, message: 'Not initialized' };
    return coordinator.unlockKillSwitch();
  });

  ipcMain.handle(IPC_CHANNELS.CHECK_UPDATES, async () => {
    if (!coordinator) return { ok: false, message: 'Not initialized' };
    return coordinator.checkForUpdates();
  });

  ipcMain.handle(IPC_CHANNELS.INSTALL_UPDATE, async () => {
    if (!coordinator) return { ok: false, message: 'Not initialized' };
    return coordinator.installUpdate();
  });

  ipcMain.handle(IPC_CHANNELS.RESTORE_ORIGINAL, async () => {
    if (!coordinator) return { ok: false, message: 'Not initialized' };
    return coordinator.restoreAllOriginalSettings();
  });

  ipcMain.handle(IPC_CHANNELS.RELAUNCH_ADMIN, async () => {
    const ok = await relaunchAsAdministrator(process.execPath, process.argv.slice(1));
    if (ok) {
      allowWindowClose = true;
      shutdownCompleted = true;
      app.exit(0);
      return { ok: true, message: 'Relaunching as Administrator...' };
    }
    return { ok: false, message: 'Administrator elevation was cancelled.' };
  });

  ipcMain.handle(IPC_CHANNELS.CLEAR_LOGS, () => {
    logger?.clear();
    if (coordinator && mainWindow && !mainWindow.isDestroyed()) {
      mainWindow.webContents.send(IPC_CHANNELS.STATE_UPDATED, coordinator.getState());
    }
  });

  ipcMain.handle(IPC_CHANNELS.EXPORT_LOGS, async () => {
    if (!logger || !mainWindow) return { ok: false, message: 'Logger unavailable' };
    const result = await dialog.showSaveDialog(mainWindow, {
      title: 'Export GeoShield Log',
      defaultPath: `geoshield-log-${new Date().toISOString().slice(0, 10)}.txt`,
      filters: [{ name: 'Text Log', extensions: ['txt', 'log'] }]
    });
    if (result.canceled || !result.filePath) {
      return { ok: false, message: 'Export cancelled.' };
    }
    await logger.exportToFile(result.filePath);
    return { ok: true, message: 'Log exported.' };
  });

  ipcMain.handle(IPC_CHANNELS.OPEN_COMPANION_FOLDER, async () => {
    const companionDir = app.isPackaged
      ? path.join(process.resourcesPath, 'browser-companion')
      : path.resolve(__dirname, '..', '..', 'browser-companion');
    const err = await shell.openPath(companionDir);
    if (err) {
      return { ok: false, message: `Could not open folder: ${err}` };
    }
    return { ok: true, message: 'Opened Browser Companion folder.' };
  });

  ipcMain.on(IPC_CHANNELS.WINDOW_MINIMIZE, () => {
    mainWindow?.minimize();
  });

  ipcMain.on(IPC_CHANNELS.WINDOW_CLOSE, () => {
    mainWindow?.close();
  });
}

async function bootstrap(): Promise<void> {
  // Packaged Windows .exe embeds requireAdministrator in its PE manifest so Windows UAC
  // elevates natively. Only run the fallback PowerShell elevation helper in unpackaged dev mode.
  const skipElevate = process.argv.includes('--no-elevate') || app.isPackaged;
  if (process.platform === 'win32' && !skipElevate) {
    const alreadyAdmin = await checkIsAdministrator();
    if (!alreadyAdmin) {
      app.releaseSingleInstanceLock();
      const elevated = await relaunchAsAdministrator(process.execPath, [
        ...process.argv.slice(1),
        '--no-elevate'
      ]);
      if (elevated) {
        allowWindowClose = true;
        shutdownCompleted = true;
        app.exit(0);
        return;
      }
    }
  }

  const userDataPath = app.getPath('userData');
  logger = new LoggingService(60);
  const store = new StateStoreService(userDataPath);
  const recoveryService = new RecoveryScriptService(userDataPath, logger);
  const startupService = new StartupService(logger);
  const geoIpService = new GeoIpService(logger);
  const vpnDetector = new VpnDetectorService(logger);
  const stunClient = new StunClientService();
  const tzLocaleService = new TimezoneLocaleService(logger);
  const locationService = new LocationSpoofService(logger, store);
  const webrtcService = new WebRtcProtectionService(logger, store);
  const dnsIpService = new DnsIpProtectionService(logger, store);
  const killSwitchService = new KillSwitchService(logger, store);
  const updateService = new UpdateService(logger);
  const leakDetector = new LeakDetectionService(
    stunClient,
    tzLocaleService,
    webrtcService,
    dnsIpService,
    logger
  );

  coordinator = new ProtectionCoordinator(
    logger,
    store,
    startupService,
    geoIpService,
    vpnDetector,
    tzLocaleService,
    locationService,
    webrtcService,
    dnsIpService,
    killSwitchService,
    leakDetector,
    updateService,
    recoveryService
  );

  // Listen for Windows shutdown/reboot to immediately disarm Kill Switch & restore OS settings
  powerMonitor.on('shutdown', () => {
    allowWindowClose = true;
    coordinator?.emergencySyncShutdownRestore();
  });

  wireIpcHandlers();
  mainWindow = createWindow();

  trayService = new TrayService({
    onShowWindow: () => {
      if (!mainWindow || mainWindow.isDestroyed()) {
        mainWindow = createWindow();
      }
      mainWindow.show();
      if (mainWindow.isMinimized()) mainWindow.restore();
      mainWindow.focus();
    },
    onToggleProtection: (enabled) => void coordinator?.setProtectionEnabled(enabled),
    onRunProfile: (profileId) => void coordinator?.runProfile(profileId),
    onUnlockKillSwitch: () => void coordinator?.unlockKillSwitch(),
    onRunLeakTest: () => void coordinator?.runLeakTest(),
    onRestoreOriginal: () => void coordinator?.restoreAllOriginalSettings(),
    onQuit: () => {
      // Allow window close & trigger full clean restore in before-quit!
      allowWindowClose = true;
      app.quit();
    }
  });
  trayService.init();

  unsubState = coordinator.subscribe((state) => {
    trayService?.update(state);
    // Avoid waking hidden renderer process when minimized to tray
    if (mainWindow && !mainWindow.isDestroyed() && mainWindow.isVisible()) {
      mainWindow.webContents.send(IPC_CHANNELS.STATE_UPDATED, state);
    }
  });

  unsubLog = logger.subscribe((entry) => {
    if (mainWindow && !mainWindow.isDestroyed() && mainWindow.isVisible()) {
      mainWindow.webContents.send(IPC_CHANNELS.LOG_ADDED, entry);
    }
  });

  await coordinator.initialize();
}

app.whenReady().then(() => {
  void bootstrap();
});

app.on('before-quit', (event) => {
  allowWindowClose = true;
  if (shutdownCompleted) return;
  event.preventDefault();
  if (shutdownStarted) return;
  shutdownStarted = true;

  void (async () => {
    try {
      unsubState?.();
      unsubLog?.();
      unsubState = null;
      unsubLog = null;
      await coordinator?.shutdown();
    } catch {
      // Fallback synchronous restore if async cleanup threw
      coordinator?.emergencySyncShutdownRestore();
    } finally {
      trayService?.destroy();
      shutdownCompleted = true;
      app.exit(0);
    }
  })();
});

app.on('window-all-closed', () => {
  if (allowWindowClose) {
    app.quit();
  }
});
