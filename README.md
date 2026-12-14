<a id="top"></a>
<div align="center">
  <img src="assets/icon.png" alt="GeoShield Logo" width="104" height="104" />
  <h1>GeoShield</h1>
  <p><strong>Ultra-Light Native Windows, Linux &amp; macOS Privacy, Geo-Spoofing, Zero-ECS DNS/WebRTC Shield &amp; Universal VPN Kill Switch</strong></p>

  <!-- Badges -->
  <p>
    <a href="https://github.com/RoseGoli/GeoShield/releases/latest">
      <img src="https://img.shields.io/github/v/release/RoseGoli/GeoShield?style=for-the-badge&color=16a34a&label=Release&cacheSeconds=300" alt="Latest Release" />
    </a>
    <a href="https://github.com/RoseGoli/GeoShield/actions/workflows/build-windows.yml">
      <img src="https://img.shields.io/github/actions/workflow/status/RoseGoli/GeoShield/build-windows.yml?style=for-the-badge&label=Win%20%2B%20Linux%20%2B%20macOS%20CI" alt="Windows, Linux and macOS Build" />
    </a>
    <img src="https://img.shields.io/badge/Stack-Tauri%20v2%20%2B%20Rust-0f766e?style=for-the-badge" alt="Tauri v2 + Rust" />
    <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20macOS-1f2937?style=for-the-badge" alt="Windows, Linux and macOS" />
    <img src="https://img.shields.io/badge/License-MIT-374151?style=for-the-badge" alt="MIT License" />
  </p>

  <!-- Language Switcher -->
  <p>
    🌐 <strong>Language:</strong>
    &nbsp;<strong><img src="docs/flags/gb.svg" width="18" height="12" alt="EN" />&#x200E; English</strong>&#x200E;
    &nbsp;|&nbsp;&#x200E;<a href="docs/README.ru.md"><img src="docs/flags/ru.svg" width="18" height="12" alt="RU" />&#x200E; Русский</a>&#x200E;
    &nbsp;|&nbsp;&#x200E;<a href="docs/README.fa.md"><img src="docs/flags/ir.svg" width="18" height="12" alt="FA" />&#x200E; فارسی&#x200E;</a>&#x200E;
    &nbsp;|&nbsp;&#x200E;<a href="docs/README.ar.md"><img src="docs/flags/sa.svg" width="18" height="12" alt="AR" />&#x200E; العربية&#x200E;</a>
  </p>

  <!-- Quick Navigation Menu -->
  <p>
    <a href="#overview">🧭 Overview</a> •
    <a href="#features">✨ Features</a> •
    <a href="#screenshots">📸 Screenshots</a> •
    <a href="#download">⬇️ Download</a> •
    <a href="#companion">🧩 Companion</a> •
    <a href="#diagnostics">🩺 Diagnostics</a> •
    <a href="#architecture">🏗️ Architecture</a> •
    <a href="#build">🛠️ Build</a> •
    <a href="#security">🔐 Security</a>
  </p>
</div>

---

<a id="overview"></a>
## 🧭 Overview

**GeoShield** brings enterprise-grade privacy and anti-leak protection directly to your **Windows, Linux & macOS operating system**—going far beyond browser extensions. Built natively on **Tauri v2 (Rust + WebView2 / WebKitGTK / WKWebView)**, GeoShield ships as a **~5.4 MB** Windows portable binary (**~3 MB** Linux `.deb`, **~6.7 MB** macOS Universal `.dmg`, **~33 MB RAM**) with sub-second startup and zero Electron bloat.

Flip one master power switch: GeoShield detects your active VPN exit IP, aligns your OS timezone and country/locale across **600 IANA zones & 249 countries**, enforces **Zero-ECS encrypted DNS-over-HTTPS**, locks down hardware location sensors and WebRTC (including local LAN IP scrubbing), and arms a **Wi-Fi-safe universal VPN Kill Switch** that stops leaks the instant your VPN drops—without ever locking out Wi-Fi, DHCP, or VPN reconnects.

