import fs from 'node:fs';
import fsp from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { spawn } from 'node:child_process';
import { app } from 'electron';
import { ActionResult, UpdateState } from '../../shared/types';
import { LoggingService } from './loggingService';

const GITHUB_OWNER = 'RoseGoli';
const GITHUB_REPO = 'GeoShield';
const LATEST_RELEASE_API = `https://api.github.com/repos/${GITHUB_OWNER}/${GITHUB_REPO}/releases/latest`;

interface GitHubReleaseAsset {
  name: string;
  browser_download_url: string;
  size: number;
}

interface GitHubReleaseResponse {
  tag_name: string;
  name: string;
  body: string;
  html_url: string;
  published_at: string;
  assets: GitHubReleaseAsset[];
}

export type UpdateListener = (state: UpdateState) => void;

function parseSemver(version: string): [number, number, number] {
  const clean = version.trim().replace(/^v/i, '').split('-')[0];
  const parts = clean.split('.').map((n) => Number.parseInt(n, 10));
  return [
    Number.isFinite(parts[0]) ? parts[0] : 0,
    Number.isFinite(parts[1]) ? parts[1] : 0,
    Number.isFinite(parts[2]) ? parts[2] : 0
  ];
}

function isNewerVersion(remote: string, current: string): boolean {
  const r = parseSemver(remote);
  const c = parseSemver(current);
  for (let i = 0; i < 3; i++) {
    if (r[i] > c[i]) return true;
    if (r[i] < c[i]) return false;
  }
  return false;
}

/**
 * Ultra-fast In-App Remote Updater powered by GitHub Releases.
 *
 * - Installed builds (resources/app folder): downloads ONLY `geoshield-update.zip` (~70 KB!)
 *   and patches `resources/app` in-place in ~1 second — ZERO uninstall, ZERO reinstall,
 *   ZERO 100 MB download, shortcuts & settings preserved untouched!
 * - Portable builds: downloads `GeoShield-Portable.exe` and swaps the single portable file in-place.
 * - Legacy fallback: if `geoshield-update.zip` isn't available or app uses ASAR, falls back safely.
 */
export class UpdateService {
  private readonly logger: LoggingService;
  private state: UpdateState;
  private downloadUrl: string | null = null;
  private downloadAssetName: string | null = null;
  private downloadExpectedSize = 0;
  private listeners = new Set<UpdateListener>();

  constructor(logger: LoggingService) {
    this.logger = logger;
    this.state = {
      status: 'idle',
      currentVersion: app.getVersion(),
      latestVersion: null,
      releaseNotes: null,
      releaseUrl: null,
      downloadProgress: 0,
      message: 'Up to date',
      checkedAt: null
    };
  }

  public getState(): UpdateState {
    return { ...this.state };
  }

  public subscribe(listener: UpdateListener): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  private setState(patch: Partial<UpdateState>): void {
    this.state = { ...this.state, ...patch };
    const snapshot = this.getState();
    for (const listener of this.listeners) {
      try {
        listener(snapshot);
      } catch {
        // Ignore disconnected listeners
      }
    }
  }

  private canHotPatchInstalledApp(): boolean {
    if (!app.isPackaged || process.env.PORTABLE_EXECUTABLE_FILE) return false;
    const appDir = path.join(process.resourcesPath, 'app');
    return fs.existsSync(path.join(appDir, 'package.json'));
  }

