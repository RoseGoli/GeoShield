<a id="top"></a>
<div align="center">
  <img src="../assets/icon.png" alt="Логотип GeoShield" width="104" height="104" />
  <h1>🛡️ GeoShield</h1>
  <p><strong>Сверхлёгкая нативная защита приватности для Windows и Linux: геоспуфинг, Zero-ECS DNS/WebRTC-щит и универсальный VPN Kill Switch</strong></p>

  <!-- Badges -->
  <p>
    <a href="https://github.com/RoseGoli/GeoShield/releases/latest">
      <img src="https://img.shields.io/github/v/release/RoseGoli/GeoShield?style=for-the-badge&color=16a34a&label=Release&cacheSeconds=300" alt="Последний релиз" />
    </a>
    <a href="https://github.com/RoseGoli/GeoShield/actions/workflows/build-windows.yml">
      <img src="https://img.shields.io/github/actions/workflow/status/RoseGoli/GeoShield/build-windows.yml?style=for-the-badge&label=Windows%20%2B%20Linux%20CI" alt="Сборка Windows и Linux" />
    </a>
    <img src="https://img.shields.io/badge/Stack-Tauri%20v2%20%2B%20Rust-0f766e?style=for-the-badge" alt="Tauri v2 + Rust" />
    <img src="https://img.shields.io/badge/Platform-Windows%2010%2F11%20%7C%20Linux-1f2937?style=for-the-badge" alt="Windows 10/11 и Linux" />
    <img src="https://img.shields.io/badge/License-MIT-374151?style=for-the-badge" alt="Лицензия MIT" />
  </p>

  <!-- Language Switcher -->
  <p>
    🌐 <strong>Язык:</strong>
    &nbsp;&#x200E;<a href="../README.md"><img src="flags/gb.svg" width="18" height="12" alt="EN" />&#x200E; English</a>&#x200E;
    &nbsp;|&nbsp;&#x200E;<strong><img src="flags/ru.svg" width="18" height="12" alt="RU" />&#x200E; Русский</strong>&#x200E;
    &nbsp;|&nbsp;&#x200E;<a href="README.fa.md"><img src="flags/ir.svg" width="18" height="12" alt="FA" />&#x200E; فارسی&#x200E;</a>&#x200E;
    &nbsp;|&nbsp;&#x200E;<a href="README.ar.md"><img src="flags/sa.svg" width="18" height="12" alt="AR" />&#x200E; العربية&#x200E;</a>
  </p>

  <!-- Quick Navigation Menu -->
  <p>
    <a href="#overview">🧭 Обзор</a> •
    <a href="#features">✨ Возможности</a> •
    <a href="#screenshots">📸 Скриншоты</a> •
    <a href="#download">⬇️ Скачать</a> •
    <a href="#companion">🧩 Расширение</a> •
    <a href="#diagnostics">🩺 Диагностика</a> •
    <a href="#architecture">🏗️ Архитектура</a> •
    <a href="#build">🛠️ Сборка</a> •
    <a href="#security">🔐 Безопасность</a>
  </p>
</div>

---

<a id="overview"></a>
## 🧭 Обзор

**GeoShield** переносит защиту приватности и предотвращение утечек с уровня браузерных расширений прямо на **уровень операционной системы Windows и Linux**. Написанный на **Tauri v2 (Rust + WebView2 / WebKitGTK)**, GeoShield весит всего **~5.5 МБ** (потребляет **~33 МБ ОЗУ**), запускается меньше чем за секунду и не содержит тяжёлого Electron.

Один клик по главному переключателю — и GeoShield определяет ваш публичный IP VPN, синхронизирует часовой пояс, страну и локаль среди **600 зон IANA и 249 стран**, включает **шифрованный DoH без утечек ECS**, блокирует аппаратные датчики геолокации и утечки WebRTC (включая локальные LAN IP) и активирует **безопасный для Wi-Fi универсальный VPN Kill Switch**, который мгновенно остановит утечки при обрыве VPN, не ломая Wi-Fi, DHCP или переподключение самого VPN.

---

<a id="features"></a>
## ✨ Ключевые возможности

