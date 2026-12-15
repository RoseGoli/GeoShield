<a id="top"></a>
<div align="center">
  <img src="../assets/icon.png" alt="GeoShield" width="96" height="96" />
  <h1>GeoShield</h1>
  <p>سپر حریم خصوصی در سطح سیستم‌عامل برای ویندوز، لینوکس و مک — همگام‌سازی تایم‌زون و موقعیت، محافظت در برابر نشت DNS/WebRTC/IPv6 و VPN Kill Switch.</p>

  <p>
    <a href="https://github.com/RoseGoli/GeoShield/releases/latest">
      <img src="https://img.shields.io/github/v/release/RoseGoli/GeoShield?style=for-the-badge&color=16a34a&label=Release&cacheSeconds=300" alt="آخرین نسخه" />
    </a>
    <a href="https://github.com/RoseGoli/GeoShield/actions/workflows/build-windows.yml">
      <img src="https://img.shields.io/github/actions/workflow/status/RoseGoli/GeoShield/build-windows.yml?style=for-the-badge&label=CI" alt="وضعیت بیلد" />
    </a>
    <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20macOS-1f2937?style=for-the-badge" alt="پلتفرم‌ها" />
    <img src="https://img.shields.io/badge/License-MIT-374151?style=for-the-badge" alt="MIT" />
  </p>

  <p>
    &#x200E;<a href="../README.md"><img src="flags/gb.svg" width="18" height="12" alt="EN" />&#x200E; English</a>&#x200E;
    &nbsp;|&nbsp;&#x200E;<a href="README.ru.md"><img src="flags/ru.svg" width="18" height="12" alt="RU" />&#x200E; Русский</a>&#x200E;
    &nbsp;|&nbsp;&#x200E;<strong><img src="flags/ir.svg" width="18" height="12" alt="FA" />&#x200E; فارسی&#x200E;</strong>&#x200E;
    &nbsp;|&nbsp;&#x200E;<a href="README.ar.md"><img src="flags/sa.svg" width="18" height="12" alt="AR" />&#x200E; العربية&#x200E;</a>
  </p>

  <p>
    <a href="#features">امکانات</a> •
    <a href="#screenshots">تصاویر</a> •
    <a href="#download">دانلود</a> •
    <a href="#companion">افزونه مرورگر</a> •
    <a href="#build">بیلد</a> •
    <a href="#privacy">حریم خصوصی</a>
  </p>
</div>

---

<div dir="rtl">

<a id="features"></a>
## چه کاری انجام می‌دهد؟

با روشن کردن یک دکمه، سیستم‌عامل شما را با سرور VPN فعلی همگام می‌کند:

- **همگام‌سازی ساعت و منطقه** — آی‌پی VPN را تشخیص می‌دهد و تایم‌زون و لوکیل سیستم را بین ۶۰۰ منطقه IANA و ۲۴۹ کشور (به‌همراه ۵۹ پریست آماده) تنظیم می‌کند.
- **حفاظت DNS و IPv6** — DNS رمزنگاری‌شده بدون ECS (`1.1.1.1` / `1.0.0.1`) را در Chrome، Edge، Brave، Vivaldi، Opera و Firefox فعال می‌کند بدون اینکه ریزالو عادی سیستم قطع شود، و نشت IPv6 را روی VPNهای IPv4 می‌بندد.
- **قفل WebRTC و لوکیشن** — پالیسی WebRTC مرورگرها را تنظیم می‌کند، STUN را در فایروال (`netsh` / `nftables` / `pf`) می‌بندد، سنسور لوکیشن ویندوز را غیرفعال می‌کند و تست داخلی UDP STUN دارد.
- **VPN Kill Switch همگانی** — با هر VPN کار می‌کند (WireGuard، OpenVPN، V2Ray، Sing-Box، Clash، Hiddify، Nekoray، Proton، Mullvad، Tailscale، WARP و...) بدون اینکه وای‌فای، شبکه داخلی یا اتصال مجدد VPN قفل شود.
- **افزونه مرورگر (MV3)** — افزونه اختیاری محلی (`127.0.0.1:47821`) برای هماهنگ کردن `geolocation`، تایم‌زون `Intl`/`Date`، هدر `Accept-Language` و حذف IPهای محلی در WebRTC.
- **بازگشت خودکار و آپدیت داخلی** — هنگام بستن برنامه، خاموشی سیستم یا کرش همه تنظیمات را به حالت اول برمی‌گرداند و مستقیم از GitHub Releases آپدیت می‌شود.

