<a id="top"></a>
<div align="center">
  <img src="../assets/icon.png" alt="لوگوی GeoShield" width="104" height="104" />
  <h1>🛡️ GeoShield</h1>
  <p><strong>سپر حریم خصوصی فوق‌سبک و بومی برای ویندوز، لینوکس و مک: جعل موقعیت جغرافیایی، محافظت کامل در برابر نشت DNS/ECS و WebRTC + کیل‌سوئیچ همگانی VPN</strong></p>

  <!-- Badges -->
  <p>
    <a href="https://github.com/RoseGoli/GeoShield/releases/latest">
      <img src="https://img.shields.io/github/v/release/RoseGoli/GeoShield?style=for-the-badge&color=16a34a&label=Release&cacheSeconds=300" alt="آخرین نسخه" />
    </a>
    <a href="https://github.com/RoseGoli/GeoShield/actions/workflows/build-windows.yml">
      <img src="https://img.shields.io/github/actions/workflow/status/RoseGoli/GeoShield/build-windows.yml?style=for-the-badge&label=Win%20%2B%20Linux%20%2B%20macOS%20CI" alt="وضعیت بیلد ویندوز، لینوکس و مک" />
    </a>
    <img src="https://img.shields.io/badge/Stack-Tauri%20v2%20%2B%20Rust-0f766e?style=for-the-badge" alt="Tauri v2 + Rust" />
    <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20macOS-1f2937?style=for-the-badge" alt="ویندوز، لینوکس و مک" />
    <img src="https://img.shields.io/badge/License-MIT-374151?style=for-the-badge" alt="لایسنس MIT" />
  </p>

  <!-- Language Switcher -->
  <p>
    🌐 <strong>زبان راهنما:</strong>&#x200E;
    &nbsp;&#x200E;<a href="../README.md"><img src="flags/gb.svg" width="18" height="12" alt="EN" />&#x200E; English</a>&#x200E;
    &nbsp;|&nbsp;&#x200E;<a href="README.ru.md"><img src="flags/ru.svg" width="18" height="12" alt="RU" />&#x200E; Русский</a>&#x200E;
    &nbsp;|&nbsp;&#x200E;<strong><img src="flags/ir.svg" width="18" height="12" alt="FA" />&#x200E; فارسی&#x200E;</strong>&#x200E;
    &nbsp;|&nbsp;&#x200E;<a href="README.ar.md"><img src="flags/sa.svg" width="18" height="12" alt="AR" />&#x200E; العربية&#x200E;</a>
  </p>

  <!-- Quick Navigation Menu -->
  <p>
    <a href="#overview">🧭 معرفی</a> •
    <a href="#features">✨ امکانات</a> •
    <a href="#screenshots">📸 تصاویر</a> •
    <a href="#download">⬇️ دانلود و نصب</a> •
    <a href="#companion">🧩 افزونه مرورگر</a> •
    <a href="#diagnostics">🩺 گزارش‌گیری و عیب‌یابی</a> •
    <a href="#architecture">🏗️ ساختار پروژه</a> •
    <a href="#build">🛠️ بیلد از سورس</a> •
    <a href="#security">🔐 امنیت و حریم خصوصی</a>
  </p>
</div>

---

<div dir="rtl">

<a id="overview"></a>
## 🧭 معرفی

**GeoShield** امکانات ضدنشت و حریم خصوصی را از سطح محدود افزونه‌های مرورگر مستقیماً به **سطح سیستم‌عامل ویندوز، لینوکس و مک** می‌آورد. این برنامه به‌صورت کاملاً بومی با **Tauri v2 (Rust + WebView2 / WebKitGTK / WKWebView)** ساخته شده است؛ حجم فایل پرتابل ویندوز فقط حدود **۵.۴ مگابایت**، بسته لینوکس `.deb` حدود **۳ مگابایت** و نسخه Universal مک `.dmg` حدود **۶.۷ مگابایت** است، حدود **۳۳ مگابایت رم** مصرف می‌کند، زیر یک ثانیه اجرا می‌شود و هیچ سربار سنگینی مثل Electron ندارد.

تنها با زدن یک دکمه پاور: GeoShield آی‌پی خروجی VPN شما را تشخیص می‌دهد، منطقه زمانی و کشور/زبان سیستم‌عامل را بین **۶۰۰ منطقه IANA و ۲۴۹ کشور** هماهنگ می‌کند، **DNS رمزنگاری‌شده DoH بدون نشت ECS** را فعال می‌سازد، سنسورهای لوکیشن سخت‌افزاری و نشت WebRTC (حتی IPهای داخلی شبکه LAN) را می‌بندد و یک **VPN Kill Switch همگانی و ایمن برای وای‌فای** را مسلح می‌کند تا به محض قطع شدن VPN هیچ دیتایی نشت نکند — بدون اینکه هیچ‌وقت وای‌فای، DHCP یا اتصال مجدد VPN شما قفل شود.

