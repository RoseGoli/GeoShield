<a id="top"></a>
<div align="center">
  <img src="assets/icon.png" alt="GeoShield" width="96" height="96" />
  <h1>GeoShield</h1>
  <p>System-level privacy shield for Windows, Linux, and macOS — geo/timezone sync, DNS/WebRTC/IPv6 leak protection, and a universal VPN Kill Switch.</p>

  <p>
    <a href="https://github.com/RoseGoli/GeoShield/releases/latest">
      <img src="https://img.shields.io/github/v/release/RoseGoli/GeoShield?style=for-the-badge&color=16a34a&label=Release&cacheSeconds=300" alt="Latest Release" />
    </a>
    <a href="https://github.com/RoseGoli/GeoShield/actions/workflows/build-windows.yml">
      <img src="https://img.shields.io/github/actions/workflow/status/RoseGoli/GeoShield/build-windows.yml?style=for-the-badge&label=CI" alt="Build Status" />
    </a>
    <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20macOS-1f2937?style=for-the-badge" alt="Platforms" />
    <img src="https://img.shields.io/badge/License-MIT-374151?style=for-the-badge" alt="MIT License" />
  </p>

  <p>
    <strong><img src="docs/flags/gb.svg" width="18" height="12" alt="EN" />&#x200E; English</strong>&#x200E;
    &nbsp;|&nbsp;&#x200E;<a href="docs/README.ru.md"><img src="docs/flags/ru.svg" width="18" height="12" alt="RU" />&#x200E; Русский</a>&#x200E;
    &nbsp;|&nbsp;&#x200E;<a href="docs/README.fa.md"><img src="docs/flags/ir.svg" width="18" height="12" alt="FA" />&#x200E; فارسی&#x200E;</a>&#x200E;
    &nbsp;|&nbsp;&#x200E;<a href="docs/README.ar.md"><img src="docs/flags/sa.svg" width="18" height="12" alt="AR" />&#x200E; العربية&#x200E;</a>
  </p>

  <p>
    <a href="#features">Features</a> •
    <a href="#screenshots">Screenshots</a> •
    <a href="#download">Download</a> •
    <a href="#companion">Browser Companion</a> •
    <a href="#build">Build</a> •
    <a href="#privacy">Privacy</a>
  </p>
</div>

---

<a id="features"></a>
## What It Does

Turn on one switch and GeoShield aligns your OS with your active VPN exit:

- **Timezone & Region Sync** — Detects your VPN IP and matches your system timezone and locale across 600 IANA zones and 249 countries (plus 59 quick presets).
- **DNS & IPv6 Leak Protection** — Configures Zero-ECS DNS-over-HTTPS (`1.1.1.1` / `1.0.0.1`) in Chrome, Edge, Brave, Vivaldi, Opera, and Firefox without breaking normal OS domain resolution, and blocks IPv6 leaks on IPv4-only VPNs.
- **WebRTC & Location Lockdown** — Enforces browser WebRTC policies, blocks STUN leaks at the firewall (`netsh` / `nftables` / `pf`), disables Windows location sensors, and runs a built-in UDP STUN leak test.
- **Universal VPN Kill Switch** — Works with any VPN client (WireGuard, OpenVPN, V2Ray, Sing-Box, Clash, Hiddify, Nekoray, Proton, Mullvad, Tailscale, WARP, etc.) without breaking Wi-Fi, DHCP, LAN, or VPN reconnects.
- **Browser Companion (MV3)** — Optional local extension (`127.0.0.1:47821`) that matches `navigator.geolocation`, `Intl` / `Date` timezone, `Accept-Language`, and scrubs local LAN IPs from WebRTC.
- **Clean Restore & Auto-Update** — Automatically restores all original system settings on quit, shutdown, or crash, and updates directly from GitHub Releases.

---

<a id="screenshots"></a>
## Screenshots

