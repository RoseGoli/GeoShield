import { app } from 'electron';
import { LoggingService } from './loggingService';

/**
 * Manages Windows startup integration via Electron's native LoginItem API
 * (writes cleanly to HKCU\Software\Microsoft\Windows\CurrentVersion\Run — no admin needed).
 */
export class StartupService {
  private readonly logger: LoggingService;

  constructor(logger: LoggingService) {
    this.logger = logger;
  }

  public isEnabled(): boolean {
    if (process.platform !== 'win32') return false;
    try {
      const settings = app.getLoginItemSettings();
      return settings.openAtLogin;
    } catch {
      return false;
    }
  }

  public setEnabled(enabled: boolean): boolean {
    if (process.platform !== 'win32') return false;
    try {
      app.setLoginItemSettings({
        openAtLogin: enabled,
        path: process.execPath,
        args: ['--minimized']
      });
      this.logger.info('Startup', enabled ? 'Enabled Start with Windows.' : 'Disabled Start with Windows.');
      return true;
    } catch (err) {
      this.logger.warn('Startup', `Failed to update startup setting: ${String(err)}`);
      return false;
    }
  }
}