---

<a id="features"></a>
## ✨ Key Features

| Module | What GeoShield Does |
| :--- | :--- |
| ⚡ **Native Tauri v2 + Rust** | **~5.4 MB** Windows portable `.exe` (**~4.0 MB** NSIS installer), **~3.0 MB** Linux `.deb`, universal `.AppImage`, and **~6.7 MB** macOS Universal `.dmg` (Apple Silicon + Intel). Direct Win32 Registry (`winreg`), Linux `nftables`/`timedatectl`, and macOS `pf`/`systemsetup` calls with **~33 MB RAM** and Per-Monitor DPI scaling. |
| 🌍 **Worldwide Geo & Timezone Sync** | Multi-provider GeoIP failover (`ipwho.is` → `ip.realix.pro` → `ipapi.co` → `ip-api.com` → `freeipapi.com`). Maps all **600 Unicode CLDR + IANA** timezones across **144 Windows zones** with region-isolated fallback (no cross-continent drift even on stripped Windows), updates **GeoID & BCP-47 Locale for 249 ISO countries**, and ships **59 global VPN hub presets**. |
| 🔒 **Zero-ECS DNS & IPv6 Shield** | Enforces ECS-free encrypted DNS-over-HTTPS (**Cloudflare `1.1.1.1` / `1.0.0.1`**) via browser Enterprise Policies (`BuiltInDnsClientEnabled`, `DnsOverHttpsMode = automatic`, Firefox `TRR mode 2`) + Windows 11 `EnableAutoDoh`, preventing ISP UDP-53 hijackers & Google DNS from broadcasting your real subnet via **EDNS Client Subnet (ECS)** while never breaking normal OS domain resolution. Uses browser-scoped physical-NIC port `53` blocking on Windows (preserving normal OS DNS on Linux & macOS) and blocks IPv6 (`2000::/3`) on IPv4-only VPNs. |
| 📡 **WebRTC & Location Sensor Lockdown** | Enforces OS-level browser policies (`WebRtcIPHandling`) across **Chrome, Edge, Brave, Vivaldi, Opera, and Firefox**, locks all Windows hardware Location Consent & `LocationAndSensors` layers (including `NonPackaged` Win32 apps & Firefox Windows Location), blocks STUN UDP/TCP via firewall (`netsh` / `nftables` / `pf`), and includes a built-in native Rust **RFC 5389 UDP STUN leak probe**. |
| 🛑 **Wi-Fi-Safe Universal VPN Kill Switch** | Works with **every VPN client** (WireGuard, OpenVPN, V2Ray/v2RayTun, Sing-Box, Throne, Clash, Hiddify, Nekoray, Proton, Mullvad, Nord, Windscribe, Tailscale, WARP, IKEv2/PPP/TUN). Uses 2-step confirmation debounce and atomic rules (**never** modifies Windows global `DefaultOutboundAction` or `/etc/pf.conf`), so Wi-Fi, DHCP, LAN, and VPN reconnection always stay healthy. |
| ♻️ **Guaranteed Restore (Quit / Crash / Shutdown)** | Synchronously restores original timezone, GeoID, locale, DNS/DoH policies, browser policies, and removes all `GeoShield_*` firewall rules / `nftables` tables / macOS `pf` `com.geoshield` anchor on app quit, `SIGTERM`/`SIGINT`, or Windows shutdown/logoff (`SetConsoleCtrlHandler`), backed by crash-safe boot recovery scripts. |
| 🧩 **Full-Parity Browser Companion (MV3)** | Bundled Manifest V3 extension (`browser-companion/`) running in `world: "MAIN"` at `document_start` over localhost (`127.0.0.1:47821`): spoofs `navigator.geolocation` + `permissions.query`, ICU-consistent `Intl.DateTimeFormat` + `Date.prototype` + `document.lastModified`, `navigator.language(s)` + MV3 `Accept-Language` HTTP header, strips public & local LAN IPs (`10.x`, `172.16-31.x`, `192.168.x`) from `RTCPeerConnection` SDP & `getStats()`, and masks `Function.prototype.toString`. |
| 🎛️ **Custom Profiles & Tray Control** | Ships with **Max Privacy** (default) and **Balanced** profiles, plus full create/edit/delete/reorder support and instant switching from the dashboard or system tray / macOS menu bar. |
| 🔄 **Atomic In-Place Auto-Updater** | Checks GitHub Releases directly inside the app, validates binary headers (`MZ` on Windows, `ELF` on Linux AppImage, non-HTML DMG on macOS), atomically swaps Windows/Linux binaries in-place (or opens the macOS `.dmg`), and relaunches cleanly. |
| 🩺 **Bounded Logger & Diagnostic Export** | Lightweight rotating log files (capped at **512 KB** total, auto-pruned after 7 days) + one-click privacy-safe **Export Diagnostic Report** in Settings for fast troubleshooting. |