  public async checkForUpdates(): Promise<ActionResult> {
    if (this.state.status === 'downloading' || this.state.status === 'installing') {
      return { ok: false, message: 'Update is already in progress.' };
    }

    this.setState({
      status: 'checking',
      message: 'Checking GitHub Releases...'
    });

    try {
      const controller = new AbortController();
      const timer = setTimeout(() => controller.abort(), 8000);
      const res = await fetch(LATEST_RELEASE_API, {
        headers: {
          Accept: 'application/vnd.github+json',
          'User-Agent': `GeoShield/${this.state.currentVersion}`
        },
        signal: controller.signal
      });
      clearTimeout(timer);

      if (!res.ok) {
        throw new Error(`GitHub API HTTP ${res.status}`);
      }

      const data = (await res.json()) as GitHubReleaseResponse;
      const latestTag = (data.tag_name ?? '').trim();
      const latestVersion = latestTag.replace(/^v/i, '');
      const isPortable = Boolean(process.env.PORTABLE_EXECUTABLE_FILE);
      const canPatch = this.canHotPatchInstalledApp();

      const assets = Array.isArray(data.assets) ? data.assets : [];
      const patchZip = assets.find((a) => /^geoshield-update\.zip$/i.test(a.name));
      const portableExe = assets.find((a) => /portable\.exe$/i.test(a.name));
      const setupExe = assets.find((a) => /setup.*\.exe$/i.test(a.name));

      const preferredAsset = canPatch && patchZip
        ? patchZip
        : isPortable
          ? portableExe ?? setupExe
          : setupExe ?? portableExe;

      const checkedAt = new Date().toISOString();
      if (latestVersion && isNewerVersion(latestVersion, this.state.currentVersion) && preferredAsset) {
        this.downloadUrl = preferredAsset.browser_download_url;
        this.downloadAssetName = preferredAsset.name;
        this.downloadExpectedSize = preferredAsset.size ?? 0;

        const sizeLabel =
          preferredAsset.size > 0
            ? preferredAsset.size < 1024 * 1024
              ? `${Math.max(1, Math.round(preferredAsset.size / 1024))} KB instant patch`
              : `${(preferredAsset.size / (1024 * 1024)).toFixed(1)} MB`
            : '';

        this.setState({
          status: 'available',
          latestVersion,
          releaseNotes: (data.body ?? '').slice(0, 600),
          releaseUrl: data.html_url ?? null,
          downloadProgress: 0,
          message: `v${latestVersion} ready${sizeLabel ? ` (${sizeLabel})` : ''}.`,
          checkedAt
        });
        this.logger.info('Update', `New version available: v${latestVersion} (${preferredAsset.name}).`);
        return { ok: true, message: `Update v${latestVersion} available.` };
      }

      this.downloadUrl = null;
      this.downloadAssetName = null;
      this.setState({
        status: 'up-to-date',
        latestVersion: latestVersion || this.state.currentVersion,
        releaseUrl: data.html_url ?? null,
        downloadProgress: 0,
        message: `You're on the latest version (v${this.state.currentVersion}).`,
        checkedAt
      });
      return { ok: true, message: `Up to date (v${this.state.currentVersion}).` };
    } catch (err) {
      const msg = `Update check failed: ${err instanceof Error ? err.message : String(err)}`;
      this.setState({
        status: 'error',
        message: msg,
        checkedAt: new Date().toISOString()
      });
      this.logger.warn('Update', msg);
      return { ok: false, message: msg };
    }
  }

