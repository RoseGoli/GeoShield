<div align="center">
  <img src="assets/icon.png" alt="GeoShield Logo" width="96" height="96" />
  <h1>GeoShield</h1>
  <p><strong>Ultra-Light Native Windows &amp; Linux Privacy, Geo-Spoofing, WebRTC/DNS Shield &amp; Universal VPN Kill Switch</strong></p>

  <p>
    <a href="https://github.com/RoseGoli/GeoShield/releases/latest">
      <img src="https://img.shields.io/github/v/release/RoseGoli/GeoShield?style=for-the-badge&color=16a34a&label=Release&cacheSeconds=300" alt="Latest Release" />
    </a>
    <a href="https://github.com/RoseGoli/GeoShield/actions/workflows/build-windows.yml">
      <img src="https://img.shields.io/github/actions/workflow/status/RoseGoli/GeoShield/build-windows.yml?style=for-the-badge&label=Windows%20%2B%20Linux%20Build" alt="Windows and Linux Build" />
    </a>
    <img src="https://img.shields.io/badge/Stack-Tauri%20v2%20%2B%20Rust-0f766e?style=for-the-badge" alt="Tauri v2 + Rust" />
    <img src="https://img.shields.io/badge/Platform-Windows%2010%2F11%20%7C%20Linux-1f2937?style=for-the-badge" alt="Windows 10/11 and Linux" />
    <img src="https://img.shields.io/badge/License-MIT-374151?style=for-the-badge" alt="MIT License" />
  </p>
</div>

---

## Overview

**GeoShield** brings the privacy guarantees of browser extensions (*Location Guard*, *WebRTC Leak Prevent*, *Timezone Spoof*) directly to the **Windows operating system level**, built on **Tauri v2 (Rust + Windows WebView2)** so the entire app is a **5.3 MB** native executable using **~33 MB RAM**.

Flip the single master power switch—GeoShield detects your VPN public IP, aligns your Windows timezone and region, locks hardware location sensors, enforces OS-level WebRTC and DNS/IPv6 leak blocks, and arms a **Wi-Fi-safe universal VPN Kill Switch** that stops leaks if your VPN drops without ever breaking Wi-Fi or DHCP.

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
        <sub><strong>Live Shield Inspector</strong> — Hover any shield for real-time STUN, DNS, Zone &amp; Kill Switch status</sub>
      </td>
    </tr>
    <tr>
      <td align="center">
        <img src="docs/screenshots/profiles-manager.png" alt="Custom Profiles Manager" width="240" /><br />
        <sub><strong>Custom Profiles</strong> — Create, edit, reorder, delete &amp; run presets in one click</sub>
      </td>
      <td align="center">
        <img src="docs/screenshots/settings.png" alt="Settings Panel" width="240" /><br />
        <sub><strong>Settings Drawer</strong> — Kill Switch, Strict WebRTC, IPv6 block, updates &amp; rollback</sub>
      </td>
    </tr>
  </table>
</div>

---

## Key Features