---

<a id="features"></a>
## ✨ امکانات کلیدی

| بخش | عملکرد GeoShield |
| :--- | :--- |
| ⚡ **بومی و فوق‌سبک (Tauri v2 + Rust)** | فایل پرتابل ویندوز فقط **~۵.۴ مگابایت** (نصب‌کننده **~۴.۰ مگابایت**)، بسته لینوکس `.deb` حدود **~۳.۰ مگابایت**، `.AppImage` همگانی و نسخه Universal مک `.dmg` حدود **~۶.۷ مگابایت**. دسترسی مستقیم به رجیستری ویندوز (`winreg`)، `nftables`/`timedatectl` در لینوکس و `pf`/`systemsetup` در مک با **~۳۳ مگابایت رم** و سازگاری کامل با DPI نمایشگرها. |
| 🌍 **همگام‌سازی جهانی ساعت و موقعیت** | تشخیص IP با ۵ سرویس پشتیبان (`ipwho.is` ← `ip.realix.pro` ← `ipapi.co` ← `ip-api.com` ← `freeipapi.com`). پوشش کامل **۶۰۰ تایم‌زون CLDR + IANA** روی تمام **۱۴۴ تایم‌زون ویندوز** با fallback منطقه‌ای (بدون اشتباه رفتن به قاره دیگر حتی در ویندوزهای دستکاری‌شده)، تنظیم **GeoID و BCP-47 برای ۲۴۹ کشور** و شامل **۵۹ پریست آماده سرورهای VPN**. |
| 🔒 **محافظت Zero-ECS DNS و IPv6** | فعال‌سازی DNS-over-HTTPS بدون ECS (**Cloudflare `1.1.1.1` و `1.0.0.1`**) از طریق پالیسی‌های رسمی مرورگرها (`BuiltInDnsClientEnabled`، `DnsOverHttpsMode = automatic`، حالت `TRR mode 2` فایرفاکس) و `EnableAutoDoh` ویندوز ۱۱؛ بدون اینکه ریزالو عادی دامین‌های سیستم‌عامل (در ویندوز، لینوکس یا مک) قطع شود، و مسدودسازی نشت IPv6 (`2000::/3`) روی VPNهای IPv4. |
| 📡 **قفل WebRTC و سنسورهای لوکیشن** | اعمال پالیسی سیستمی `WebRtcIPHandling` روی **Chrome، Edge، Brave، Vivaldi، Opera و Firefox**، قفل تمام لایه‌های `LocationAndSensors` و دسترسی لوکیشن ویندوز (شامل برنامه‌های Win32 و فایرفاکس)، مسدودسازی STUN در فایروال و کلاینت داخلی **RFC 5389 UDP STUN** با Rust برای تست لحظه‌ای نشت. |
| 🛑 **کیل‌سوئیچ همگانی ایمن برای Wi-Fi** | سازگار با **همه VPNها** (WireGuard، OpenVPN، V2Ray/v2RayTun، Sing-Box، Throne، Clash، Hiddify، Nekoray، Proton، Mullvad، Nord، Windscribe، Tailscale، WARP و IKEv2/PPP/TUN). دارای تأیید دومرحله‌ای قطع اتصال و قوانین هوشمند (**هرگز** `DefaultOutboundAction` سراسری ویندوز را مسدود نمی‌کند)، بنابراین وای‌فای، DHCP، شبکه داخلی و وصل شدن مجدد VPN همیشه سالم می‌مانند. |
| ♻️ **بازگشت تضمینی تنظیمات (خروج / کرش / خاموشی)** | هنگام بستن برنامه، دریافت `SIGTERM`/`SIGINT` یا خاموش/ریستارت کردن ویندوز (`SetConsoleCtrlHandler`) تمام تنظیمات ساعت، کشور، DNS/DoH، مرورگرها و قوانین فایروال `GeoShield_*` / `nftables` بلافاصله به حالت اول برمی‌گردند؛ همچنین اسکریپت `RunOnce` برای مواقع قطعی ناگهانی برق آماده است. |
| 🧩 **افزونه همراه مرورگر (Manifest V3)** | افزونه داخلی (`browser-companion/`) با اجرا در `world: "MAIN"` و `document_start` روی پل محلی (`127.0.0.1:47821`): جعل دقیق `navigator.geolocation` و `permissions.query`، همگام‌سازی کامل `Intl.DateTimeFormat`، `Date.prototype` و `document.lastModified`، تنظیم هدر HTTP `Accept-Language`، حذف IPهای عمومی و داخلی شبکه (`10.x`، `172.16-31.x`، `192.168.x`) از SDP و `getStats()` در WebRTC و پنهان‌سازی اثر تغییر روی `Function.prototype.toString`. |
| 🎛️ **پروفایل‌های سفارشی و کنترل از Tray** | دارای دو پروفایل پیش‌فرض **Max Privacy** (فعال به‌صورت پیش‌فرض) و **Balanced** با امکان ساخت، ویرایش، حذف، تغییر ترتیب و سوییچ سریع از صفحه اصلی یا System Tray. |
| 🔄 **آپدیت خودکار و یکپارچه داخل برنامه** | بررسی مستقیم GitHub Releases داخل اپ، اعتبارسنجی فایل اجرایی (`MZ` / `ELF`)، جایگزینی اتمیک فایل در جا (بدون حذف و نصب مجدد + آپدیت خودکار نسخه در Apps ویندوز) و اجرای مجدد تمیز. |
| 🩺 **لاگر کم‌حجم و خروجی گزارش عیب‌یابی** | چرخش خودکار فایل‌های لاگ (سقف **۵۱۲ کیلوبایت** و پاک‌سازی خودکار لاگ‌های قدیمی‌تر از ۷ روز) + دکمه **Export Diagnostic Report** در تنظیمات برای ساخت گزارش امن و بدون اطلاعات شخصی جهت عیب‌یابی سریع. |