<div align="center">
  <table>
    <tr>
      <td align="center">
        <img src="docs/screenshots/main-protected.png" alt="Main Dashboard" width="240" /><br />
        <sub>Main Dashboard</sub>
      </td>
      <td align="center">
        <img src="docs/screenshots/shield-hover.png" alt="Shield Inspector" width="240" /><br />
        <sub>Live Shield Status</sub>
      </td>
    </tr>
    <tr>
      <td align="center">
        <img src="docs/screenshots/profiles-manager.png" alt="Custom Profiles" width="240" /><br />
        <sub>Custom Profiles</sub>
      </td>
      <td align="center">
        <img src="docs/screenshots/settings.png" alt="Settings" width="240" /><br />
        <sub>Settings &amp; Diagnostics</sub>
      </td>
    </tr>
  </table>
</div>

---

<a id="download"></a>
## Download & Install

Grab the **[latest release (v2.9.1)](https://github.com/RoseGoli/GeoShield/releases/latest)**:

### Windows (x64)
- **[GeoShield-Portable.exe](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Portable.exe)** — Standalone executable (~5.4 MB), no install needed
- **[GeoShield-Setup-2.9.1.exe](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Setup-2.9.1.exe)** — Installer (~4.0 MB) with Start Menu & Desktop shortcuts

### Linux (x86_64)
- **[GeoShield-Linux-x86_64.AppImage](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Linux-x86_64.AppImage)**
  ```bash
  chmod +x GeoShield-Linux-x86_64.AppImage
  ./GeoShield-Linux-x86_64.AppImage
  ```
- **[GeoShield-Linux-2.9.1-amd64.deb](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Linux-2.9.1-amd64.deb)** (~3.0 MB)
  ```bash
  sudo apt install ./GeoShield-Linux-2.9.1-amd64.deb
  ```
Click **Run as Admin** inside the app to elevate via Polkit (`pkexec`), or launch with `sudo`.

### macOS (Apple Silicon & Intel)
- **[GeoShield-macOS-Universal.dmg](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-macOS-Universal.dmg)** (~6.7 MB, macOS 12+)
  1. Open the `.dmg` and drag **GeoShield** to **Applications**.
  2. If Gatekeeper blocks an unsigned build, run once:
     ```bash
     xattr -cr /Applications/GeoShield.app
     ```
  3. Launch and click **Run as Admin** for `pf` firewall, timezone, and browser policy controls.

---

<a id="companion"></a>
## Browser Companion

To sync geolocation, timezone, language headers, and WebRTC inside your browser:

1. Open `chrome://extensions` (works on Chrome, Edge, Brave, Vivaldi, Opera).
2. Enable **Developer mode**.
3. Click **Load unpacked** and select `browser-companion/` (or use **Open Extension Folder** in GeoShield Settings).
4. After enabling Shield the first time, restart your browser once (or reload `chrome://policy`).

---

<a id="build"></a>
## Build from Source

Requires **Rust (stable)** and **Node.js 22+**. On Debian/Ubuntu, also install GTK/WebKit headers:

```bash
sudo apt install -y libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev patchelf
```

Then build and test:

```bash
git clone https://github.com/RoseGoli/GeoShield.git
cd GeoShield
npm install
npm run typecheck && npm run build:ui
cd src-tauri && cargo test --lib && cd ..

npm run build         # Windows
npm run build:linux   # Linux (.deb + .AppImage)
npm run build:macos   # macOS Universal (.dmg)
```

---

<a id="privacy"></a>
## Privacy & Diagnostics

- **Local only** — Zero telemetry or analytics. Profiles, snapshots, and logs (capped at 512 KB, auto-pruned after 7 days) stay on your machine.
- **Safe firewall rules** — Never changes Windows global `DefaultOutboundAction` or edits macOS `/etc/pf.conf`.
- **Diagnostics** — Use **Settings → Export Diagnostic Report** to generate a redacted summary of interfaces, VPN detection, and active rules when troubleshooting.

## License

[MIT](LICENSE)
