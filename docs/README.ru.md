<a id="top"></a>
<div align="center">
  <img src="../assets/icon.png" alt="GeoShield" width="96" height="96" />
  <h1>GeoShield</h1>
  <p>Системная защита приватности для Windows, Linux и macOS — синхронизация часового пояса и региона, защита от утечек DNS/WebRTC/IPv6 и универсальный VPN Kill Switch.</p>

  <p>
    <a href="https://github.com/RoseGoli/GeoShield/releases/latest">
      <img src="https://img.shields.io/github/v/release/RoseGoli/GeoShield?style=for-the-badge&color=16a34a&label=Release&cacheSeconds=300" alt="Последний релиз" />
    </a>
    <a href="https://github.com/RoseGoli/GeoShield/actions/workflows/build-windows.yml">
      <img src="https://img.shields.io/github/actions/workflow/status/RoseGoli/GeoShield/build-windows.yml?style=for-the-badge&label=CI" alt="Статус сборки" />
    </a>
    <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20macOS-1f2937?style=for-the-badge" alt="Платформы" />
    <img src="https://img.shields.io/badge/License-MIT-374151?style=for-the-badge" alt="MIT" />
  </p>

  <p>
    &#x200E;<a href="../README.md"><img src="flags/gb.svg" width="18" height="12" alt="EN" />&#x200E; English</a>&#x200E;
    &nbsp;|&nbsp;&#x200E;<strong><img src="flags/ru.svg" width="18" height="12" alt="RU" />&#x200E; Русский</strong>&#x200E;
    &nbsp;|&nbsp;&#x200E;<a href="README.fa.md"><img src="flags/ir.svg" width="18" height="12" alt="FA" />&#x200E; فارسی&#x200E;</a>&#x200E;
    &nbsp;|&nbsp;&#x200E;<a href="README.ar.md"><img src="flags/sa.svg" width="18" height="12" alt="AR" />&#x200E; العربية&#x200E;</a>
  </p>

  <p>
    <a href="#features">Возможности</a> •
    <a href="#screenshots">Скриншоты</a> •
    <a href="#download">Скачать</a> •
    <a href="#companion">Расширение</a> •
    <a href="#build">Сборка</a> •
    <a href="#privacy">Приватность</a>
  </p>
</div>

---

<a id="features"></a>
## Что умеет GeoShield

Один переключатель синхронизирует систему с вашим активным VPN-подключением:

- **Часовой пояс и регион** — Определяет выходной IP VPN и подстраивает часовой пояс и локаль ОС среди 600 зон IANA и 249 стран (плюс 59 готовых пресетов).
- **Защита DNS и IPv6** — Включает шифрованный Zero-ECS DNS-over-HTTPS (`1.1.1.1` / `1.0.0.1`) в Chrome, Edge, Brave, Vivaldi, Opera и Firefox без нарушения обычного DNS системы, а также блокирует утечки IPv6 на IPv4-VPN.
- **Блокировка WebRTC и геолокации** — Применяет политики WebRTC для браузеров, блокирует STUN на уровне файрвола (`netsh` / `nftables` / `pf`), отключает датчики геолокации Windows и включает встроенный тест утечки UDP STUN.
- **Универсальный VPN Kill Switch** — Работает с любым VPN-клиентом (WireGuard, OpenVPN, V2Ray, Sing-Box, Clash, Hiddify, Nekoray, Proton, Mullvad, Tailscale, WARP и др.), не ломая Wi-Fi, DHCP, локальную сеть и переподключение VPN.
- **Расширение для браузера (MV3)** — Локальное расширение (`127.0.0.1:47821`) для синхронизации `navigator.geolocation`, `Intl`/`Date`, заголовка `Accept-Language` и очистки локальных LAN IP в WebRTC.
- **Автовосстановление и обновления** — Автоматически возвращает исходные настройки системы при выходе, выключении ПК или сбое и обновляется напрямую из GitHub Releases.

---

<a id="screenshots"></a>
## Скриншоты

<div align="center">
  <table>
    <tr>
      <td align="center">
        <img src="screenshots/main-protected.png" alt="Главный экран" width="240" /><br />
        <sub>Главный экран</sub>
      </td>
      <td align="center">
        <img src="screenshots/shield-hover.png" alt="Статус щитов" width="240" /><br />
        <sub>Состояние защиты</sub>
      </td>
    </tr>
    <tr>
      <td align="center">
        <img src="screenshots/profiles-manager.png" alt="Профили" width="240" /><br />
        <sub>Пользовательские профили</sub>
      </td>
      <td align="center">
        <img src="screenshots/settings.png" alt="Настройки" width="240" /><br />
        <sub>Настройки и диагностика</sub>
      </td>
    </tr>
  </table>
</div>

---

<a id="download"></a>
## Скачать и установить

Скачайте **[последний релиз (v2.9.1)](https://github.com/RoseGoli/GeoShield/releases/latest)**:

### Windows (x64)
- **[GeoShield-Portable.exe](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Portable.exe)** — Портативный файл (~5.4 МБ), без установки
- **[GeoShield-Setup-2.9.1.exe](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Setup-2.9.1.exe)** — Установщик (~4.0 МБ) с ярлыками

### Linux (x86_64)
- **[GeoShield-Linux-x86_64.AppImage](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Linux-x86_64.AppImage)**
  ```bash
  chmod +x GeoShield-Linux-x86_64.AppImage
  ./GeoShield-Linux-x86_64.AppImage
  ```
- **[GeoShield-Linux-2.9.1-amd64.deb](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Linux-2.9.1-amd64.deb)** (~3.0 МБ)
  ```bash
  sudo apt install ./GeoShield-Linux-2.9.1-amd64.deb
  ```
Нажмите **Run as Admin** внутри приложения для повышения прав через Polkit (`pkexec`) или запустите через `sudo`.

### macOS (Apple Silicon и Intel)
- **[GeoShield-macOS-Universal.dmg](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-macOS-Universal.dmg)** (~6.7 МБ, macOS 12+)
  1. Откройте `.dmg` и перетащите **GeoShield** в **Applications**.
  2. Если Gatekeeper блокирует неподписанную сборку, выполните один раз:
     ```bash
     xattr -cr /Applications/GeoShield.app
     ```
  3. Запустите приложение и нажмите **Run as Admin** для управления `pf`, часовым поясом и политиками браузеров.

---

<a id="companion"></a>
## Расширение для браузера

1. Откройте `chrome://extensions` (Chrome, Edge, Brave, Vivaldi, Opera).
2. Включите **Режим разработчика**.
3. Нажмите **Загрузить распакованное расширение** и выберите папку `browser-companion/` (её можно открыть прямо из настроек GeoShield).
4. После первого включения Shield один раз перезапустите браузер.

---

<a id="build"></a>
## Сборка из исходников

Требуются **Rust (stable)** и **Node.js 22+**. В Debian/Ubuntu также установите GTK/WebKit-заголовки:

```bash
sudo apt install -y libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev patchelf
```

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
## Приватность и диагностика

- **Только локально** — Никакой телеметрии и аналитики. Профили, снимки и логи (до 512 КБ, автоочистка через 7 дней) хранятся только на вашем устройстве.
- **Безопасный файрвол** — Не меняет глобальный `DefaultOutboundAction` в Windows и не редактирует `/etc/pf.conf` в macOS.
- **Диагностика** — В разделе **Settings → Export Diagnostic Report** можно выгрузить очищенный от личных данных отчёт для отладки VPN и файрвола.

## Лицензия

[MIT](../LICENSE)