---

<a id="screenshots"></a>
## 📸 تصاویر برنامه

<div align="center">
  <table>
    <tr>
      <td align="center">
        <img src="screenshots/main-protected.png" alt="صفحه اصلی GeoShield" width="240" /><br />
        <sub><strong>🛡️ داشبورد اصلی</strong> — کلید پاور تک‌کلیکی، پرچم کشورها و پروفایل‌های سریع</sub>
      </td>
      <td align="center">
        <img src="screenshots/shield-hover.png" alt="نمایشگر وضعیت سپرها" width="240" /><br />
        <sub><strong>🔍 وضعیت زنده سپرها</strong> — نمایش جزئیات STUN، DoH/ECS، تایم‌زون و Kill Switch با هاور</sub>
      </td>
    </tr>
    <tr>
      <td align="center">
        <img src="screenshots/profiles-manager.png" alt="مدیریت پروفایل‌ها" width="240" /><br />
        <sub><strong>🎛️ مدیریت پروفایل‌ها</strong> — ساخت، ویرایش، مرتب‌سازی و سوییچ سریع</sub>
      </td>
      <td align="center">
        <img src="screenshots/settings.png" alt="بخش تنظیمات" width="240" /><br />
        <sub><strong>⚙️ تنظیمات</strong> — کیل‌سوئیچ، WebRTC سخت‌گیرانه، بلاک IPv6، آپدیت و عیب‌یابی</sub>
      </td>
    </tr>
  </table>
</div>

---

<a id="download"></a>
## ⬇️ دانلود و نصب

