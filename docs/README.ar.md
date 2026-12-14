<a id="top"></a>
<div align="center">
  <img src="../assets/icon.png" alt="شعار GeoShield" width="104" height="104" />
  <h1>🛡️ GeoShield</h1>
  <p><strong>درع خصوصية أصلي فائق الخفة لنظامي Windows وLinux: محاكاة الموقع الجغرافي، حماية DNS/ECS وWebRTC بدون تسريب + مفتاح قطع اتصال شامل للـ VPN</strong></p>

  <!-- Badges -->
  <p>
    <a href="https://github.com/RoseGoli/GeoShield/releases/latest">
      <img src="https://img.shields.io/github/v/release/RoseGoli/GeoShield?style=for-the-badge&color=16a34a&label=Release&cacheSeconds=300" alt="أحدث إصدار" />
    </a>
    <a href="https://github.com/RoseGoli/GeoShield/actions/workflows/build-windows.yml">
      <img src="https://img.shields.io/github/actions/workflow/status/RoseGoli/GeoShield/build-windows.yml?style=for-the-badge&label=Windows%20%2B%20Linux%20CI" alt="حالة البناء لـ Windows وLinux" />
    </a>
    <img src="https://img.shields.io/badge/Stack-Tauri%20v2%20%2B%20Rust-0f766e?style=for-the-badge" alt="Tauri v2 + Rust" />
    <img src="https://img.shields.io/badge/Platform-Windows%2010%2F11%20%7C%20Linux-1f2937?style=for-the-badge" alt="Windows وLinux" />
    <img src="https://img.shields.io/badge/License-MIT-374151?style=for-the-badge" alt="رخصة MIT" />
  </p>

  <!-- Language Switcher -->
  <p>
    🌐 <strong>اللغة:</strong>&#x200E;
    &nbsp;&#x200E;<a href="../README.md"><img src="flags/gb.svg" width="18" height="12" alt="EN" />&#x200E; English</a>&#x200E;
    &nbsp;|&nbsp;&#x200E;<a href="README.ru.md"><img src="flags/ru.svg" width="18" height="12" alt="RU" />&#x200E; Русский</a>&#x200E;
    &nbsp;|&nbsp;&#x200E;<a href="README.fa.md"><img src="flags/ir.svg" width="18" height="12" alt="FA" />&#x200E; فارسی&#x200E;</a>&#x200E;
    &nbsp;|&nbsp;&#x200E;<strong><img src="flags/sa.svg" width="18" height="12" alt="AR" />&#x200E; العربية&#x200E;</strong>
  </p>

  <!-- Quick Navigation Menu -->
  <p>
    <a href="#overview">🧭 نظرة عامة</a> •
    <a href="#features">✨ المميزات</a> •
    <a href="#screenshots">📸 لقطات الشاشة</a> •
    <a href="#download">⬇️ التحميل والتثبيت</a> •
    <a href="#companion">🧩 إضافة المتصفح</a> •
    <a href="#diagnostics">🩺 التشخيص والسجلات</a> •
    <a href="#architecture">🏗️ بنية المشروع</a> •
    <a href="#build">🛠️ البناء من المصدر</a> •
    <a href="#security">🔐 الأمان والخصوصية</a>
  </p>
</div>

---

<div dir="rtl">

<a id="overview"></a>
## 🧭 نظرة عامة

ينقل **GeoShield** حماية الخصوصية ومنع التسريب من مستوى إضافات المتصفح مباشرةً إلى **مستوى نظام التشغيل في Windows وLinux**. صُمم التطبيق بالكامل باستخدام **Tauri v2 (Rust + WebView2 / WebKitGTK)**؛ بحجم ملف محمول لا يتجاوز **~5.6 ميجابايت** واستهلاك ذاكرة **~33 ميجابايت RAM** مع تشغيل في أقل من ثانية ودون أي ثقل من Electron.