| Модуль | Что делает GeoShield |
| :--- | :--- |
| ⚡ **Нативный Tauri v2 + Rust** | Портативный `.exe` для Windows **~5.6 МБ** (установщик **~4.2 МБ**), `.deb` для Linux **~3 МБ** и универсальный `.AppImage`. Прямые вызовы Win32 Registry (`winreg`) и Linux `nftables`/`timedatectl`, **~33 МБ ОЗУ** и корректное масштабирование DPI. |
| 🌍 **Глобальная синхронизация времени и региона** | Резервирование GeoIP (`ipwho.is` → `ip.realix.pro` → `ipapi.co` → `ip-api.com` → `freeipapi.com`). Сопоставляет все **600 часовых поясов CLDR + IANA** со всеми **144 поясами Windows** с изоляцией по регионам (без смещения на другой континент даже на урезанных сборках Windows), обновляет **GeoID и BCP-47 для 249 стран** и включает **59 пресетов VPN-локаций**. |
| 🔒 **Zero-ECS DNS и защита IPv6** | Принудительно включает шифрованный DNS-over-HTTPS без ECS (**Cloudflare `1.1.1.1` + Quad9 `9.9.9.9`**) через групповые политики браузеров (`BuiltInDnsClientEnabled`, `DnsOverHttpsMode = secure`, Firefox строгий TRR) и `EnableAutoDoh` в Windows 11 — провайдеры и Google DNS больше не могут раскрыть вашу реальную подсеть через **EDNS Client Subnet (ECS)**. Блокировка порта `53` на физических адаптерах применяется точечно для браузеров (не ломая TUN VPN и Telegram), а также блокируется IPv6 (`2000::/3`) при IPv4-VPN. |
| 📡 **Блокировка WebRTC и датчиков геолокации** | Прописывает системные политики `WebRtcIPHandling` для **Chrome, Edge, Brave, Vivaldi, Opera и Firefox**, отключает все слои Windows Location Consent и `LocationAndSensors` (включая Win32-приложения `NonPackaged` и провайдер локации Firefox), блокирует STUN по файрволу и содержит встроенный **RFC 5389 UDP STUN-клиент на Rust**. |
| 🛑 **Универсальный VPN Kill Switch (безопасный для Wi-Fi)** | Поддерживает **любые VPN-клиенты** (WireGuard, OpenVPN, V2Ray/v2RayTun, Sing-Box, Throne, Clash, Hiddify, Nekoray, Proton, Mullvad, Nord, Windscribe, Tailscale, WARP, IKEv2/PPP/TUN). Использует двухэтапное подтверждение обрыва и атомарные правила (**никогда** не меняет глобальный `DefaultOutboundAction` Windows), поэтому Wi-Fi, DHCP, LAN и переподключение VPN всегда работают. |
| ♻️ **Гарантированный откат (выход / сбой / выключение ПК)** | Синхронно восстанавливает исходный часовой пояс, GeoID, локаль, политики DNS/DoH/WebRTC и удаляет все правила `GeoShield_*` / таблицы `nftables` при выходе, сигналах `SIGTERM`/`SIGINT` или выключении Windows (`SetConsoleCtrlHandler`), а также страхуется скриптом `RunOnce` на случай внезапного отключения питания. |
| 🧩 **Расширение-компаньон для браузера (MV3)** | Встроенное Manifest V3 расширение (`browser-companion/`) в `world: "MAIN"` на этапе `document_start` через локальный мост (`127.0.0.1:47821`): подмена `navigator.geolocation` и `permissions.query`, согласованные `Intl.DateTimeFormat`, `Date.prototype` и `document.lastModified`, заголовок `Accept-Language`, очистка публичных и локальных LAN IP (`10.x`, `172.16-31.x`, `192.168.x`) из SDP и `getStats()` WebRTC, маскировка `Function.prototype.toString`. |
| 🎛️ **Профили и управление из трея** | Встроенные профили **Max Privacy** (по умолчанию) и **Balanced**, создание, редактирование, сортировка и мгновенное переключение из главного окна или системного трея. |
| 🔄 **Мгновенные атомарные автообновления** | Проверка GitHub Releases внутри приложения, проверка заголовков бинарника (`MZ` / `ELF`), атомарная замена файла на месте (без переустановки и с обновлением версии в Windows `DisplayVersion`) и чистый перезапуск. |
| 🩺 **Компактные логи и экспорт диагностики** | Ротация логов (максимум **512 КБ**, автоочистка старше 7 дней) и кнопка **Export Diagnostic Report** в настройках для быстрой отправки безопасного отчёта без личных данных. |

---

<a id="screenshots"></a>
## 📸 Скриншоты

