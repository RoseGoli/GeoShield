<div align="center">
  <img src="assets/icon.png" alt="GeoShield Logo" width="96" height="96" />
  <h1>GeoShield</h1>
  <p><strong>Lightweight Windows OS-Level Privacy, Geo-Spoofing, WebRTC/DNS Shield &amp; Universal VPN Kill Switch</strong></p>

  <p>
    <a href="https://github.com/RoseGoli/GeoShield/releases/latest">
      <img src="https://img.shields.io/github/v/release/RoseGoli/GeoShield?style=for-the-badge&color=16a34a&label=Release&cacheSeconds=300" alt="Latest Release" />
    </a>
    <a href="https://github.com/RoseGoli/GeoShield/actions/workflows/build-windows.yml">
      <img src="https://img.shields.io/github/actions/workflow/status/RoseGoli/GeoShield/build-windows.yml?style=for-the-badge&label=Windows%20Build" alt="Windows Build" />
    </a>
    <img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011-1f2937?style=for-the-badge" alt="Windows 10/11" />
    <img src="https://img.shields.io/badge/License-MIT-374151?style=for-the-badge" alt="MIT License" />
  </p>
</div>

---

## Overview

**GeoShield** brings the privacy guarantees of advanced browser extensions (*Location Guard*, *WebRTC Leak Prevent*, *Timezone Spoof*) directly to the **Windows operating system level**, wrapped in a compact, commercial-grade desktop app inspired by modern VPN utilities.

Turn on the single master power switch—GeoShield automatically detects your VPN public IP, aligns your Windows timezone and region, locks hardware location sensors, enforces OS-level WebRTC and DNS/IPv6 leak blocks, and arms a **universal VPN Kill Switch** that immediately cuts off non-VPN internet traffic if your VPN drops or stalls.

---

## Screenshots

<div align="center">
  <table>
    <tr>
      <td align="center">
        <img src="docs/screenshots/main-protected.png" alt="GeoShield Main Protected View" width="240" /><br />
        <sub><strong>Main Dashboard</strong> — One-click power toggle, vector country flags &amp; quick profiles</sub>
      </td>
      <td align="center">
        <img src="docs/screenshots/shield-hover.png" alt="Active Shields Hover Inspector" width="240" /><br />
        <sub><strong>Live Shield Inspector</strong> — Hover any shield for real-time STUN, DNS &amp; Kill Switch telemetry</sub>
      </td>
    </tr>
    <tr>
      <td align="center">
        <img src="docs/screenshots/profiles-manager.png" alt="Custom Profiles Manager" width="240" /><br />
        <sub><strong>Custom Profiles</strong> — Create, edit, delete &amp; run presets in one click</sub>
      </td>
      <td align="center">
        <img src="docs/screenshots/settings.png" alt="Settings Panel" width="240" /><br />
        <sub><strong>Settings Drawer</strong> — Kill Switch, Strict WebRTC, IPv6 block &amp; rollback controls</sub>
      </td>
    </tr>
  </table>
</div>

---

## Key Features

- **Ultra-Light Native Tauri v2 Architecture (Rust + WebView2)** — Rebuilt in native Rust with Windows Edge WebView2: **5.3 MB single executable** (~18x smaller than Electron), **~33 MB RAM**, instant startup (< 0.2s), and direct Win32 Registry API calls (< 1 ms) with zero Chromium/Node bloat.
- **One-Click Automatic Protection** — Automatically detects your VPN IP (with multi-provider GeoIP failover: `ipwho.is` → `ip.realix.pro` → `ipapi.co` → `ip-api.com` → `freeipapi.com`), syncs Windows timezone (`tzutil`), locks hardware Wi-Fi/GPS location fallback, and applies WebRTC, DNS, and IPv6 shields automatically.
- **Wi-Fi-Safe Universal VPN Kill Switch** — Monitors active interfaces smoothly in background Rust tasks (zero idle CPU). Supports all Windows VPN protocols & clients. If your VPN drops or stalls, GeoShield blocks browsers, WebRTC STUN, HTTP, and IPv6 on non-VPN adapters **without touching Windows Firewall's global outbound policy**—so Wi-Fi, DHCP, LAN, and VPN client reconnects never break.
- **Guaranteed Restore on Exit, Crash & PC Shutdown** — Automatically restores original timezone, GeoID, DNS, browser policies, and removes all firewall rules on app quit, Windows shutdown/logoff (`SetConsoleCtrlHandler`), and registers a crash-safe `RunOnce` boot recovery script so a sudden power loss never leaves stale rules behind.
- **Custom Profiles (Max Privacy Default)** — Ships with 2 streamlined profiles (**Max Privacy** active by default with Strict WebRTC + Kill Switch + IPv6/DNS/Timezone/Locale sync, plus **Balanced**), and lets you create, edit, reorder, delete, and activate custom profiles in one click from the main screen or system tray.
- **Instant In-Place Updates from GitHub (~6 MB)** — Checks GitHub Releases automatically on launch (or on demand in Settings → *Software Update*), streams the tiny native `.exe` with live progress, and atomically swaps in-place without uninstalling or reinstalling.
- **OS-Level WebRTC Leak Prevention + Live STUN Probe** — Writes official Windows Enterprise Policies (`WebRtcIPHandling`) via direct Win32 Registry APIs for **Chrome, Edge, Brave, and Firefox** and applies Windows Defender Firewall outbound UDP STUN rules (VPN-interface scoped or global Strict mode). Includes a built-in native Rust **RFC 5389 UDP STUN client** to detect real WebRTC leaks in real time.
- **DNS & IPv6 Leak Prevention** — Disables Windows **Smart Multi-Homed Name Resolution**, blocks outbound TCP/UDP port `53` on physical non-VPN adapters, optionally blocks global IPv6 (`2000::/3`) on IPv4-only VPNs, and flushes the Windows DNS resolver cache.
- **Bundled Browser Companion Extension** — Optional Manifest V3 extension (`browser-companion/`) synced via a read-only localhost bridge (`127.0.0.1:47821`) for exact `navigator.geolocation` coordinate spoofing (with realistic ±35m jitter) and `Intl.DateTimeFormat` consistency inside browsers.
- **Crash-Safe Snapshot & Clean Rollback** — Snapshots your original Windows timezone, GeoID, locale, registry keys, and firewall outbound policy to `%APPDATA%\geoshield\GeoShieldData\original_snapshot.json` before making changes, restoring cleanly when you switch Protection OFF, click *Restore Defaults*, or exit.
- **Auto Administrator Elevation** — Built with `requireAdministrator` embedded in the Windows executable manifest so double-clicking prompts UAC cleanly for full OS protection.