بضغطة زر واحدة: يكتشف GeoShield عنوان IP الخاص بالـ VPN النشط، ويضبط المنطقة الزمنية والدولة واللغة عبر **600 منطقة IANA و249 دولة**، ويفرض **تشفير DNS-over-HTTPS الخالي من تسريب ECS**، ويقفل مستشعرات الموقع الجغرافي وتسريبات WebRTC (بما فيها عناوين LAN المحلية)، ويفعّل **مفتاح قطع اتصال شامل للـ VPN آمن للواي فاي (Wi-Fi-Safe Kill Switch)** يوقف التسريبات فور انقطاع الـ VPN دون تعطيل الواي فاي أو DHCP أو إعادة اتصال الـ VPN إطلاقاً.

---

<a id="features"></a>
## ✨ المميزات الرئيسية

| الوحدة | وظيفة GeoShield |
| :--- | :--- |
| ⚡ **أصلي وفائق الخفة (Tauri v2 + Rust)** | ملف محمول لـ Windows بحجم **~5.6 ميجابايت** (ومثبّت **~4.2 ميجابايت**)، وحزمة `.deb` لـ Linux بحجم **~3 ميجابايت** بالإضافة إلى `.AppImage` شامل. استدعاءات مباشرة لسجل Windows (`winreg`) وأدوات `nftables`/`timedatectl` في Linux باستهلاك **~33 ميجابايت RAM** ودعم كامل لـ DPI. |
| 🌍 **مزامنة عالمية للوقت والموقع** | كشف IP متعدد المزودين (`ipwho.is` ← `ip.realix.pro` ← `ipapi.co` ← `ip-api.com` ← `freeipapi.com`). يغطي جميع **600 منطقة CLDR + IANA** عبر **144 منطقة زمنية في Windows** مع احتياطي معزول إقليمياً (لا ينجرف لقارة أخرى حتى على نسخ Windows المعدّلة)، ويحدّث **GeoID وBCP-47 لـ 249 دولة** مع **59 إعداداً مسبقاً لمواقع VPN العالمية**. |
| 🔒 **حماية Zero-ECS DNS وIPv6** | يفرض DNS-over-HTTPS مشفّراً وخالياً من ECS (**Cloudflare `1.1.1.1` وQuad9 `9.9.9.9`**) عبر سياسات المتصفح الرسمية (`BuiltInDnsClientEnabled`، `DnsOverHttpsMode = secure`، ووضع TRR الصارم في Firefox) و`EnableAutoDoh` في Windows 11، لمنع مزود الخدمة أو Google DNS من كشف شبكتك الحقيقية عبر **EDNS Client Subnet (ECS)**. يحظر المنفذ `53` على كروت الشبكة الفيزيائية للمتصفحات فقط حتى لا يتأثر TUN VPN أو تيليجرام، ويحجب IPv6 (`2000::/3`) على شبكات VPN التي تدعم IPv4 فقط. |
| 📡 **قفل WebRTC ومستشعرات الموقع** | يطبّق سياسات `WebRtcIPHandling` على **Chrome وEdge وBrave وVivaldi وOpera وFirefox**، ويقفل جميع طبقات أذونات الموقع في Windows (`LocationAndSensors` و`NonPackaged` ومزود موقع Firefox)، ويحظر STUN عبر الجدار الناري مع عميل **RFC 5389 UDP STUN** مدمج بلغة Rust لفحص التسريب لحظياً. |
| 🛑 **مفتاح قطع اتصال شامل آمن للواي فاي** | يدعم **جميع برامج VPN** (WireGuard، OpenVPN، V2Ray/v2RayTun، Sing-Box، Throne، Clash، Hiddify، Nekoray، Proton، Mullvad، Nord، Windscribe، Tailscale، WARP وIKEv2/PPP/TUN). يعتمد تحققاً من خطوتين وقواعد ذرية (**لا يعدّل أبداً** سياسة `DefaultOutboundAction` العامة في Windows)، فتبقى شبكة Wi-Fi وDHCP وإعادة اتصال VPN سليمة دائماً. |
| ♻️ **استعادة مضمونة (عند الإغلاق أو التعطل أو إيقاف التشغيل)** | يعيد فوراً المنطقة الزمنية وGeoID واللغة وسياسات DNS/DoH/WebRTC ويزيل جميع قواعد `GeoShield_*` وجداول `nftables` عند الإغلاق أو إشارات `SIGTERM`/`SIGINT` أو إيقاف تشغيل Windows (`SetConsoleCtrlHandler`)، مع سكربت استعادة `RunOnce` في حال انقطاع الكهرباء المفاجئ. |
| 🧩 **إضافة المتصفح المرافقة (Manifest V3)** | إضافة مدمجة (`browser-companion/`) تعمل في `world: "MAIN"` عند `document_start` عبر الجسر المحلي (`127.0.0.1:47821`): محاكاة `navigator.geolocation` و`permissions.query`، توحيد `Intl.DateTimeFormat` و`Date.prototype` و`document.lastModified`، ضبط ترويسة `Accept-Language`، إزالة العناوين العامة والداخلية (`10.x`، `172.16-31.x`، `192.168.x`) من WebRTC SDP و`getStats()`، وإخفاء آثار التعديل على `Function.prototype.toString`. |
| 🎛️ **ملفات تعريف مخصصة وتحكم من شريط المهام** | يتضمن ملفي **Max Privacy** (الافتراضي) و**Balanced** مع إمكانية الإنشاء والتعديل والحذف وإعادة الترتيب والتبديل السريع من الواجهة أو System Tray. |
| 🔄 **تحديثات فورية تلقائية داخل التطبيق** | يتحقق من إصدارات GitHub Releases مباشرة، يفحص ترويسة الملف التنفيذي (`MZ` / `ELF`)، يستبدل الملف في مكانه ذرياً (دون إعادة تثبيت ومع تحديث رقم الإصدار في Windows `DisplayVersion`) ويعيد التشغيل بسلاسة. |
| 🩺 **سجلات خفيفة وتصدير تقرير التشخيص** | تدوير تلقائي للسجلات (بحد أقصى **512 كيلوبايت** وحذف تلقائي بعد 7 أيام) مع زر **Export Diagnostic Report** لإنشاء تقرير آمن وخالٍ من البيانات الشخصية لحل المشكلات بسرعة. |