- **Ultra-Light Native Tauri v2 (Rust + WebView2)** — **5.3 MB** standalone `.exe` (**3.8 MB** installer), **~33 MB RAM**, sub-second startup, and direct Win32 Registry API calls (`winreg`, < 1 ms) with zero Electron/Chromium/Node runtime bloat.
- **One-Click Worldwide Protection (600 IANA Zones · 249 Countries)** — Detects your VPN public IP with multi-provider failover (`ipwho.is` → `ip.realix.pro` → `ipapi.co` → `ip-api.com` → `freeipapi.com`), maps all **600 Unicode CLDR + IANA tzdb** timezones across all **144 Windows timezones** with strict region-isolated fallback (works even on stripped Windows builds without cross-continent drift), updates official Microsoft Windows **GeoID & BCP-47 Locale for all 249 ISO countries**, locks hardware Wi-Fi/GPS location fallback, and refreshes all shields immediately.
- **Wi-Fi-Safe Universal VPN Kill Switch** — Supports all Windows VPN clients (WireGuard, OpenVPN, V2Ray/v2RayTun, Sing-Box, Clash, Hiddify, Proton, Mullvad, Windscribe, Nord, Tailscale, WARP, IKEv2/PPP/TUN, etc.). If your VPN drops, GeoShield blocks browsers, WebRTC STUN, HTTP, and IPv6 on physical adapters **without modifying Windows Firewall's global `DefaultOutboundAction`**—so Wi-Fi, DHCP, LAN, and VPN client reconnects never lock out.
- **Guaranteed Restore on Quit, Crash & PC Shutdown** — Synchronously restores original timezone, GeoID, locale, browser policies, DNS policy, and removes all GeoShield firewall rules on app quit or Windows shutdown/logoff (`SetConsoleCtrlHandler`), plus arms a crash-safe `RunOnce` boot recovery script for sudden power loss.
- **Custom Profiles (Max Privacy Default)** — Includes **Max Privacy** (active by default: Strict WebRTC + Kill Switch + IPv6/DNS/Timezone/Locale sync) and **Balanced**, with full CRUD, drag-and-drop & arrow reordering, and quick switching from the main view or system tray.
- **Instant Atomic In-Place Updates** — Checks GitHub Releases directly inside the app, validates the binary (`MZ` on Windows, `ELF` on Linux AppImage), atomically swaps the executable in-place (zero uninstall/reinstall and auto-syncs Windows Installed Apps `DisplayVersion`), and relaunches cleanly.
- **OS-Level WebRTC & Location Sensor Lockdown + Native Rust STUN Probe** — Writes Windows Enterprise Policies (`WebRtcIPHandling`) for **Chrome, Edge, Brave, Vivaldi, Opera, and Firefox**, locks all Windows Location consent & `LocationAndSensors` layers (including `NonPackaged` Win32 browser access & Firefox Windows location provider), enforces Windows Firewall UDP/TCP STUN blocks, and includes a built-in native Rust **RFC 5389 UDP STUN client**.
- **DNS, ECS & IPv6 Leak Prevention (Zero EDNS Client Subnet Leak)** — Enforces ECS-free encrypted DNS-over-HTTPS (**Cloudflare `1.1.1.1` + Quad9 `9.9.9.9`**) via browser Enterprise Policies (Chrome, Edge, Brave, Vivaldi, Opera, Firefox) so transparent ISP UDP-53 hijackers & Google DNS can NEVER broadcast your real ISP subnet via EDNS Client Subnet (ECS); disables Windows **Smart Multi-Homed Name Resolution**, blocks browser outbound port `53` on physical adapters (without starving TUN VPNs or Telegram), and blocks IPv6 (`2000::/3`) on IPv4-only VPNs.
- **Full-Parity Browser Companion Extension (`v2.3.0`)** — Manifest V3 extension (`browser-companion/`) running in `world: "MAIN"` at `document_start` over a localhost-only bridge (`127.0.0.1:47821`): deterministic brand-compliant `navigator.geolocation` + `permissions.query`, full ICU-consistent `Intl.DateTimeFormat` + `Date.prototype` getters/formatters + `document.lastModified`, `navigator.language(s)` + `Intl.*` + MV3 `Accept-Language` HTTP header alignment, strict `RTCPeerConnection` + `getStats()` scrubbing, and native `Function.prototype.toString` masking.
- **Run as Administrator by Default** — Embeds `requireAdministrator` in the Windows manifest so double-clicking prompts UAC cleanly for full OS-level Timezone, Firewall, and Registry protection.

---

## Download & Installation