  public async downloadAndApplyUpdate(onPrepareQuit: () => Promise<void>): Promise<ActionResult> {
    if (!this.downloadUrl || !this.downloadAssetName) {
      const check = await this.checkForUpdates();
      if (!check.ok || !this.downloadUrl || !this.downloadAssetName) {
        return { ok: false, message: 'No newer update available to install.' };
      }
    }

    const updateDir = path.join(os.tmpdir(), 'GeoShield-Update');
    await fsp.mkdir(updateDir, { recursive: true });
    const destPath = path.join(updateDir, this.downloadAssetName);
    const isPatchZip = /\.zip$/i.test(this.downloadAssetName);

    this.setState({
      status: 'downloading',
      downloadProgress: 0,
      message: `Downloading v${this.state.latestVersion}...`
    });
    this.logger.info('Update', `Downloading ${this.downloadAssetName} from GitHub...`);

    try {
      const response = await fetch(this.downloadUrl, {
        headers: { 'User-Agent': `GeoShield/${this.state.currentVersion}` },
        redirect: 'follow'
      });
      if (!response.ok || !response.body) {
        throw new Error(`Download failed (HTTP ${response.status})`);
      }

      const contentLength =
        Number.parseInt(response.headers.get('content-length') ?? '0', 10) ||
        this.downloadExpectedSize;

      const fileStream = fs.createWriteStream(destPath);
      const reader = response.body.getReader();
      let received = 0;
      let lastPct = -1;

      while (true) {
        const { done, value } = await reader.read();
        if (done) break;
        if (value) {
          fileStream.write(Buffer.from(value));
          received += value.byteLength;
          if (contentLength > 0) {
            const pct = Math.min(99, Math.round((received / contentLength) * 100));
            if (pct !== lastPct) {
              lastPct = pct;
              this.setState({
                status: 'downloading',
                downloadProgress: pct,
                message: `Downloading v${this.state.latestVersion} (${pct}%)...`
              });
            }
          }
        }
      }

      await new Promise<void>((resolve, reject) => {
        fileStream.on('finish', () => resolve());
        fileStream.on('error', reject);
        fileStream.end();
      });

      // Validate file magic bytes (ZIP = 'PK', EXE = 'MZ')
      const fd = await fsp.open(destPath, 'r');
      const magic = Buffer.alloc(2);
      await fd.read(magic, 0, 2, 0);
      await fd.close();
      if (isPatchZip) {
        if (magic[0] !== 0x50 || magic[1] !== 0x4b) {
          throw new Error('Downloaded update patch is not a valid ZIP archive.');
        }
      } else {
        if (magic[0] !== 0x4d || magic[1] !== 0x5a) {
          throw new Error('Downloaded file is not a valid Windows executable.');
        }
      }

      this.setState({
        status: 'installing',
        downloadProgress: 100,
        message: `Applying v${this.state.latestVersion} in-place...`
      });

      if (!app.isPackaged) {
        this.setState({
          status: 'available',
          downloadProgress: 100,
          message: 'Downloaded (run packaged app for live self-update).'
        });
        return { ok: true, message: 'Downloaded (dev mode skipped replace).' };
      }

      const portableTarget = process.env.PORTABLE_EXECUTABLE_FILE ?? '';
      const installedExe = process.execPath;
      const appDir = path.join(process.resourcesPath, 'app');
      const isSetupExe = /setup.*\.exe$/i.test(this.downloadAssetName);
      const logFile = path.join(updateDir, 'update.log');
      const scriptPath = path.join(updateDir, 'apply-update.ps1');
      const esc = (s: string): string => s.replace(/'/g, "''");

      let psBody = `
$ErrorActionPreference = 'Continue'
$logFile = '${esc(logFile)}'
function Log($msg) { Add-Content -Path $logFile -Value ("[" + (Get-Date -Format "HH:mm:ss") + "] " + $msg) -ErrorAction SilentlyContinue }
Log "Updater started (mode=${isPatchZip ? 'in-place-patch' : portableTarget ? 'portable' : 'installer'})"

for ($i = 0; $i -lt 30; $i++) {
  $running = Get-Process -Name 'GeoShield' -ErrorAction SilentlyContinue
  if (-not $running) { break }
  Start-Sleep -Milliseconds 200
}
$still = Get-Process -Name 'GeoShield' -ErrorAction SilentlyContinue
if ($still) {
  $still | Stop-Process -Force -ErrorAction SilentlyContinue
  Start-Sleep -Milliseconds 400
}
`;

      if (isPatchZip && fs.existsSync(appDir)) {
        // INSTANT IN-PLACE PATCH (~1 second, ZERO uninstall/reinstall!)
        psBody += `
$zip = '${esc(destPath)}'
$targetAppDir = '${esc(appDir)}'
$appExe = '${esc(installedExe)}'
Log "Extracting in-place patch into $targetAppDir"
Expand-Archive -Path $zip -DestinationPath $targetAppDir -Force
Remove-Item -Path $zip -Force -ErrorAction SilentlyContinue
Log "Patch applied! Relaunching $appExe"
Start-Process -FilePath $appExe
`;
      } else if (portableTarget) {
        // IN-PLACE SINGLE-FILE PORTABLE REPLACEMENT
        psBody += `
$src = '${esc(destPath)}'
$dst = '${esc(portableTarget)}'
for ($try = 1; $try -le 25; $try++) {
  try {
    Copy-Item -Path $src -Destination $dst -Force -ErrorAction Stop
    Log "Replaced portable exe on attempt $try"
    break
  } catch {
    Start-Sleep -Milliseconds 400
  }
}
Remove-Item -Path $src -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 400
Start-Process -FilePath $dst
`;
      } else if (isSetupExe) {
        // FALLBACK FULL INSTALLER (only used when upgrading from older ASAR builds)
        psBody += `
$installer = '${esc(destPath)}'
$appExe = '${esc(installedExe)}'
$proc = Start-Process -FilePath $installer -ArgumentList '/S' -Wait -PassThru
Start-Sleep -Milliseconds 600
Remove-Item -Path $installer -Force -ErrorAction SilentlyContinue
if (Test-Path $appExe) { Start-Process -FilePath $appExe }
`;
      } else {
        psBody += `Start-Process -FilePath '${esc(destPath)}'`;
      }

      psBody += `\nRemove-Item -Path '${esc(scriptPath)}' -Force -ErrorAction SilentlyContinue\n`;

      await fsp.writeFile(scriptPath, psBody, 'utf8');
      await onPrepareQuit();
      app.releaseSingleInstanceLock();

      const child = spawn(
        'powershell.exe',
        ['-NoProfile', '-WindowStyle', 'Hidden', '-ExecutionPolicy', 'Bypass', '-File', scriptPath],
        { detached: true, stdio: 'ignore', windowsHide: true }
      );
      child.unref();

      setTimeout(() => app.exit(0), 100);
      return { ok: true, message: `Applying v${this.state.latestVersion}...` };
    } catch (err) {
      const msg = `Update failed: ${err instanceof Error ? err.message : String(err)}`;
      this.setState({ status: 'error', message: msg });
      this.logger.error('Update', msg);
      return { ok: false, message: msg };
    }
  }
}