وارد صفحه **[آخرین نسخه (v2.9.0)](https://github.com/RoseGoli/GeoShield/releases/latest)** شوید و فایل مخصوص سیستم‌عامل خود را دانلود کنید:

### 🪟 ویندوز ۱۰ / ۱۱ (۶۴ بیتی)
- **[`GeoShield-Portable.exe`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Portable.exe)** — فایل پرتابل تک‌فایل (**~۵.۶ مگابایت**، بدون نیاز به نصب، با آپدیت خودکار درون‌برنامه‌ای)
- **[`GeoShield-Setup-2.9.0.exe`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Setup-2.9.0.exe)** — فایل نصب‌کننده سبک (**~۴.۲ مگابایت**) همراه با شورتکات دسکتاپ و منوی استارت

> 💡 نسخه ویندوز به‌صورت پیش‌فرض با دسترسی `requireAdministrator` تنظیم شده تا هنگام اجرا پنجره UAC باز شود و محافظت کامل تایم‌زون، فایروال و رجیستری فعال گردد.

### 🐧 لینوکس (x86_64)
- **[`GeoShield-Linux-x86_64.AppImage`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Linux-x86_64.AppImage)** — نسخه پرتابل همگانی لینوکس (پشتیبانی از آپدیت درون‌برنامه‌ای، `pkexec`، X11 و Wayland):

</div>

```bash
chmod +x GeoShield-Linux-x86_64.AppImage
./GeoShield-Linux-x86_64.AppImage
```

<div dir="rtl">

- **[`GeoShield-Linux-2.9.0-amd64.deb`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Linux-2.9.0-amd64.deb)** — بسته رسمی Debian / Ubuntu / Mint / Pop!_OS (**~۳.۰ مگابایت**):

</div>

```bash
sudo apt install ./GeoShield-Linux-2.9.0-amd64.deb
```

<div dir="rtl">

> 💡 در لینوکس می‌توانید داخل برنامه روی **Run as Admin** کلیک کنید تا با Polkit (`pkexec`) به‌صورت تمیز با دسترسی روت اجرا شود؛ یا مستقیم با `sudo ./GeoShield-Linux-x86_64.AppImage` اجرا کنید (GeoShield متغیرهای `DISPLAY` و `XAUTHORITY` را خودکار تنظیم می‌کند).

### 🍎 مک (Apple Silicon و Intel — نسخه Universal)
- **[`GeoShield-macOS-Universal.dmg`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-macOS-Universal.dmg)** — ایمیج نصبی بومی macOS 12+ (سازگار با مک‌های M1–M4 و Intel):
  1. فایل `GeoShield-macOS-Universal.dmg` را باز کنید و **GeoShield** را داخل پوشه **Applications** بکشید.
  2. در صورت نمایش هشدار Gatekeeper (به دلیل نداشتن امضای Apple Developer)، یک بار این دستور را در Terminal بزنید:

</div>

```bash
xattr -cr /Applications/GeoShield.app
```

<div dir="rtl">

  3. برنامه را باز کنید و روی **Run as Admin** بزنید تا فایروال بومی `pf`، تنظیم تایم‌زون `systemsetup` و پالیسی مرورگرها فعال شود.

---

<a id="companion"></a>
## 🧩 نصب افزونه همراه مرورگر

برای هماهنگی ۱۰۰٪ در سطح مرورگر (مختصات GPS، تایم‌زون ICU، هدر `Accept-Language` و حذف IPهای محلی WebRTC):

1. آدرس `chrome://extensions` (یا `edge://extensions` / `brave://extensions` / `vivaldi://extensions`) را باز کنید.
2. گزینه **Developer mode** (حالت برنامه‌نویس) را از بالا-راست روشن کنید.
3. روی **Load unpacked** بزنید و پوشه `browser-companion/` را انتخاب کنید (یا در تنظیمات GeoShield روی **Open Extension Folder** کلیک کنید).
4. پس از اولین بار فعال‌سازی Shield، یک بار **مرورگر را ببندید و دوباره باز کنید** (یا در `chrome://policy` روی **Reload policies** بزنید) تا پالیسی `DnsOverHttpsMode = secure` و WebRTC بلافاصله فعال شود.

---

<a id="diagnostics"></a>
## 🩺 گزارش‌گیری و عیب‌یابی

اگر VPN روی سیستم شما شناسایی نشد یا خواستید وضعیت قوانین فایروال را بررسی کنید:
1. به بخش **Settings** ← **Diagnostics & Logs** بروید.
2. روی **Export Diagnostic Report** کلیک کنید تا یک گزارش فشرده و ایمن (بدون اطلاعات شخصی، شامل وضعیت کارت‌های شبکه، پروسه‌های VPN، قوانین فایروال، پروکسی سیستم و آخرین لاگ‌ها) ساخته و در فایل منیجر باز شود.
3. حجم لاگ‌ها محدود به **۵۱۲ کیلوبایت** (۲ فایل ۲۵۶ کیلوبایتی) است و فایل‌های قدیمی‌تر از **۷ روز** خودکار حذف می‌شوند.

---

<a id="architecture"></a>
## 🏗️ ساختار پروژه

</div>

```text
GeoShield/
├── src-tauri/                     # بک‌اند بومی Rust (Tauri v2)
│   ├── src/
│   │   ├── main.rs                # نقطه ورود، مدیریت X11/Wayland/root و سیگنال‌های لینوکس
│   │   ├── lib.rs                 # دستورات Tauri، سیستم تری، DPI و هوک‌های خروج
│   │   ├── coordinator.rs         # مدیریت وضعیت، پایشگر VPN، بررسی نشت و پروفایل‌ها
│   │   ├── protections.rs         # ویندوز: تایم‌زون، لوکیشن، DoH/ECS، WebRTC، IPv6 و کیل‌سوئیچ
│   │   ├── protections_linux.rs   # لینوکس: timedatectl، nftables، پالیسی‌های DoH/WebRTC و کیل‌سوئیچ
│   │   ├── geo_data.rs            # ۶۰۰ منطقه CLDR/IANA، ۱۴۴ تایم‌زون ویندوز و ۲۴۹ کشور ISO
│   │   ├── timezone.rs            # مبدل دقیق تایم‌زون با ایزوله‌سازی منطقه‌ای
│   │   ├── presets.rs             # ۵۹ پریست آماده سرورهای جهانی VPN
│   │   ├── vpn_detector.rs        # تشخیص‌دهنده همگانی VPN برای ویندوز و لینوکس
│   │   ├── geoip.rs               # تشخیص GeoIP چندسرویسه و تست نشت IPv6
│   │   ├── stun.rs                # کلاینت بومی RFC 5389 UDP STUN
│   │   ├── recovery.rs            # بازگشت فوری تنظیمات هنگام خروج و ریکاوری RunOnce
│   │   ├── updater.rs             # بررسی GitHub Releases و جایگزینی اتمیک فایل اجرایی
│   │   ├── logger.rs              # لاگر کم‌حجم (سقف ۵۱۲ کیلوبایت) و اکسپورت گزارش
│   │   ├── bridge.rs              # پل لوکال 127.0.0.1:47821 برای افزونه مرورگر
│   │   ├── win_utils.rs           # ابزارهای رجیستری/UAC ویندوز و pkexec لینوکس
│   │   └── models.rs              # مدل‌های مشترک IPC
│   ├── build.rs                   # مانیفست requireAdministrator و PerMonitorV2 ویندوز
│   └── tauri.conf.json            # تنظیمات پنجره Tauri v2، امنیت CSP و پکیج‌ها
├── src/                           # رابط کاربری WebView (HTML, CSS, TypeScript)
├── browser-companion/             # افزونه Manifest V3 مرورگرها
├── docs/                          # راهنمای چندزبانه (RU/FA/AR) و تصاویر
└── .github/workflows/             # پایپ‌لاین خودکار بیلد ویندوز و لینوکس
```

<div dir="rtl">

---

<a id="build"></a>
## 🛠️ بیلد از سورس

</div>

```bash
git clone https://github.com/RoseGoli/GeoShield.git
cd GeoShield
npm install
npm run typecheck
npm run build:ui
cd src-tauri && cargo test --lib && cargo clippy --all-targets -- -D warnings && cd ..
npm run build
```

<div dir="rtl">

خروجی‌های بیلد در مسیر `src-tauri/target/release/` ساخته می‌شوند و هر تگ `v*` به‌صورت خودکار هر ۴ فایل ویندوز و لینوکس را از طریق [.github/workflows/build-windows.yml](../.github/workflows/build-windows.yml) منتشر می‌کند.

---

<a id="security"></a>
## 🔐 امنیت و حریم خصوصی

- **بدون هیچ‌گونه تله‌متری:** GeoShield هیچ داده‌ای به بیرون ارسال نمی‌کند. تمام پروفایل‌ها، لاگ‌ها و بکاپ تنظیمات سیستم فقط روی دستگاه شما ذخیره می‌شوند (`%APPDATA%\GeoShield\GeoShieldData` در ویندوز و `~/.config/GeoShield` در لینوکس).
- **بازگشت ایمن شبکه در قطعی برق:** GeoShield **هرگز** سیاست سراسری `DefaultOutboundAction` فایروال ویندوز را تغییر نمی‌دهد و در صورت خاموشی ناگهانی نیز اسکریپت `RunOnce` در بوت بعدی همه قوانین را پاک‌سازی می‌کند.
- **نکته درباره تفاوت IP در سایت‌های مختلف:** GeoShield نشت‌های DNS/ECS، WebRTC، IPv6، تایم‌زون و لوکیشن را می‌بندد؛ اما خود IP خروجی و دیتاسنتر/خانگی بودن آن مربوط به سرور و قوانین مسیریابی VPN شماست. برای سرویس‌هایی مثل Claude بهتر است کل ترافیک روی یک سرور تمیز و ثابت هدایت شود.

---

## 📄 لایسنس

منتشر شده تحت لایسنس [MIT License](../LICENSE).

</div>

<div align="center">
  <a href="#top">⬆️ بازگشت به بالا</a>
</div>