1. Open the **[Latest Release (v2.8.0)](https://github.com/RoseGoli/GeoShield/releases/latest)**.
2. Choose your platform:
   - **Windows 10 / 11 (x64):**
     - **[`GeoShield-Portable.exe`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Portable.exe)** — Single standalone executable (**~5.4 MB**, no install required, instant in-place updates)
     - **[`GeoShield-Setup-2.8.0.exe`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Setup-2.8.0.exe)** — Lightweight Windows installer (**~4.0 MB**) with Start Menu & Desktop shortcut
   - **Linux (x86_64):**
     - **[`GeoShield-Linux-x86_64.AppImage`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Linux-x86_64.AppImage)** — Portable universal Linux AppImage (`chmod +x` and run; supports instant in-place updates, `sudo`, & `pkexec` elevation)
     - **[`GeoShield-Linux-2.8.0-amd64.deb`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Linux-2.8.0-amd64.deb)** — Native Debian/Ubuntu/Mint/Pop!_OS package (`sudo apt install ./GeoShield-Linux-2.8.0-amd64.deb`)
3. Launch GeoShield and approve elevation (UAC on Windows / Polkit `pkexec` on Linux) for full OS-level Timezone, Firewall (`netsh`/`nftables`), and Browser Policy protection.

### Optional: Browser Companion Extension (Chrome / Edge / Brave)
1. Open `chrome://extensions` (or `edge://extensions` / `brave://extensions`).
2. Enable **Developer mode** → click **Load unpacked**.
3. Select the `browser-companion` folder (or click **Open Extension Folder** in GeoShield → Settings).

---

## Project Structure

```text
GeoShield/
├── src-tauri/               # Native Rust backend (Tauri v2)
│   ├── src/
│   │   ├── lib.rs           # Tauri commands, system tray & shutdown hooks
│   │   ├── coordinator.rs   # State store, VPN watcher, leak audit & profiles
│   │   ├── protections.rs   # Timezone, Location, WebRTC, DNS/IPv6 & Kill Switch
│   │   ├── recovery.rs      # Sync shutdown restore & RunOnce crash recovery
│   │   ├── updater.rs       # GitHub Releases check & atomic in-place swap
│   │   ├── vpn_detector.rs  # Fast universal Windows VPN adapter detector
│   │   ├── geoip.rs         # Multi-provider GeoIP + IPv6 leak probe
│   │   ├── stun.rs          # Native RFC 5389 UDP STUN client
│   │   ├── bridge.rs        # Localhost 127.0.0.1:47821 extension bridge
│   │   ├── win_utils.rs     # Native Win32 Registry, UAC, Admin & Mutex utils
│   │   ├── presets.rs       # 35 location presets & IANA→Windows TZ map
│   │   └── models.rs        # Shared camelCase JSON IPC models
│   ├── build.rs             # Embeds requireAdministrator Windows manifest
│   └── tauri.conf.json      # Tauri v2 window, CSP & NSIS bundle config
├── src/
│   ├── renderer/            # Matte-dark WebView2 UI (HTML, CSS, TS + tauri-bridge.js)
│   └── shared/types.ts      # Frontend TypeScript interfaces
├── browser-companion/       # Optional Chrome/Edge/Brave Manifest V3 extension
└── .github/workflows/       # Automated Windows x64 CI/CD release pipeline
```

---

## Building from Source (Windows 10 / 11)

### Prerequisites
- Windows 10 or Windows 11 (64-bit) with built-in WebView2 Runtime
- Rust stable toolchain (`rustup`) + Visual Studio C++ Build Tools
- Node.js 20+ (for TypeScript UI compilation & Tauri CLI)

### Development & Verification
```powershell
git clone https://github.com/RoseGoli/GeoShield.git
cd GeoShield
npm install
npm run typecheck
cd src-tauri; cargo clippy --all-targets -- -D warnings; cd ..
npm run dev
```

### Build Production Windows `.exe` Packages
```powershell
npm run build
```
Build outputs are generated in `src-tauri/target/release/`:
- `geoshield.exe` — Standalone portable executable (~5.3 MB)
- `bundle/nsis/GeoShield_2.2.0_x64-setup.exe` — NSIS Windows installer (~3.8 MB)

GitHub Actions automatically builds and attaches both binaries on every `v*` tag push via [.github/workflows/build-windows.yml](.github/workflows/build-windows.yml).

---

## Security & Architecture Notes

- **Zero Telemetry & Local-Only State:** GeoShield collects no analytics or telemetry. Settings and original system snapshots are stored strictly locally in `%APPDATA%\GeoShield\GeoShieldData`.
- **Geolocation Spoofing:** Windows does not expose a user-mode API to inject custom GPS coordinates directly into the Windows Location Framework without a signed UMDF2 driver. GeoShield locks Windows hardware Location ConsentStore keys to block Wi-Fi/GPS leaks, updates Windows GeoID, and serves active coordinates over `127.0.0.1:47821` to the bundled Browser Companion extension.
- **WebRTC Policies:** Browsers pick up updated `HKLM\SOFTWARE\Policies` WebRTC rules on restart (or via `chrome://policy` → *Reload policies*).
- **Crash-Safe Network Recovery:** GeoShield never modifies Windows Firewall's global `DefaultOutboundAction`. Even after sudden power loss, the armed `RunOnce` script cleans up all `GeoShield_*` firewall rules and restores original settings on next boot.

---

## License

Released under the [MIT License](LICENSE).