<div align="center">
  <table>
    <tr>
      <td align="center">
        <img src="screenshots/main-protected.png" alt="Главный экран GeoShield" width="240" /><br />
        <sub><strong>🛡️ Главная панель</strong> — Включение в один клик, флаги стран и быстрые профили</sub>
      </td>
      <td align="center">
        <img src="screenshots/shield-hover.png" alt="Инспектор активных щитов" width="240" /><br />
        <sub><strong>🔍 Инспектор щитов</strong> — Статус STUN, DoH/ECS, часового пояса и Kill Switch при наведении</sub>
      </td>
    </tr>
    <tr>
      <td align="center">
        <img src="screenshots/profiles-manager.png" alt="Менеджер профилей" width="240" /><br />
        <sub><strong>🎛️ Профили</strong> — Создание, редактирование, сортировка и переключение пресетов</sub>
      </td>
      <td align="center">
        <img src="screenshots/settings.png" alt="Настройки" width="240" /><br />
        <sub><strong>⚙️ Настройки</strong> — Kill Switch, строгий WebRTC, блок IPv6, обновления и диагностика</sub>
      </td>
    </tr>
  </table>
</div>

---

<a id="download"></a>
## ⬇️ Скачать и установить

Откройте **[последний релиз (v2.9.0)](https://github.com/RoseGoli/GeoShield/releases/latest)** и выберите вашу платформу:

### 🪟 Windows 10 / 11 (x64)
- **[`GeoShield-Portable.exe`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Portable.exe)** — Портативный исполняемый файл (**~5.6 МБ**, без установки, мгновенные автообновления)
- **[`GeoShield-Setup-2.9.0.exe`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Setup-2.9.0.exe)** — Лёгкий установщик NSIS (**~4.2 МБ**) с ярлыками в «Пуск» и на Рабочий стол

> 💡 В манифест Windows вшит `requireAdministrator`, поэтому при запуске автоматически запрашиваются права администратора (UAC) для полной защиты часового пояса, файрвола и реестра.

### 🐧 Linux (x86_64)
- **[`GeoShield-Linux-x86_64.AppImage`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Linux-x86_64.AppImage)** — Универсальный портативный AppImage (автообновления, `pkexec`, X11 и Wayland):
  ```bash
  chmod +x GeoShield-Linux-x86_64.AppImage
  ./GeoShield-Linux-x86_64.AppImage
  ```
- **[`GeoShield-Linux-2.9.0-amd64.deb`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Linux-2.9.0-amd64.deb)** — Нативный пакет для Debian / Ubuntu / Mint / Pop!_OS (**~3.0 МБ**):
  ```bash
  sudo apt install ./GeoShield-Linux-2.9.0-amd64.deb
  ```

> 💡 В Linux нажмите **Run as Admin** внутри приложения для безопасного повышения прав через Polkit (`pkexec`) — либо запускайте напрямую через `sudo ./GeoShield-Linux-x86_64.AppImage` (GeoShield сам пробрасывает `DISPLAY` и `XAUTHORITY`).

### 🍎 macOS (Apple Silicon и Intel — Universal)
- **[`GeoShield-macOS-Universal.dmg`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-macOS-Universal.dmg)** — Универсальный образ для macOS 12+ (Apple Silicon M1–M4 и Intel):
  1. Откройте `GeoShield-macOS-Universal.dmg` и перетащите **GeoShield** в **Applications**.
  2. Если Gatekeeper покажет предупреждение для неподписанной сборки, выполните один раз:
     ```bash
     xattr -cr /Applications/GeoShield.app
     ```
  3. Запустите приложение и нажмите **Run as Admin** для активации файрвола `pf`, часового пояса `systemsetup` и политик браузера.

---

<a id="companion"></a>
## 🧩 Расширение-компаньон для браузера

Для максимальной защиты на уровне браузера (GPS-координаты, ICU-часовой пояс, HTTP-заголовок `Accept-Language` и очистка локальных LAN IP в WebRTC):

1. Откройте `chrome://extensions` (или `edge://extensions` / `brave://extensions` / `vivaldi://extensions`).
2. Включите **Режим разработчика** (справа вверху).
3. Нажмите **Загрузить распакованное расширение** и выберите папку `browser-companion/` (или нажмите **Open Extension Folder** в GeoShield → **Настройки**).
4. После первого включения защиты **перезапустите браузер один раз** (или откройте `chrome://policy` → **Перезагрузить правила**), чтобы политики `DnsOverHttpsMode = secure` и WebRTC применились мгновенно.

---

<a id="diagnostics"></a>
## 🩺 Диагностика и логи

Если ваш VPN-туннель не определился или нужно проверить правила файрвола:
1. Откройте **Настройки** → **Diagnostics & Logs**.
2. Нажмите **Export Diagnostic Report** — GeoShield создаст компактный отчёт без личных данных (сетевые интерфейсы, процессы VPN, правила файрвола, прокси и свежие логи) и сразу откроет папку с файлом.
3. Размер логов строго ограничен (**256 КБ × 2 файла = максимум 512 КБ**), старые файлы удаляются автоматически через **7 дней**.

---

<a id="architecture"></a>
## 🏗️ Структура проекта

```text
GeoShield/
├── src-tauri/                     # Нативный Rust-бэкенд (Tauri v2)
│   ├── src/
│   │   ├── main.rs                # Точка входа, X11/Wayland/root и обработка сигналов Linux
│   │   ├── lib.rs                 # Команды Tauri, системный трей, DPI и хуки завершения
│   │   ├── coordinator.rs         # Асинхронное состояние, мониторинг VPN, аудит и профили
│   │   ├── protections.rs         # Windows: часовой пояс, геолокация, DoH/ECS, WebRTC, IPv6, Kill Switch
│   │   ├── protections_linux.rs   # Linux: timedatectl, nftables, политики DoH/WebRTC и Kill Switch
│   │   ├── geo_data.rs            # 600 зон CLDR/IANA, 144 пояса Windows и 249 стран ISO
│   │   ├── timezone.rs            # Резолвер часовых поясов с изоляцией регионов
│   │   ├── presets.rs             # 59 глобальных пресетов VPN-локаций
│   │   ├── vpn_detector.rs        # Универсальный детектор VPN для Windows и Linux
│   │   ├── geoip.rs               # Мультипровайдерный GeoIP и проверка утечек IPv6
│   │   ├── stun.rs                # Встроенный RFC 5389 UDP STUN-клиент
│   │   ├── recovery.rs            # Синхронный откат при выходе и RunOnce-восстановление
│   │   ├── updater.rs             # Проверка GitHub Releases и атомарная замена бинарника
│   │   ├── logger.rs              # Компактный ротируемый логгер (512 КБ) и экспорт диагностики
│   │   ├── bridge.rs              # Локальный мост 127.0.0.1:47821 для расширения
│   │   ├── win_utils.rs           # Win32 Registry/UAC/Mutex и повышение прав pkexec в Linux
│   │   └── models.rs              # Общие IPC-модели данных
│   ├── build.rs                   # Встраивание манифеста requireAdministrator + PerMonitorV2
│   └── tauri.conf.json            # Конфигурация окна Tauri v2, CSP и бандлов
├── src/                           # Интерфейс WebView (HTML, CSS, TypeScript)
├── browser-companion/             # Расширение Manifest V3 (Chrome/Edge/Brave/Vivaldi/Opera)
├── docs/                          # Документация на RU/FA/AR и скриншоты
└── .github/workflows/             # Автоматический CI/CD для Windows x64 и Linux x86_64
```

---

<a id="build"></a>
## 🛠️ Сборка из исходников

```bash
git clone https://github.com/RoseGoli/GeoShield.git
cd GeoShield
npm install
npm run typecheck
npm run build:ui
cd src-tauri && cargo test --lib && cargo clippy --all-targets -- -D warnings && cd ..
npm run build
```

Готовые сборки появятся в `src-tauri/target/release/`. Каждый пуш тега `v*` автоматически собирает и публикует все 4 пакета для Windows и Linux через [.github/workflows/build-windows.yml](../.github/workflows/build-windows.yml).

---

<a id="security"></a>
## 🔐 Безопасность и приватность

- **Ноль телеметрии:** GeoShield не отправляет аналитику и не собирает личные данные. Все настройки, логи и резервные снимки системы хранятся исключительно локально (`%APPDATA%\GeoShield\GeoShieldData` в Windows, `~/.config/GeoShield` в Linux).
- **Безопасное восстановление сети:** GeoShield **никогда** не меняет глобальную политику `DefaultOutboundAction` брандмауэра Windows. Даже после резкого отключения электричества скрипт `RunOnce` очистит все правила `GeoShield_*` и вернёт настройки при следующей загрузке.
- **Почему разные сайты могут видеть разные IP:** GeoShield закрывает утечки DNS/ECS, WebRTC, IPv6, часового пояса и геолокации, а сам выходной IP и его тип (Datacenter/Residential) зависят от вашего VPN-сервера и правил маршрутизации.

---

## 📄 Лицензия

Распространяется под лицензией [MIT License](../LICENSE).

<div align="center">
  <a href="#top">⬆️ Наверх</a>
</div>
