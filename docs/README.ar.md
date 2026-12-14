<a id="top"></a>
<div align="center">
  <img src="../assets/icon.png" alt="GeoShield" width="96" height="96" />
  <h1>GeoShield</h1>
  <p>درع خصوصية على مستوى النظام لأنظمة Windows وLinux وmacOS — مزامنة المنطقة الزمنية والموقع، حماية من تسرب DNS/WebRTC/IPv6، ومفتاح قطع VPN شامل.</p>

  <p>
    <a href="https://github.com/RoseGoli/GeoShield/releases/latest">
      <img src="https://img.shields.io/github/v/release/RoseGoli/GeoShield?style=for-the-badge&color=16a34a&label=Release&cacheSeconds=300" alt="أحدث إصدار" />
    </a>
    <a href="https://github.com/RoseGoli/GeoShield/actions/workflows/build-windows.yml">
      <img src="https://img.shields.io/github/actions/workflow/status/RoseGoli/GeoShield/build-windows.yml?style=for-the-badge&label=CI" alt="حالة البناء" />
    </a>
    <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20macOS-1f2937?style=for-the-badge" alt="الأنظمة" />
    <img src="https://img.shields.io/badge/License-MIT-374151?style=for-the-badge" alt="MIT" />
  </p>

  <p>
    &#x200E;<a href="../README.md"><img src="flags/gb.svg" width="18" height="12" alt="EN" />&#x200E; English</a>&#x200E;
    &nbsp;|&nbsp;&#x200E;<a href="README.ru.md"><img src="flags/ru.svg" width="18" height="12" alt="RU" />&#x200E; Русский</a>&#x200E;
    &nbsp;|&nbsp;&#x200E;<a href="README.fa.md"><img src="flags/ir.svg" width="18" height="12" alt="FA" />&#x200E; فارسی&#x200E;</a>&#x200E;
    &nbsp;|&nbsp;&#x200E;<strong><img src="flags/sa.svg" width="18" height="12" alt="AR" />&#x200E; العربية&#x200E;</strong>
  </p>

  <p>
    <a href="#features">المميزات</a> •
    <a href="#screenshots">الصور</a> •
    <a href="#download">التحميل</a> •
    <a href="#companion">إضافة المتصفح</a> •
    <a href="#build">البناء</a> •
    <a href="#privacy">الخصوصية</a>
  </p>
</div>

---

<div dir="rtl">

<a id="features"></a>
## ماذا يفعل GeoShield؟

بزر واحد يطابق نظامك مع خادم VPN النشط:

- **مزامنة الوقت والمنطقة** — يكتشف IP الـ VPN ويضبط المنطقة الزمنية واللغة عبر 600 منطقة IANA و249 دولة (مع 59 موقعاً جاهزاً).
- **حماية DNS وIPv6** — يفعّل DNS-over-HTTPS مشفّر بدون ECS (`1.1.1.1` / `1.0.0.1`) في Chrome وEdge وBrave وVivaldi وOpera وFirefox دون تعطيل DNS النظام العادي، ويمنع تسرب IPv6 على شبكات VPN التي تستخدم IPv4 فقط.
- **قفل WebRTC والموقع** — يطبّق سياسات WebRTC للمتصفحات، يحظر تسرب STUN عبر الجدار الناري (`netsh` / `nftables` / `pf`)، يعطّل حساسات الموقع في Windows، ويوفر فحص UDP STUN مدمج.
- **VPN Kill Switch شامل** — يعمل مع أي عميل VPN (WireGuard، OpenVPN، V2Ray، Sing-Box، Clash، Hiddify، Nekoray، Proton، Mullvad، Tailscale، WARP وغيرها) دون قطع Wi-Fi أو الشبكة المحلية أو إعادة الاتصال.
- **إضافة المتصفح (MV3)** — إضافة محلية اختيارية (`127.0.0.1:47821`) لمزامنة `geolocation` و`Intl`/`Date` و`Accept-Language` وإزالة عناوين LAN المحلية من WebRTC.
- **استعادة تلقائية وتحديث مدمج** — يعيد جميع الإعدادات الأصلية تلقائياً عند الإغلاق أو انقطاع الطاقة، ويتحدث مباشرة من GitHub Releases.