---

<a id="screenshots"></a>
## 📸 Screenshots

<div align="center">
  <table>
    <tr>
      <td align="center">
        <img src="docs/screenshots/main-protected.png" alt="GeoShield Main Protected View" width="240" /><br />
        <sub><strong>🛡️ Main Dashboard</strong> — One-click power toggle, country flags &amp; quick profiles</sub>
      </td>
      <td align="center">
        <img src="docs/screenshots/shield-hover.png" alt="Active Shields Hover Inspector" width="240" /><br />
        <sub><strong>🔍 Live Shield Inspector</strong> — Hover any shield for real-time STUN, DoH/ECS, Zone &amp; Kill Switch status</sub>
      </td>
    </tr>
    <tr>
      <td align="center">
        <img src="docs/screenshots/profiles-manager.png" alt="Custom Profiles Manager" width="240" /><br />
        <sub><strong>🎛️ Custom Profiles</strong> — Create, edit, reorder, delete &amp; switch presets in one click</sub>
      </td>
      <td align="center">
        <img src="docs/screenshots/settings.png" alt="Settings Panel" width="240" /><br />
        <sub><strong>⚙️ Settings Drawer</strong> — Kill Switch, Strict WebRTC, IPv6 block, updates &amp; diagnostics</sub>
      </td>
    </tr>
  </table>
</div>

---

<a id="download"></a>
## ⬇️ Download & Installation