---

<a id="screenshots"></a>
## 📸 لقطات الشاشة

<div align="center">
  <table>
    <tr>
      <td align="center">
        <img src="screenshots/main-protected.png" alt="الواجهة الرئيسية لـ GeoShield" width="240" /><br />
        <sub><strong>🛡️ لوحة التحكم الرئيسية</strong> — تشغيل بنقرة واحدة، أعلام الدول والملفات السريعة</sub>
      </td>
      <td align="center">
        <img src="screenshots/shield-hover.png" alt="فاحص الدروع المباشر" width="240" /><br />
        <sub><strong>🔍 فاحص الدروع</strong> — مرّر المؤشر لعرض حالة STUN وDoH/ECS والمنطقة الزمنية وKill Switch</sub>
      </td>
    </tr>
    <tr>
      <td align="center">
        <img src="screenshots/profiles-manager.png" alt="إدارة الملفات الشخصية" width="240" /><br />
        <sub><strong>🎛️ الملفات المخصصة</strong> — إنشاء وتعديل وترتيب وتبديل الإعدادات بنقرة واحدة</sub>
      </td>
      <td align="center">
        <img src="screenshots/settings.png" alt="الإعدادات" width="240" /><br />
        <sub><strong>⚙️ الإعدادات</strong> — Kill Switch، وضع WebRTC الصارم، حجب IPv6، التحديثات والتشخيص</sub>
      </td>
    </tr>
  </table>
</div>

---

<a id="download"></a>
## ⬇️ التحميل والتثبيت