---

<a id="screenshots"></a>
## تصاویر برنامه

</div>

<div align="center">
  <table>
    <tr>
      <td align="center">
        <img src="screenshots/main-protected.png" alt="داشبورد اصلی" width="240" /><br />
        <sub>داشبورد اصلی</sub>
      </td>
      <td align="center">
        <img src="screenshots/shield-hover.png" alt="وضعیت سپرها" width="240" /><br />
        <sub>وضعیت زنده سپرها</sub>
      </td>
    </tr>
    <tr>
      <td align="center">
        <img src="screenshots/profiles-manager.png" alt="پروفایل‌ها" width="240" /><br />
        <sub>پروفایل‌های سفارشی</sub>
      </td>
      <td align="center">
        <img src="screenshots/settings.png" alt="تنظیمات" width="240" /><br />
        <sub>تنظیمات و گزارش عیب‌یابی</sub>
      </td>
    </tr>
  </table>
</div>

<div dir="rtl">

---

<a id="download"></a>
## دانلود و نصب

از صفحه **[آخرین نسخه (v2.9.2)](https://github.com/RoseGoli/GeoShield/releases/latest)** دریافت کنید:

### ویندوز (x64)
- **[GeoShield-Portable.exe](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Portable.exe)** — فایل پرتابل (~۵.۴ مگابایت)، بدون نیاز به نصب
- **[GeoShield-Setup-2.9.2.exe](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Setup-2.9.2.exe)** — نصب‌کننده (~۴.۰ مگابایت) با شورتکات دسکتاپ و استارت

### لینوکس (x86_64)
- **[GeoShield-Linux-x86_64.AppImage](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Linux-x86_64.AppImage)**

</div>

```bash
chmod +x GeoShield-Linux-x86_64.AppImage
./GeoShield-Linux-x86_64.AppImage
```

<div dir="rtl">

- **[GeoShield-Linux-2.9.2-amd64.deb](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Linux-2.9.2-amd64.deb)** (~۳.۰ مگابایت)

</div>

```bash
sudo apt install ./GeoShield-Linux-2.9.2-amd64.deb
```

<div dir="rtl">

برای دسترسی کامل، داخل برنامه روی **Run as Admin** بزنید (`pkexec`) یا با `sudo` اجرا کنید.

### مک (Apple Silicon و Intel)
- **[GeoShield-macOS-Universal.dmg](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-macOS-Universal.dmg)** (~۶.۷ مگابایت، macOS 12+)
  1. فایل `.dmg` را باز کنید و **GeoShield** را داخل **Applications** بکشید.
  2. اگر Gatekeeper هشدار داد، یک بار در Terminal بزنید:

</div>

```bash
xattr -cr /Applications/GeoShield.app
```

<div dir="rtl">

  3. برنامه را باز کنید و روی **Run as Admin** بزنید تا فایروال `pf`، تایم‌زون و پالیسی مرورگرها فعال شود.

---

<a id="companion"></a>
## افزونه مرورگر

1. وارد `chrome://extensions` شوید (سازگار با Chrome، Edge، Brave، Vivaldi و Opera).
2. گزینه **Developer mode** را روشن کنید.
3. روی **Load unpacked** بزنید و پوشه `browser-companion/` را انتخاب کنید (از بخش تنظیمات برنامه هم قابل باز کردن است).
4. پس از اولین بار فعال کردن Shield، یک بار مرورگر را ببندید و باز کنید.

---

<a id="build"></a>
## بیلد از سورس

نیاز به **Rust (stable)** و **Node.js 22+** دارد. در Debian/Ubuntu این پکیج‌ها را هم نصب کنید:

</div>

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

<div dir="rtl">

---

<a id="privacy"></a>
## حریم خصوصی و عیب‌یابی

- **کاملاً محلی** — هیچ داده یا تله‌متری ارسال نمی‌شود. پروفایل‌ها و لاگ‌ها (حداکثر ۵۱۲ کیلوبایت با پاکسازی خودکار ۷ روزه) فقط روی سیستم شما می‌مانند.
- **قوانین فایروال ایمن** — هرگز `DefaultOutboundAction` سراسری ویندوز یا `/etc/pf.conf` مک را تغییر نمی‌دهد.
- **گزارش عیب‌یابی** — از **Settings ← Export Diagnostic Report** می‌توانید یک گزارش امن (بدون اطلاعات شخصی) برای بررسی مشکل VPN یا فایروال بگیرید.

## لایسنس

[MIT](../LICENSE)

</div>
