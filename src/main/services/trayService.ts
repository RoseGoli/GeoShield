import zlib from 'node:zlib';
import { Menu, NativeImage, Tray, nativeImage } from 'electron';
import { DashboardState, ProtectionLevel } from '../../shared/types';

export interface TrayActions {
  onShowWindow: () => void;
  onToggleProtection: (enabled: boolean) => void;
  onRunProfile: (profileId: string) => void;
  onUnlockKillSwitch: () => void;
  onRunLeakTest: () => void;
  onRestoreOriginal: () => void;
  onQuit: () => void;
}

const CRC_TABLE = (() => {
  const table = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) {
      c = (c & 1) !== 0 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    }
    table[n] = c >>> 0;
  }
  return table;
})();

function crc32(buf: Buffer): number {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) {
    c = CRC_TABLE[(c ^ buf[i]) & 0xff] ^ (c >>> 8);
  }
  return (c ^ 0xffffffff) >>> 0;
}

function pngChunk(type: string, data: Buffer): Buffer {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length, 0);
  const typeBuf = Buffer.from(type, 'ascii');
  const crcBuf = Buffer.alloc(4);
  crcBuf.writeUInt32BE(crc32(Buffer.concat([typeBuf, data])), 0);
  return Buffer.concat([len, typeBuf, data, crcBuf]);
}

/**
 * Minimal, commercial-grade Windows System Tray with live status shield icon.
 */
export class TrayService {
  private tray: Tray | null = null;
  private readonly actions: TrayActions;
  private lastKey: string | null = null;
  private readonly iconCache = new Map<string, NativeImage>();

  constructor(actions: TrayActions) {
    this.actions = actions;
  }

  public init(): void {
    if (this.tray) return;
    try {
      this.tray = new Tray(this.getShieldIcon('unknown', false));
      this.tray.setToolTip('GeoShield');
      this.tray.on('double-click', () => this.actions.onShowWindow());
      this.tray.on('click', () => this.actions.onShowWindow());
    } catch {
      this.tray = null;
    }
  }

  public update(state: DashboardState): void {
    if (!this.tray) return;

    const enabled = state.settings.protectionEnabled;
    const level = state.leakReport.overall;
    const cacheKey = `${level}-${enabled ? 'on' : 'off'}`;
    if (cacheKey !== this.lastKey) {
      this.tray.setImage(this.getShieldIcon(level, enabled));
      this.lastKey = cacheKey;
    }

    const ipText = state.geoIp?.ip ?? 'Detecting...';
    const locText = state.activeTarget
      ? `${state.activeTarget.city}, ${state.activeTarget.countryCode}`
      : 'Detecting...';
    const statusLabel = state.killSwitchEngaged
      ? 'KILL SWITCH LOCKED'
      : !enabled
        ? 'OFF'
        : level === 'protected'
          ? 'PROTECTED'
          : level === 'leak'
            ? 'LEAK DETECTED'
            : 'ACTIVE';

    this.tray.setToolTip(`GeoShield — ${statusLabel}\n${locText} (${ipText})`);

    const profileSubmenu = state.settings.profiles.map((p) => ({
      label: p.name,
      type: 'radio' as const,
      checked: state.settings.activeProfileId === p.id && enabled,
      click: () => this.actions.onRunProfile(p.id)
    }));

    const menu = Menu.buildFromTemplate([
      {
        label: `GeoShield · ${statusLabel}`,
        enabled: false
      },
      {
        label: `${locText} (${ipText})`,
        enabled: false
      },
      { type: 'separator' },
      ...(state.killSwitchEngaged
        ? [
            {
              label: 'Unlock Internet (Disable Kill Switch Lock)',
              click: () => this.actions.onUnlockKillSwitch()
            },
            { type: 'separator' as const }
          ]
        : []),
      {
        label: enabled ? 'Turn Protection Off' : 'Turn Protection On',
        click: () => this.actions.onToggleProtection(!enabled)
      },
      {
        label: 'Quick Profiles',
        submenu: profileSubmenu
      },
      {
        label: 'Run Leak Check',
        click: () => this.actions.onRunLeakTest()
      },
      {
        label: 'Open GeoShield',
        click: () => this.actions.onShowWindow()
      },
      { type: 'separator' },
      {
        label: 'Restore Original Settings',
        enabled: state.hasSnapshot,
        click: () => this.actions.onRestoreOriginal()
      },
      {
        label: 'Quit',
        click: () => this.actions.onQuit()
      }
    ]);

    this.tray.setContextMenu(menu);
  }

  public destroy(): void {
    if (this.tray) {
      this.tray.destroy();
      this.tray = null;
    }
  }

  private getShieldIcon(level: ProtectionLevel, enabled: boolean): NativeImage {
    const key = `${level}-${enabled ? 'on' : 'off'}`;
    const cached = this.iconCache.get(key);
    if (cached) return cached;

    const size = 32;
    const raw = Buffer.alloc(size * (1 + size * 4));

    const palette: Record<ProtectionLevel, [number, number, number]> = {
      protected: [16, 185, 129],
      warning: [245, 158, 11],
      leak: [239, 68, 68],
      unknown: [56, 189, 248]
    };
    const [r, g, b] = enabled ? palette[level] : [100, 116, 139];

    for (let y = 0; y < size; y++) {
      const rowStart = y * (1 + size * 4);
      raw[rowStart] = 0;
      const ny = (y / (size - 1)) * 2 - 1;
      for (let x = 0; x < size; x++) {
        const nx = (x / (size - 1)) * 2 - 1;
        const ax = Math.abs(nx);
        const topEdge = -0.82 + 0.14 * Math.min(1, ax / 0.8);
        const halfW = ny < 0.06 ? 0.78 : Math.max(0, 0.78 * (1 - Math.pow((ny - 0.06) / 0.86, 1.65)));
        const inside = ny >= topEdge && ny <= 0.92 && ax <= halfW;
        const p = rowStart + 1 + x * 4;
        if (inside) {
          const distPin = Math.hypot(nx, ny + 0.12);
          const isPin = distPin <= 0.28 && distPin >= 0.11;
          raw[p] = isPin ? 245 : r;
          raw[p + 1] = isPin ? 255 : g;
          raw[p + 2] = isPin ? 252 : b;
          raw[p + 3] = 255;
        }
      }
    }

    const ihdr = Buffer.alloc(13);
    ihdr.writeUInt32BE(size, 0);
    ihdr.writeUInt32BE(size, 4);
    ihdr[8] = 8;
    ihdr[9] = 6;
    const sig = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);
    const pngBuf = Buffer.concat([
      sig,
      pngChunk('IHDR', ihdr),
      pngChunk('IDAT', zlib.deflateSync(raw)),
      pngChunk('IEND', Buffer.alloc(0))
    ]);

    const img = nativeImage.createFromBuffer(pngBuf, { width: size, height: size });
    this.iconCache.set(key, img);
    return img;
  }
}
