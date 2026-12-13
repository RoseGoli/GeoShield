/**
 * GeoShield Browser Companion — Main-World Anti-Leak & Spoofing Engine (v2.3.0)
 *
 * Runs at `document_start` in the page's MAIN world across all frames:
 *  1. Native Function.prototype.toString masking (anti-tamper detection)
 *  2. Brand-compliant Geolocation API + Permissions API (deterministic offset, no teleporting)
 *  3. Full ICU-consistent Timezone alignment: Intl.DateTimeFormat, Date.prototype getters &
 *     formatters, DST-accurate getTimezoneOffset(), and Document.prototype.lastModified
 *  4. Full Locale alignment: navigator.language(s), Intl.* constructors & toLocaleString()
 *     (paired with background.js MV3 declarativeNetRequest Accept-Language header alignment)
 *  5. WebRTC RTCPeerConnection + getStats() candidate scrubbing (strict mode belt-and-suspenders)
 */
(function () {
  if (window.__GEOSHIELD_INJECTED_V2__) return;
  Object.defineProperty(window, '__GEOSHIELD_INJECTED_V2__', {
    value: true,
    enumerable: false,
    configurable: false
  });

  const SEED_KEY = '__geoshield_profile_seed_v2';
  const SESSION_GPS_SEED = Math.floor(Math.random() * 0x7fffffff) + 1;

  let activeProfile = null;
  try {
    const cached = sessionStorage.getItem(SEED_KEY);
    if (cached) {
      const parsed = JSON.parse(cached);
      if (parsed && parsed.active) {
        activeProfile = parsed;
      }
    }
  } catch {
    // Sandboxed frame or restricted storage
  }

  window.addEventListener('message', (event) => {
    if (event.source !== window || !event.data || event.data.source !== 'GEOSHIELD_COMPANION') {
      return;
    }
    activeProfile = event.data.profile || null;
  });

  // ==========================================================================
  // 0. Native Function Masking (WeakMap-backed Function.prototype.toString)
  // ==========================================================================
  const nativeFnMap = new WeakMap();
  const origFnToString = Function.prototype.toString;

  function maskAsNative(fn, name) {
    if (typeof fn !== 'function') return fn;
    const label = name || fn.name || '';
    nativeFnMap.set(fn, `function ${label}() { [native code] }`);
    return fn;
  }

  const wrappedToString = function toString() {
    if (nativeFnMap.has(this)) {
      return nativeFnMap.get(this);
    }
    return origFnToString.call(this);
  };
  maskAsNative(wrappedToString, 'toString');
  try {
    Object.defineProperty(Function.prototype, 'toString', {
      value: wrappedToString,
      writable: true,
      configurable: true
    });
  } catch {
    // Non-configurable in rare hardened realms
  }

  // ==========================================================================
  // State Helpers
  // ==========================================================================
  function getSpoofedTimezone() {
    if (
      activeProfile &&
      activeProfile.active &&
      activeProfile.timezoneSpoofingEnabled &&
      typeof activeProfile.ianaTimezone === 'string' &&
      activeProfile.ianaTimezone.length > 0
    ) {
      return activeProfile.ianaTimezone;
    }
    return null;
  }

  function getSpoofedLocale() {
    if (
      activeProfile &&
      activeProfile.active &&
      activeProfile.localeSyncEnabled &&
      typeof activeProfile.locale === 'string' &&
      activeProfile.locale.length > 0
    ) {
      return activeProfile.locale;
    }
    return null;
  }

  function isLocationSpoofActive() {
    return Boolean(
      activeProfile &&
        activeProfile.active &&
        activeProfile.locationSpoofingEnabled &&
        typeof activeProfile.latitude === 'number' &&
        typeof activeProfile.longitude === 'number' &&
        Number.isFinite(activeProfile.latitude) &&
        Number.isFinite(activeProfile.longitude)
    );
  }

  function isWebrtcProtectionActive() {
    return Boolean(
      activeProfile &&
        activeProfile.active &&
        activeProfile.webrtcProtectionEnabled
    );
  }

  function isStrictWebrtcActive() {
    return Boolean(isWebrtcProtectionActive() && activeProfile.webrtcStrictMode);
  }

  // ==========================================================================
  // 1. Geolocation API + Permissions API (Deterministic + Brand-Compliant)
  // ==========================================================================
  function deterministicHash01(seed, lat, lon, salt) {
    const key = `${seed}|${salt}|${lat}|${lon}`;
    let h = 1779033703 ^ key.length;
    for (let i = 0; i < key.length; i++) {
      h = Math.imul(h ^ key.charCodeAt(i), 3432918353);
      h = (h << 13) | (h >>> 19);
    }
    h = Math.imul(h ^ (h >>> 16), 2246822507);
    h = Math.imul(h ^ (h >>> 13), 3266489909);
    h = (h ^ (h >>> 16)) >>> 0;
    return h / 4294967296;
  }

  function computeStableSpoofCoords(profile) {
    const baseLat = Number(profile.latitude);
    const baseLon = Number(profile.longitude);
    const radiusM = Math.max(15, Math.min(60, Number(profile.accuracyMeters || 28)));
    const dist = Math.sqrt(deterministicHash01(SESSION_GPS_SEED, baseLat, baseLon, 0x9e3779b9)) * radiusM;
    const bearing = deterministicHash01(SESSION_GPS_SEED, baseLat, baseLon, 0x85ebca6b) * Math.PI * 2;
    const earthRadius = 6371000;
    const dLat = (dist * Math.cos(bearing)) / earthRadius * (180 / Math.PI);
    const cosLat = Math.max(0.01, Math.cos((baseLat * Math.PI) / 180));
    const dLon = (dist * Math.sin(bearing)) / (earthRadius * cosLat) * (180 / Math.PI);
    const accJitter = Math.round(deterministicHash01(SESSION_GPS_SEED, baseLat, baseLon, 0x517cc1b7) * 14);
    return {
      latitude: Math.max(-90, Math.min(90, baseLat + dLat)),
      longitude: Math.max(-180, Math.min(180, baseLon + dLon)),
      accuracy: Math.max(12, Math.round(Number(profile.accuracyMeters || 25) + accJitter - 5))
    };
  }

  function buildGeolocationPosition(profile) {
    const c = computeStableSpoofCoords(profile);
    const coordsObj =
      typeof GeolocationCoordinates !== 'undefined' && GeolocationCoordinates.prototype
        ? Object.create(GeolocationCoordinates.prototype)
        : {};

    const coordProps = {
      latitude: c.latitude,
      longitude: c.longitude,
      accuracy: c.accuracy,
      altitude: null,
      altitudeAccuracy: null,
      heading: null,
      speed: null
    };
    for (const [k, v] of Object.entries(coordProps)) {
      Object.defineProperty(coordsObj, k, {
        value: v,
        writable: false,
        enumerable: true,
        configurable: false
      });
    }
    Object.defineProperty(coordsObj, 'toJSON', {
      value: maskAsNative(function toJSON() {
        return { ...coordProps };
      }, 'toJSON'),
      enumerable: false,
      configurable: true
    });

    const posObj =
      typeof GeolocationPosition !== 'undefined' && GeolocationPosition.prototype
        ? Object.create(GeolocationPosition.prototype)
        : {};
    const ts = Date.now();
    Object.defineProperty(posObj, 'coords', {
      value: coordsObj,
      writable: false,
      enumerable: true,
      configurable: false
    });
    Object.defineProperty(posObj, 'timestamp', {
      value: ts,
      writable: false,
      enumerable: true,
      configurable: false
    });
    Object.defineProperty(posObj, 'toJSON', {
      value: maskAsNative(function toJSON() {
        return { coords: { ...coordProps }, timestamp: ts };
      }, 'toJSON'),
      enumerable: false,
      configurable: true
    });
    return posObj;
  }

  const origGeolocation = navigator.geolocation;
  if (origGeolocation) {
    const origGetCurrentPosition = origGeolocation.getCurrentPosition.bind(origGeolocation);
    const origWatchPosition = origGeolocation.watchPosition.bind(origGeolocation);
    const origClearWatch = origGeolocation.clearWatch.bind(origGeolocation);
    const spoofedWatches = new Map();
    let nextWatchId = 700001;

    origGeolocation.getCurrentPosition = maskAsNative(function getCurrentPosition(
      success,
      error,
      options
    ) {
      if (isLocationSpoofActive()) {
        if (typeof success === 'function') {
          const snap = activeProfile;
          setTimeout(() => {
            try {
              success(buildGeolocationPosition(snap));
            } catch {
              // Ignore page callback errors
            }
          }, 28);
        }
        return;
      }
      return origGetCurrentPosition(success, error, options);
    }, 'getCurrentPosition');

    origGeolocation.watchPosition = maskAsNative(function watchPosition(success, error, options) {
      if (isLocationSpoofActive()) {
        const id = nextWatchId++;
        const timer = setTimeout(() => {
          if (!spoofedWatches.has(id)) return;
          if (typeof success === 'function' && isLocationSpoofActive()) {
            try {
              success(buildGeolocationPosition(activeProfile));
            } catch {
              // Ignore page callback errors
            }
          }
        }, 28);
        spoofedWatches.set(id, timer);
        return id;
      }
      return origWatchPosition(success, error, options);
    }, 'watchPosition');

    origGeolocation.clearWatch = maskAsNative(function clearWatch(watchId) {
      if (spoofedWatches.has(watchId)) {
        clearTimeout(spoofedWatches.get(watchId));
        spoofedWatches.delete(watchId);
        return;
      }
      return origClearWatch(watchId);
    }, 'clearWatch');
  }

  // Brand-compliant navigator.permissions.query({ name: 'geolocation' })
  if (navigator.permissions && typeof navigator.permissions.query === 'function') {
    const origPermissionsQuery = navigator.permissions.query.bind(navigator.permissions);
    navigator.permissions.query = maskAsNative(function query(descriptor) {
      if (descriptor && descriptor.name === 'geolocation' && isLocationSpoofActive()) {
        const statusObj =
          typeof PermissionStatus !== 'undefined' && PermissionStatus.prototype
            ? Object.create(PermissionStatus.prototype)
            : new EventTarget();
        let onchangeHandler = null;
        Object.defineProperty(statusObj, 'state', {
          value: 'granted',
          writable: false,
          enumerable: true,
          configurable: false
        });
        Object.defineProperty(statusObj, 'name', {
          value: 'geolocation',
          writable: false,
          enumerable: true,
          configurable: false
        });
        Object.defineProperty(statusObj, 'onchange', {
          get: maskAsNative(function get() {
            return onchangeHandler;
          }, 'get onchange'),
          set: maskAsNative(function set(v) {
            onchangeHandler = typeof v === 'function' ? v : null;
          }, 'set onchange'),
          enumerable: true,
          configurable: true
        });
        return Promise.resolve(statusObj);
      }
      return origPermissionsQuery(descriptor);
    }, 'query');
  }

  // ==========================================================================
  // 2. Full ICU-Consistent Timezone & Date Alignment + document.lastModified
  // ==========================================================================
  const OrigDateTimeFormat = Intl.DateTimeFormat;
  const origGetTime = Date.prototype.getTime;
  const origGetTimezoneOffset = Date.prototype.getTimezoneOffset;
  const origGetFullYear = Date.prototype.getFullYear;
  const origGetMonth = Date.prototype.getMonth;
  const origGetDate = Date.prototype.getDate;
  const origGetDay = Date.prototype.getDay;
  const origGetHours = Date.prototype.getHours;
  const origGetMinutes = Date.prototype.getMinutes;
  const origGetSeconds = Date.prototype.getSeconds;
  const origDateToString = Date.prototype.toString;
  const origDateToDateString = Date.prototype.toDateString;
  const origDateToTimeString = Date.prototype.toTimeString;
  const origDateToLocaleString = Date.prototype.toLocaleString;
  const origDateToLocaleDateString = Date.prototype.toLocaleDateString;
  const origDateToLocaleTimeString = Date.prototype.toLocaleTimeString;

  const WEEKDAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
  const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

  const formatterCache = new Map();
  function getNativeFormatter(locale, optionsKey, options) {
    const key = `${locale}|${optionsKey}`;
    let fmt = formatterCache.get(key);
    if (!fmt) {
      fmt = new OrigDateTimeFormat(locale, options);
      if (formatterCache.size > 48) formatterCache.clear();
      formatterCache.set(key, fmt);
    }
    return fmt;
  }

  function computeJsTimezoneOffsetMinutes(ianaTz, date) {
    try {
      const fmt = getNativeFormatter('en-US', `off:${ianaTz}`, {
        timeZone: ianaTz,
        timeZoneName: 'shortOffset'
      });
      const parts = fmt.formatToParts(date);
      const tzPart = parts.find((p) => p.type === 'timeZoneName');
      const val = tzPart ? tzPart.value : 'GMT';
      if (val === 'GMT' || val === 'UTC') return 0;
      const m = val.match(/^GMT([+-])(\d{1,2})(?::(\d{2}))?$/);
      if (!m) return null;
      const sign = m[1] === '+' ? 1 : -1;
      const mins = parseInt(m[2], 10) * 60 + parseInt(m[3] || '0', 10);
      // JS getTimezoneOffset() sign convention: UTC+01:00 => -60, UTC-05:00 => +300
      return -sign * mins;
    } catch {
      return null;
    }
  }

  function getSpoofedDateParts(ianaTz, date) {
    try {
      const fmt = getNativeFormatter('en-US', `parts:${ianaTz}`, {
        timeZone: ianaTz,
        hourCycle: 'h23',
        weekday: 'short',
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit'
      });
      const parts = fmt.formatToParts(date);
      const map = {};
      for (const p of parts) {
        if (p.type !== 'literal') map[p.type] = p.value;
      }
      const hourRaw = parseInt(map.hour, 10);
      return {
        year: parseInt(map.year, 10),
        month: parseInt(map.month, 10) - 1, // 0..11
        day: parseInt(map.day, 10),
        weekday: WEEKDAYS.indexOf(map.weekday),
        weekdayStr: map.weekday,
        hour: hourRaw === 24 ? 0 : hourRaw,
        minute: parseInt(map.minute, 10),
        second: parseInt(map.second, 10)
      };
    } catch {
      return null;
    }
  }

  function getLongTzName(ianaTz, date) {
    try {
      const fmt = getNativeFormatter('en-US', `long:${ianaTz}`, {
        timeZone: ianaTz,
        timeZoneName: 'long'
      });
      const parts = fmt.formatToParts(date);
      const p = parts.find((x) => x.type === 'timeZoneName');
      return p ? p.value : ianaTz;
    } catch {
      return ianaTz;
    }
  }

  function pad2(n) {
    return n < 10 ? `0${n}` : `${n}`;
  }

  function pad4(n) {
    if (n < 0) return `-${String(-n).padStart(4, '0')}`;
    return String(n).padStart(4, '0');
  }

  function formatGmtOffset(jsOffsetMinutes) {
    const eastMinutes = -jsOffsetMinutes;
    const sign = eastMinutes >= 0 ? '+' : '-';
    const abs = Math.abs(eastMinutes);
    const h = Math.floor(abs / 60);
    const m = abs % 60;
    return `GMT${sign}${pad2(h)}${pad2(m)}`;
  }

  // Wrap Intl.DateTimeFormat constructor (injects default timeZone & locale when omitted)
  const WrappedDateTimeFormat = maskAsNative(function DateTimeFormat(locales, options) {
    const spoofTz = getSpoofedTimezone();
    const spoofLoc = getSpoofedLocale();
    const effLocales = locales === undefined && spoofLoc ? spoofLoc : locales;
    let effOptions = options;
    if (spoofTz && (!options || options.timeZone === undefined)) {
      effOptions = options ? { ...options, timeZone: spoofTz } : { timeZone: spoofTz };
    }
    try {
      return new OrigDateTimeFormat(effLocales, effOptions);
    } catch {
      return new OrigDateTimeFormat(locales, options);
    }
  }, 'DateTimeFormat');
  WrappedDateTimeFormat.prototype = OrigDateTimeFormat.prototype;
  WrappedDateTimeFormat.supportedLocalesOf = OrigDateTimeFormat.supportedLocalesOf;
  try {
    Object.defineProperty(Intl, 'DateTimeFormat', {
      value: WrappedDateTimeFormat,
      writable: true,
      configurable: true
    });
  } catch {
    // Ignore
  }

  // Date.prototype overrides
  Date.prototype.getTimezoneOffset = maskAsNative(function getTimezoneOffset() {
    if (Number.isNaN(origGetTime.call(this))) return NaN;
    const tz = getSpoofedTimezone();
    if (tz) {
      const off = computeJsTimezoneOffsetMinutes(tz, this);
      if (typeof off === 'number') return off;
    }
    return origGetTimezoneOffset.call(this);
  }, 'getTimezoneOffset');

  Date.prototype.getFullYear = maskAsNative(function getFullYear() {
    if (Number.isNaN(origGetTime.call(this))) return NaN;
    const tz = getSpoofedTimezone();
    if (tz) {
      const p = getSpoofedDateParts(tz, this);
      if (p) return p.year;
    }
    return origGetFullYear.call(this);
  }, 'getFullYear');

  Date.prototype.getMonth = maskAsNative(function getMonth() {
    if (Number.isNaN(origGetTime.call(this))) return NaN;
    const tz = getSpoofedTimezone();
    if (tz) {
      const p = getSpoofedDateParts(tz, this);
      if (p) return p.month;
    }
    return origGetMonth.call(this);
  }, 'getMonth');

  Date.prototype.getDate = maskAsNative(function getDate() {
    if (Number.isNaN(origGetTime.call(this))) return NaN;
    const tz = getSpoofedTimezone();
    if (tz) {
      const p = getSpoofedDateParts(tz, this);
      if (p) return p.day;
    }
    return origGetDate.call(this);
  }, 'getDate');

  Date.prototype.getDay = maskAsNative(function getDay() {
    if (Number.isNaN(origGetTime.call(this))) return NaN;
    const tz = getSpoofedTimezone();
    if (tz) {
      const p = getSpoofedDateParts(tz, this);
      if (p && p.weekday >= 0) return p.weekday;
    }
    return origGetDay.call(this);
  }, 'getDay');

  Date.prototype.getHours = maskAsNative(function getHours() {
    if (Number.isNaN(origGetTime.call(this))) return NaN;
    const tz = getSpoofedTimezone();
    if (tz) {
      const p = getSpoofedDateParts(tz, this);
      if (p) return p.hour;
    }
    return origGetHours.call(this);
  }, 'getHours');

  Date.prototype.getMinutes = maskAsNative(function getMinutes() {
    if (Number.isNaN(origGetTime.call(this))) return NaN;
    const tz = getSpoofedTimezone();
    if (tz) {
      const p = getSpoofedDateParts(tz, this);
      if (p) return p.minute;
    }
    return origGetMinutes.call(this);
  }, 'getMinutes');

  Date.prototype.getSeconds = maskAsNative(function getSeconds() {
    if (Number.isNaN(origGetTime.call(this))) return NaN;
    const tz = getSpoofedTimezone();
    if (tz) {
      const p = getSpoofedDateParts(tz, this);
      if (p) return p.second;
    }
    return origGetSeconds.call(this);
  }, 'getSeconds');

  Date.prototype.toDateString = maskAsNative(function toDateString() {
    if (Number.isNaN(origGetTime.call(this))) return 'Invalid Date';
    const tz = getSpoofedTimezone();
    if (tz) {
      const p = getSpoofedDateParts(tz, this);
      if (p && p.weekday >= 0) {
        return `${WEEKDAYS[p.weekday]} ${MONTHS[p.month]} ${pad2(p.day)} ${pad4(p.year)}`;
      }
    }
    return origDateToDateString.call(this);
  }, 'toDateString');

  Date.prototype.toTimeString = maskAsNative(function toTimeString() {
    if (Number.isNaN(origGetTime.call(this))) return 'Invalid Date';
    const tz = getSpoofedTimezone();
    if (tz) {
      const p = getSpoofedDateParts(tz, this);
      const off = computeJsTimezoneOffsetMinutes(tz, this);
      if (p && typeof off === 'number') {
        const longName = getLongTzName(tz, this);
        return `${pad2(p.hour)}:${pad2(p.minute)}:${pad2(p.second)} ${formatGmtOffset(off)} (${longName})`;
      }
    }
    return origDateToTimeString.call(this);
  }, 'toTimeString');

  Date.prototype.toString = maskAsNative(function toString() {
    if (Number.isNaN(origGetTime.call(this))) return 'Invalid Date';
    const tz = getSpoofedTimezone();
    if (tz) {
      const p = getSpoofedDateParts(tz, this);
      const off = computeJsTimezoneOffsetMinutes(tz, this);
      if (p && p.weekday >= 0 && typeof off === 'number') {
        const longName = getLongTzName(tz, this);
        return `${WEEKDAYS[p.weekday]} ${MONTHS[p.month]} ${pad2(p.day)} ${pad4(p.year)} ${pad2(p.hour)}:${pad2(p.minute)}:${pad2(p.second)} ${formatGmtOffset(off)} (${longName})`;
      }
    }
    return origDateToString.call(this);
  }, 'toString');

  Date.prototype.toLocaleString = maskAsNative(function toLocaleString(locales, options) {
    if (Number.isNaN(origGetTime.call(this))) return 'Invalid Date';
    const tz = getSpoofedTimezone();
    const loc = getSpoofedLocale();
    if (tz || loc) {
      const effLoc = locales === undefined && loc ? loc : locales;
      const effOpts =
        tz && (!options || options.timeZone === undefined)
          ? options
            ? { ...options, timeZone: tz }
            : { timeZone: tz }
          : options;
      try {
        return origDateToLocaleString.call(this, effLoc, effOpts);
      } catch {
        // Fallback
      }
    }
    return origDateToLocaleString.call(this, locales, options);
  }, 'toLocaleString');

  Date.prototype.toLocaleDateString = maskAsNative(function toLocaleDateString(locales, options) {
    if (Number.isNaN(origGetTime.call(this))) return 'Invalid Date';
    const tz = getSpoofedTimezone();
    const loc = getSpoofedLocale();
    if (tz || loc) {
      const effLoc = locales === undefined && loc ? loc : locales;
      const effOpts =
        tz && (!options || options.timeZone === undefined)
          ? options
            ? { ...options, timeZone: tz }
            : { timeZone: tz }
          : options;
      try {
        return origDateToLocaleDateString.call(this, effLoc, effOpts);
      } catch {
        // Fallback
      }
    }
    return origDateToLocaleDateString.call(this, locales, options);
  }, 'toLocaleDateString');

  Date.prototype.toLocaleTimeString = maskAsNative(function toLocaleTimeString(locales, options) {
    if (Number.isNaN(origGetTime.call(this))) return 'Invalid Date';
    const tz = getSpoofedTimezone();
    const loc = getSpoofedLocale();
    if (tz || loc) {
      const effLoc = locales === undefined && loc ? loc : locales;
      const effOpts =
        tz && (!options || options.timeZone === undefined)
          ? options
            ? { ...options, timeZone: tz }
            : { timeZone: tz }
          : options;
      try {
        return origDateToLocaleTimeString.call(this, effLoc, effOpts);
      } catch {
        // Fallback
      }
    }
    return origDateToLocaleTimeString.call(this, locales, options);
  }, 'toLocaleTimeString');

  // Document.prototype.lastModified override (closes OS-timezone leak via lastModified)
  try {
    const lastModDesc = Object.getOwnPropertyDescriptor(Document.prototype, 'lastModified');
    if (lastModDesc && typeof lastModDesc.get === 'function') {
      const origLastModGet = lastModDesc.get;
      Object.defineProperty(Document.prototype, 'lastModified', {
        get: maskAsNative(function lastModified() {
          const nativeVal = origLastModGet.call(this);
          const tz = getSpoofedTimezone();
          if (!tz || typeof nativeVal !== 'string') return nativeVal;
          // Native format: "MM/DD/YYYY HH:MM:SS" formatted in real OS local timezone
          const m = nativeVal.match(/^(\d{2})\/(\d{2})\/(\d{4}) (\d{2}):(\d{2}):(\d{2})$/);
          if (!m) return nativeVal;
          const utcGuess = Date.UTC(
            parseInt(m[3], 10),
            parseInt(m[1], 10) - 1,
            parseInt(m[2], 10),
            parseInt(m[4], 10),
            parseInt(m[5], 10),
            parseInt(m[6], 10)
          );
          const realOff = origGetTimezoneOffset.call(new Date(utcGuess));
          const realUtcDate = new Date(utcGuess + realOff * 60000);
          const p = getSpoofedDateParts(tz, realUtcDate);
          if (!p) return nativeVal;
          return `${pad2(p.month + 1)}/${pad2(p.day)}/${pad4(p.year)} ${pad2(p.hour)}:${pad2(p.minute)}:${pad2(p.second)}`;
        }, 'get lastModified'),
        enumerable: true,
        configurable: true
      });
    }
  } catch {
    // Ignore
  }

  // ==========================================================================
  // 3. Complete Locale Overrides (navigator.language(s) + Intl.* + toLocaleString)
  // ==========================================================================
  const origLangDesc = Object.getOwnPropertyDescriptor(Navigator.prototype, 'language');
  const origLangsDesc = Object.getOwnPropertyDescriptor(Navigator.prototype, 'languages');
  let cachedLangKey = null;
  let cachedLangsArray = null;

  function buildLanguagesList(locale) {
    if (cachedLangKey === locale && cachedLangsArray) return cachedLangsArray;
    const base = locale.split('-')[0].toLowerCase();
    const list = locale.toLowerCase() === base ? [locale] : [locale, base];
    cachedLangKey = locale;
    cachedLangsArray = Object.freeze(list);
    return cachedLangsArray;
  }

  if (origLangDesc && typeof origLangDesc.get === 'function') {
    const origGetLang = origLangDesc.get;
    try {
      Object.defineProperty(Navigator.prototype, 'language', {
        get: maskAsNative(function language() {
          const loc = getSpoofedLocale();
          return loc || origGetLang.call(this);
        }, 'get language'),
        enumerable: true,
        configurable: true
      });
    } catch {
      // Ignore
    }
  }

  if (origLangsDesc && typeof origLangsDesc.get === 'function') {
    const origGetLangs = origLangsDesc.get;
    try {
      Object.defineProperty(Navigator.prototype, 'languages', {
        get: maskAsNative(function languages() {
          const loc = getSpoofedLocale();
          return loc ? buildLanguagesList(loc) : origGetLangs.call(this);
        }, 'get languages'),
        enumerable: true,
        configurable: true
      });
    } catch {
      // Ignore
    }
  }

  // Wrap other Intl constructors so default locale agrees with navigator.language
  const INTL_CTORS = [
    'NumberFormat',
    'Collator',
    'RelativeTimeFormat',
    'ListFormat',
    'PluralRules',
    'DisplayNames',
    'Segmenter'
  ];
  for (const ctorName of INTL_CTORS) {
    const OrigCtor = Intl[ctorName];
    if (typeof OrigCtor !== 'function') continue;
    const Wrapped = maskAsNative(function (locales, options) {
      const loc = getSpoofedLocale();
      const effLocales = locales === undefined && loc ? loc : locales;
      try {
        return new OrigCtor(effLocales, options);
      } catch {
        return new OrigCtor(locales, options);
      }
    }, ctorName);
    Wrapped.prototype = OrigCtor.prototype;
    if (typeof OrigCtor.supportedLocalesOf === 'function') {
      Wrapped.supportedLocalesOf = OrigCtor.supportedLocalesOf;
    }
    try {
      Object.defineProperty(Intl, ctorName, {
        value: Wrapped,
        writable: true,
        configurable: true
      });
    } catch {
      // Ignore
    }
  }

  // Number / BigInt / Array toLocaleString default locale alignment
  const origNumToLocale = Number.prototype.toLocaleString;
  Number.prototype.toLocaleString = maskAsNative(function toLocaleString(locales, options) {
    const loc = getSpoofedLocale();
    if (locales === undefined && loc) {
      try {
        return origNumToLocale.call(this, loc, options);
      } catch {
        // Fallback
      }
    }
    return origNumToLocale.call(this, locales, options);
  }, 'toLocaleString');

  if (typeof BigInt !== 'undefined' && BigInt.prototype.toLocaleString) {
    const origBigIntToLocale = BigInt.prototype.toLocaleString;
    BigInt.prototype.toLocaleString = maskAsNative(function toLocaleString(locales, options) {
      const loc = getSpoofedLocale();
      if (locales === undefined && loc) {
        try {
          return origBigIntToLocale.call(this, loc, options);
        } catch {
          // Fallback
        }
      }
      return origBigIntToLocale.call(this, locales, options);
    }, 'toLocaleString');
  }

  // ==========================================================================
  // 4. WebRTC RTCPeerConnection Strict Protection + getStats() Scrubbing
  // ==========================================================================
  function wrapPeerConnection(ctorName) {
    const OrigPC = window[ctorName];
    if (typeof OrigPC !== 'function') return;

    const origGetStats = OrigPC.prototype.getStats;
    if (typeof origGetStats === 'function') {
      OrigPC.prototype.getStats = maskAsNative(async function getStats(...args) {
        const stats = await origGetStats.apply(this, args);
        if (!isWebrtcProtectionActive() || !stats || typeof stats.forEach !== 'function') {
          return stats;
        }
        const cleaned = new Map();
        stats.forEach((report, id) => {
          if (report && report.type === 'local-candidate') {
            const copy = { ...report };
            delete copy.address;
            delete copy.ip;
            delete copy.relatedAddress;
            cleaned.set(id, copy);
          } else {
            cleaned.set(id, report);
          }
        });
        return cleaned;
      }, 'getStats');
    }

    // Scrub private/local LAN host IP candidates from SDP & onicecandidate so local adapter IPs
    // (192.168.x.x, 172.16-31.x.x, 10.x.x.x) never leak to sites like ip.realix.pro!
    const LOCAL_HOST_CAND_RE = /^a=candidate:.*\s(10\.\d+\.\d+\.\d+|172\.(?:1[6-9]|2\d|3[01])\.\d+\.\d+|192\.168\.\d+\.\d+)\s.*\styp\s+host\b/i;
    const origLocalDescDesc = Object.getOwnPropertyDescriptor(OrigPC.prototype, 'localDescription');
    if (origLocalDescDesc && typeof origLocalDescDesc.get === 'function') {
      const origGetLocalDesc = origLocalDescDesc.get;
      try {
        Object.defineProperty(OrigPC.prototype, 'localDescription', {
          get: maskAsNative(function localDescription() {
            const desc = origGetLocalDesc.call(this);
            if (!desc || !desc.sdp || !isWebrtcProtectionActive()) return desc;
            const filtered = desc.sdp
              .split(/\r?\n/)
              .filter((line) => !LOCAL_HOST_CAND_RE.test(line))
              .join('\r\n');
            return { type: desc.type, sdp: filtered };
          }, 'get localDescription'),
          enumerable: true,
          configurable: true
        });
      } catch {
        // Ignore non-configurable
      }
    }

    const WrappedPC = maskAsNative(function RTCPeerConnection(config, constraints) {
      if (isStrictWebrtcActive()) {
        const safeConfig =
          config && typeof config === 'object'
            ? { ...config, iceTransportPolicy: 'relay', iceServers: [] }
            : { iceTransportPolicy: 'relay', iceServers: [] };
        return constraints !== undefined
          ? new OrigPC(safeConfig, constraints)
          : new OrigPC(safeConfig);
      }
      return constraints !== undefined ? new OrigPC(config, constraints) : new OrigPC(config);
    }, ctorName);

    WrappedPC.prototype = OrigPC.prototype;
    if (typeof OrigPC.generateCertificate === 'function') {
      WrappedPC.generateCertificate = OrigPC.generateCertificate;
    }

    try {
      Object.defineProperty(window, ctorName, {
        value: WrappedPC,
        writable: true,
        configurable: true
      });
    } catch {
      // Ignore
    }
  }

  wrapPeerConnection('RTCPeerConnection');
  if (window.webkitRTCPeerConnection && window.webkitRTCPeerConnection !== window.RTCPeerConnection) {
    wrapPeerConnection('webkitRTCPeerConnection');
  }
})();