---

<a id="screenshots"></a>
## صور التطبيق

</div>

<div align="center">
  <table>
    <tr>
      <td align="center">
        <img src="screenshots/main-protected.png" alt="الشاشة الرئيسية" width="240" /><br />
        <sub>الشاشة الرئيسية</sub>
      </td>
      <td align="center">
        <img src="screenshots/shield-hover.png" alt="حالة الدروع" width="240" /><br />
        <sub>حالة الحماية المباشرة</sub>
      </td>
    </tr>
    <tr>
      <td align="center">
        <img src="screenshots/profiles-manager.png" alt="الملفات الشخصية" width="240" /><br />
        <sub>الملفات المخصصة</sub>
      </td>
      <td align="center">
        <img src="screenshots/settings.png" alt="الإعدادات" width="240" /><br />
        <sub>الإعدادات والتشخيص</sub>
      </td>
    </tr>
  </table>
</div>

<div dir="rtl">

---

<a id="download"></a>
## التحميل والتثبيت

حمّل **[أحدث إصدار (v2.9.0)](https://github.com/RoseGoli/GeoShield/releases/latest)**:

### Windows (x64)
- **[GeoShield-Portable.exe](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Portable.exe)** — ملف محمول (~5.4 ميجابايت)، بدون تثبيت
- **[GeoShield-Setup-2.9.0.exe](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Setup-2.9.0.exe)** — مثبّت (~4.0 ميجابايت) مع اختصارات

### Linux (x86_64)
- **[GeoShield-Linux-x86_64.AppImage](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Linux-x86_64.AppImage)**

</div>

```bash
chmod +x GeoShield-Linux-x86_64.AppImage
./GeoShield-Linux-x86_64.AppImage
```

<div dir="rtl">

- **[GeoShield-Linux-2.9.0-amd64.deb](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Linux-2.9.0-amd64.deb)** (~3.0 ميجابايت)

</div>

```bash
sudo apt install ./GeoShield-Linux-2.9.0-amd64.deb
```

<div dir="rtl">

اضغط **Run as Admin** داخل التطبيق لرفع الصلاحيات عبر Polkit (`pkexec`) أو شغّله بـ `sudo`.

### macOS (Apple Silicon و Intel)
- **[GeoShield-macOS-Universal.dmg](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-macOS-Universal.dmg)** (~6.7 ميجابايت، macOS 12+)
  1. افتح `.dmg` واسحب **GeoShield** إلى مجلد **Applications**.
  2. إذا ظهر تنبيه Gatekeeper، نفّذ مرة واحدة في Terminal:

</div>

```bash
xattr -cr /Applications/GeoShield.app
```

<div dir="rtl">

  3. شغّل التطبيق واضغط **Run as Admin** لتفعيل جدار الحماية `pf` والمنطقة الزمنية وسياسات المتصفح.

---

<a id="companion"></a>
## إضافة المتصفح

1. افتح `chrome://extensions` (يدعم Chrome وEdge وBrave وVivaldi وOpera).
2. فعّل **Developer mode**.
3. اضغط **Load unpacked** واختر مجلد `browser-companion/` (يمكن فتحه مباشرة من إعدادات التطبيق).
4. بعد تفعيل Shield لأول مرة، أعد تشغيل المتصفح مرة واحدة.

---

<a id="build"></a>
## البناء من المصدر

يتطلب **Rust (stable)** و**Node.js 22+**. على Debian/Ubuntu ثبّت حزم GTK/WebKit أيضاً:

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
## الخصوصية والتشخيص

- **محلي بالكامل** — بدون أي تتبع أو تحليلات. تبقى الملفات والسجلات (بحد أقصى 512 كيلوبايت مع حذف تلقائي بعد 7 أيام) على جهازك فقط.
- **قواعد جدار ناري آمنة** — لا يغيّر `DefaultOutboundAction` العام في Windows ولا يعدّل `/etc/pf.conf` في macOS.
- **التشخيص** — من **Settings ← Export Diagnostic Report** يمكنك تصدير تقرير آمن (خالٍ من البيانات الشخصية) لفحص حالة VPN والجدار الناري.

## الرخصة

[MIT](../LICENSE)

</div>