افتح صفحة **[أحدث إصدار (v2.9.0)](https://github.com/RoseGoli/GeoShield/releases/latest)** واختر نظامك:

### 🪟 Windows 10 / 11 (x64)
- **[`GeoShield-Portable.exe`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Portable.exe)** — ملف تنفيذي محمول واحد (**~5.6 ميجابايت**، لا يحتاج تثبيتاً، يدعم التحديث الفوري)
- **[`GeoShield-Setup-2.9.0.exe`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Setup-2.9.0.exe)** — مثبّت NSIS خفيف (**~4.2 ميجابايت**) مع اختصارات قائمة ابدأ وسطح المكتب

> 💡 يتضمن إصدار Windows صلاحية `requireAdministrator` تلقائياً ليطلب موافقة UAC عند التشغيل لتفعيل الحماية الكاملة للوقت والجدار الناري والسجل.

### 🐧 Linux (x86_64)
- **[`GeoShield-Linux-x86_64.AppImage`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Linux-x86_64.AppImage)** — ملف AppImage شامل ومحمول (يدعم التحديث الفوري، `pkexec`، X11 وWayland):

</div>

```bash
chmod +x GeoShield-Linux-x86_64.AppImage
./GeoShield-Linux-x86_64.AppImage
```

<div dir="rtl">

- **[`GeoShield-Linux-2.9.0-amd64.deb`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-Linux-2.9.0-amd64.deb)** — حزمة أصلية لأنظمة Debian / Ubuntu / Mint / Pop!_OS (**~3.0 ميجابايت**):

</div>

```bash
sudo apt install ./GeoShield-Linux-2.9.0-amd64.deb
```

<div dir="rtl">

> 💡 في Linux اضغط على **Run as Admin** داخل التطبيق لرفع الصلاحيات بأمان عبر Polkit (`pkexec`) — أو شغّله مباشرة عبر `sudo ./GeoShield-Linux-x86_64.AppImage` (يقوم GeoShield بربط `DISPLAY` و`XAUTHORITY` تلقائياً).

### 🍎 macOS (Apple Silicon و Intel — نسخة Universal)
- **[`GeoShield-macOS-Universal.dmg`](https://github.com/RoseGoli/GeoShield/releases/latest/download/GeoShield-macOS-Universal.dmg)** — حزمة أصلية لنظام macOS 12+ (متوافقة مع معالجات M1–M4 و Intel):
  1. افتح `GeoShield-macOS-Universal.dmg` واسحب **GeoShield** إلى مجلد **Applications**.
  2. إذا ظهر تنبيه Gatekeeper للبناء غير الموقّع، نفّذ هذا الأمر مرة واحدة في Terminal:

</div>

```bash
xattr -cr /Applications/GeoShield.app
```

<div dir="rtl">

  3. شغّل التطبيق واضغط **Run as Admin** لتفعيل جدار الحماية `pf` والمنطقة الزمنية `systemsetup` وسياسات المتصفح.

---

<a id="companion"></a>
## 🧩 إضافة المتصفح المرافقة

لتحقيق توافق كامل على مستوى المتصفح (إحداثيات GPS، المنطقة الزمنية ICU، ترويسة `Accept-Language` وإزالة عناوين LAN المحلية في WebRTC):

1. افتح `chrome://extensions` (أو `edge://extensions` / `brave://extensions` / `vivaldi://extensions`).
2. فعّل **وضع المطوّر (Developer mode)**.
3. اضغط **تحميل إضافة غير مضغوطة (Load unpacked)** واختر مجلد `browser-companion/` (أو اضغط **Open Extension Folder** من الإعدادات داخل GeoShield).
4. بعد تفعيل الدرع لأول مرة، **أعد تشغيل المتصفح مرة واحدة** (أو افتح `chrome://policy` واضغط **Reload policies**) لتطبيق سياسات `DnsOverHttpsMode = secure` وWebRTC فوراً.

---

<a id="diagnostics"></a>
## 🩺 التشخيص والسجلات

إذا لم يتم التعرف على نفق VPN أو أردت فحص قواعد الجدار الناري:
1. افتح **Settings** ← **Diagnostics & Logs**.
2. اضغط **Export Diagnostic Report** — سينشئ GeoShield تقريراً مضغوطاً وآمناً (خالياً من البيانات الشخصية، يتضمن واجهات الشبكة وعمليات VPN وقواعد الجدار الناري وحالة البروكسي وأحدث السجلات) ويفتح مكانه مباشرة.
3. مساحة السجلات محدودة بصرامة بـ **512 كيلوبايت** (ملفان × 256 كيلوبايت) مع حذف تلقائي للسجلات الأقدم من **7 أيام**.

---

<a id="architecture"></a>
## 🏗️ بنية المشروع

</div>

```text
GeoShield/
├── src-tauri/                     # الواجهة الخلفية الأصلية بـ Rust (Tauri v2)
│   ├── src/
│   │   ├── main.rs                # نقطة الدخول وحماية X11/Wayland/root وإشارات Linux
│   │   ├── lib.rs                 # أوامر Tauri، أيقونة النظام، DPI وخطافات الإغلاق
│   │   ├── coordinator.rs         # إدارة الحالة، مراقب VPN، فحص التسريب والملفات
│   │   ├── protections.rs         # Windows: الوقت، الموقع، DoH/ECS، WebRTC، IPv6 وKill Switch
│   │   ├── protections_linux.rs   # Linux: timedatectl، nftables، سياسات DoH/WebRTC وKill Switch
│   │   ├── geo_data.rs            # 600 منطقة CLDR/IANA، 144 منطقة Windows و249 دولة ISO
│   │   ├── timezone.rs            # محلّل المناطق الزمنية المعزول إقليمياً
│   │   ├── presets.rs             # 59 موقعاً جاهزاً لخوادم VPN العالمية
│   │   ├── vpn_detector.rs        # كاشف VPN شامل لنظامي Windows وLinux
│   │   ├── geoip.rs               # كشف GeoIP متعدد المزودين وفحص تسريب IPv6
│   │   ├── stun.rs                # عميل RFC 5389 UDP STUN مدمج
│   │   ├── recovery.rs            # استعادة فورية عند الإغلاق واستعادة RunOnce بعد التعطل
│   │   ├── updater.rs             # التحقق من GitHub Releases والتبديل الذري للملف
│   │   ├── logger.rs              # مسجّل مدمج (512 KB) وتصدير تقارير التشخيص
│   │   ├── bridge.rs              # جسر محلي 127.0.0.1:47821 لإضافة المتصفح
│   │   ├── win_utils.rs           # أدوات Win32 Registry/UAC ورفع صلاحيات pkexec في Linux
│   │   └── models.rs              # نماذج بيانات IPC المشتركة
│   ├── build.rs                   # تضمين مانيفست requireAdministrator وPerMonitorV2
│   └── tauri.conf.json            # إعدادات نافذة Tauri v2 وCSP وحزم التثبيت
├── src/                           # واجهة WebView (HTML, CSS, TypeScript)
├── browser-companion/             # إضافة Manifest V3 للمتصفحات
├── docs/                          # الأدلة متعددة اللغات (RU/FA/AR) ولقطات الشاشة
└── .github/workflows/             # بناء وإصدار تلقائي لـ Windows x64 وLinux x86_64
```

<div dir="rtl">

---

<a id="build"></a>
## 🛠️ البناء من المصدر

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

تظهر ملفات البناء في `src-tauri/target/release/`، كما يقوم كل وسم `v*` ببناء ونشر جميع حزم Windows وLinux الأربع تلقائياً عبر [.github/workflows/build-windows.yml](../.github/workflows/build-windows.yml).

---

<a id="security"></a>
## 🔐 الأمان والخصوصية

- **صفر تتبّع (Zero Telemetry):** لا يجمع GeoShield أي تحليلات أو بيانات استخدام. تبقى جميع الإعدادات والسجلات والنسخ الاحتياطية للنظام محلية بالكامل (`%APPDATA%\GeoShield\GeoShieldData` في Windows و`~/.config/GeoShield` في Linux).
- **استعادة شبكة آمنة عند الأعطال:** لا يغيّر GeoShield **أبداً** سياسة `DefaultOutboundAction` العامة لجدار حماية Windows، وحتى بعد انقطاع الطاقة المفاجئ يقوم سكربت `RunOnce` بتنظيف كافة القواعد واستعادة الإعدادات عند الإقلاع التالي.
- **ملاحظة حول اختلاف IP بين المواقع:** يحمي GeoShield من تسريبات DNS/ECS وWebRTC وIPv6 والمنطقة الزمنية والموقع، بينما يعتمد عنوان IP الخارجي وتصنيفه (Datacenter/Residential) على خادم وقواعد التوجيه في برنامج الـ VPN نفسه.

---

## 📄 الرخصة

مرخّص بموجب رخصة [MIT License](../LICENSE).

</div>

<div align="center">
  <a href="#top">⬆️ العودة للأعلى</a>
</div>