Open the **[Latest Release (v2.9.0)](https://github.com/RoseGoli/GeoShield/releases/latest)** and pick your platform:

### 🪟 Windows 10 / 11 (x64)
- **[`GeoShield-Portable.exe`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Portable.exe)** — Single standalone executable (**~5.6 MB**, no installation required, instant in-place updates)
- **[`GeoShield-Setup-2.9.0.exe`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Setup-2.9.0.exe)** — Lightweight NSIS installer (**~4.2 MB**) with Start Menu & Desktop shortcut

> 💡 GeoShield embeds `requireAdministrator` on Windows so launching prompts UAC automatically for full OS-level Timezone, Firewall, and Registry protection.

### 🐧 Linux (x86_64)
- **[`GeoShield-Linux-x86_64.AppImage`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Linux-x86_64.AppImage)** — Universal portable AppImage (`chmod +x` and run; supports in-place updates, `pkexec` elevation, X11 & Wayland):
  ```bash
  chmod +x GeoShield-Linux-x86_64.AppImage
  ./GeoShield-Linux-x86_64.AppImage
  ```
- **[`GeoShield-Linux-2.9.0-amd64.deb`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Linux-2.9.0-amd64.deb)** — Native Debian / Ubuntu / Mint / Pop!_OS package (**~3.0 MB**):
  ```bash
  sudo apt install ./GeoShield-Linux-2.9.0-amd64.deb
  ```

> 💡 On Linux, click **Run as Admin** inside GeoShield to elevate cleanly via Polkit (`pkexec`)—or launch directly with `sudo ./GeoShield-Linux-x86_64.AppImage` (GeoShield automatically bridges `DISPLAY`/`XAUTHORITY` for X11/Wayland).

### 🍎 macOS (Apple Silicon & Intel Universal)
- **[`GeoShield-macOS-Universal.dmg`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-macOS-Universal.dmg)** — Native Universal macOS disk image (macOS 12+, Apple Silicon M1–M4 & Intel x86_64)
  1. Open `GeoShield-macOS-Universal.dmg` and drag **GeoShield** into **Applications**.
  2. If macOS Gatekeeper warns on an unsigned build, run once in Terminal:
     ```bash
     xattr -cr /Applications/GeoShield.app
     ```
  3. Launch GeoShield and click **Run as Admin** to enable full OS-level `pf` firewall, `systemsetup` timezone, and browser policy protections.

---

<a id="companion"></a>
## 🧩 Browser Companion Extension

For complete browser-level parity (Geolocation coordinates, ICU Timezone, `Accept-Language` HTTP headers, and local LAN WebRTC IP scrubbing):

1. Open `chrome://extensions` (or `edge://extensions` / `brave://extensions` / `vivaldi://extensions`).
2. Enable **Developer mode** (top-right).
3. Click **Load unpacked** and select the `browser-companion/` folder (or click **Open Extension Folder** in GeoShield → **Settings**).
4. After enabling Shield for the first time, **restart your browser once** (or open `chrome://policy` → **Reload policies**) so Chromium/Firefox picks up the `DnsOverHttpsMode = automatic` & WebRTC Enterprise Policies immediately.

---

<a id="diagnostics"></a>
## 🩺 Diagnostics & Logging

If a VPN tunnel isn't detected or you want to inspect active firewall rules:
1. Open **Settings** → **Diagnostics & Logs**.
2. Click **Export Diagnostic Report** — GeoShield generates a compact, privacy-safe report (redacting personal details) containing active interfaces, VPN process detection, live firewall rules, proxy state, and recent rotated logs, then reveals it directly in your file manager.
3. Log storage is strictly bounded (**256 KB × 2 rotating files = 512 KB max**) and automatically prunes files older than **7 days**.

---

<a id="architecture"></a>
## 🏗️ Project Structure

```text
GeoShield/
├── src-tauri/                     # Native Rust backend (Tauri v2)
│   ├── src/
│   │   ├── main.rs                # Entrypoint, Linux X11/Wayland/root & signal guards
│   │   ├── lib.rs                 # Tauri commands, system tray, DPI & shutdown hooks
│   │   ├── coordinator.rs         # Async state store, VPN watcher, leak audit & profiles
│   │   ├── protections.rs         # Windows TZ, Location, DoH/ECS, WebRTC, IPv6 & Kill Switch
│   │   ├── protections_linux.rs   # Linux timedatectl, nftables, DoH/WebRTC policies & Kill Switch
│   │   ├── protections_macos.rs   # macOS systemsetup, pf anchor, DoH/WebRTC policies & Kill Switch
│   │   ├── geo_data.rs            # 600 CLDR/IANA zones, 144 Windows TZ & 249 ISO countries
│   │   ├── timezone.rs            # Region-isolated TZ resolver & Windows/Linux/macOS TZ switcher
│   │   ├── presets.rs             # 59 global VPN hub location presets
│   │   ├── vpn_detector.rs        # Universal Windows, Linux & macOS VPN tunnel/interface detector
│   │   ├── geoip.rs               # Multi-provider GeoIP failover & IPv6 leak probe
│   │   ├── stun.rs                # Native RFC 5389 UDP STUN leak client
│   │   ├── recovery.rs            # Synchronous shutdown restore & crash recovery scripts
│   │   ├── updater.rs             # GitHub Releases check & atomic in-place binary swap / DMG
│   │   ├── logger.rs              # Bounded 512 KB rotating logger & diagnostic exporter
│   │   ├── bridge.rs              # Localhost 127.0.0.1:47821 extension bridge (CORS & timeout guarded)
│   │   ├── win_utils.rs           # Win32 Registry/UAC/Mutex, Linux pkexec & macOS osascript elevation
│   │   └── models.rs              # Shared camelCase IPC data models
│   ├── icons/                     # Full desktop icon set (32–512px PNG, ICO, macOS ICNS)
│   ├── build.rs                   # Embeds requireAdministrator + PerMonitorV2 manifest
│   └── tauri.conf.json            # Tauri v2 window, CSP & NSIS/Deb/AppImage/DMG bundle config
├── src/
│   ├── renderer/                  # Matte-dark WebView UI (HTML, CSS, TS + tauri-bridge.js)
│   └── shared/types.ts            # Frontend TypeScript interfaces
├── browser-companion/             # Manifest V3 Chrome/Edge/Brave/Vivaldi/Opera extension
├── docs/                          # Multilingual guides (RU, FA, AR) & screenshots
└── .github/workflows/             # Automated Windows x64 + Linux x86_64 + macOS Universal CI/CD
```

---

<a id="build"></a>
## 🛠️ Building from Source

### Prerequisites
- **Windows:** Windows 10/11 (x64) with WebView2 Runtime, Rust stable (`rustup`), Visual Studio C++ Build Tools, Node.js 22+
- **Linux (Debian/Ubuntu):** Rust stable, Node.js 22+, and GTK/WebKit dev headers:
  ```bash
  sudo apt install -y libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev patchelf
  ```
- **macOS (12+):** Xcode Command Line Tools (`xcode-select --install`), Rust stable (`rustup target add aarch64-apple-darwin x86_64-apple-darwin`), Node.js 22+

### Development & Verification
```bash
git clone https://github.com/RoseGoli/GeoShield.git
cd GeoShield
npm install
npm run typecheck
npm run build:ui
cd src-tauri && cargo test --lib && cargo clippy --all-targets -- -D warnings && cd ..
npm run dev
```

### Build Production Binaries
```bash
npm run build         # Windows (.exe + NSIS)
npm run build:linux   # Linux (.deb + .AppImage)
npm run build:macos   # macOS Universal (.dmg for Apple Silicon + Intel)
```
Outputs are generated in `src-tauri/target/release/` (or `target/universal-apple-darwin/release/` on macOS). Every `v*` git tag push automatically builds and publishes all 5 Windows, Linux & macOS artifacts via [.github/workflows/build-windows.yml](.github/workflows/build-windows.yml).

---

<a id="security"></a>
## 🔐 Security & Privacy Notes

- **Zero Telemetry & Local-Only Storage:** GeoShield collects zero analytics or tracking data. All profiles, logs, and original system snapshots remain strictly local (`%APPDATA%\GeoShield\GeoShieldData` on Windows, `~/.config/GeoShield` on Linux, `~/Library/Application Support/GeoShield` on macOS).
- **Crash-Safe Network Recovery:** GeoShield **never** alters Windows Firewall's global `DefaultOutboundAction` or edits macOS `/etc/pf.conf` on disk. Even after sudden power loss, armed recovery scripts sweep all `GeoShield_*` / `nftables` / `pf` anchor rules and restore original settings cleanly.
- **Why Different Sites May Show Different Exit IPs:** GeoShield protects DNS/ECS, WebRTC, IPv6, Timezone, and Geolocation, while your actual exit IP and Datacenter/Residential classification are determined by your VPN server and its routing rules. For AI platforms (such as Claude), routing all traffic through a single clean fixed VPN endpoint is recommended.

---

## 📄 License

Released under the [MIT License](LICENSE).

<div align="center">
  <a href="#top">⬆️ Back to Top</a>
</div>