---

## Download & Installation

1. Go to the **[Latest Release (v2.0.0)](https://github.com/RoseGoli/GeoShield/releases/latest)**.
2. Download either:
   - **[`GeoShield-Portable.exe`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Portable.exe)** — Ultra-light standalone native executable (**5.3 MB**, no install required, supports instant in-place updates!)
   - **[`GeoShield-Setup-2.0.0.exe`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Setup-2.0.0.exe)** — Lightweight Windows installer (**3.8 MB**) with Start Menu & Desktop shortcut
3. Double-click to launch (click **Run as Admin** inside the app when prompted for full OS-level Firewall/Timezone/Policy protection).

### Optional: Load the Browser Companion Extension (Chrome / Edge / Brave)
1. Open `chrome://extensions` (or `edge://extensions` / `brave://extensions`).
2. Enable **Developer mode** → click **Load unpacked**.
3. Select the `browser-companion` folder (or click **Open Extension Folder** inside GeoShield → Settings).

---

## Building from Source (Windows 10 / 11)

### Prerequisites
- Windows 10 or Windows 11 (64-bit) with WebView2 Runtime (built-in)
- Rust stable toolchain (`rustup`) + MSVC C++ Build Tools
- Node.js 20+ (only for TypeScript UI compilation & Tauri CLI)

### Commands
```powershell
git clone https://github.com/RoseGoli/GeoShield.git
cd GeoShield
npm install
npm run typecheck
npm run dev
```

### Build Windows `.exe` Packages Locally
```powershell
npm run build
```
Outputs are created in `src-tauri/target/release/`:
- `geoshield.exe` (standalone portable executable, ~6–8 MB)
- `bundle/nsis/GeoShield_2.0.0_x64-setup.exe` (lightweight installer)

GitHub Actions automatically builds and verifies Windows `.exe` artifacts via [.github/workflows/build-windows.yml](.github/workflows/build-windows.yml).

---

## Realistic Windows Architecture & Security Notes

- **Zero Telemetry & Zero Hardcoded Secrets:** GeoShield never collects analytics, telemetry, or credentials. All state stays strictly local in `%APPDATA%\geoshield`.
- **Geolocation Spoofing:** Windows does not provide a user-mode API to inject custom GPS/Wi-Fi coordinates directly into the Windows Location Framework without a code-signed UMDF2 Virtual Location Sensor driver. GeoShield locks down Windows hardware Location Sensors to prevent Wi-Fi/GPS leaks, updates Windows GeoID, and serves active coordinates over `127.0.0.1:47821` to the included Browser Companion extension.
- **WebRTC Policies:** Browsers apply updated `HKLM\SOFTWARE\Policies` WebRTC rules on browser restart (or via `chrome://policy` → *Reload policies*).
- **Firewall Kill Switch Recovery:** If Windows loses power while the Kill Switch is engaged, relaunching GeoShield or clicking **Unlock / Restore Defaults** immediately restores Windows Firewall outbound policy to `Allow`.

---

## License

Released under the [MIT License](LICENSE).
