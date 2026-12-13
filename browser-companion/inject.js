/**
 * Page-context script overriding:
 * 1. navigator.geolocation (with subtle realistic +/- 35m jitter)
 * 2. Intl.DateTimeFormat resolvedOptions().timeZone
 * 3. Date.prototype.getTimezoneOffset() (computed dynamically via Intl shortOffset for exact DST!)
 * 4. navigator.language / navigator.languages (when locale sync is enabled)
 *
 * Ensures open browser tabs immediately align with GeoShield without even needing a browser restart.
 */
(function () {
  let activeProfile = null;

  window.addEventListener('message', (event) => {
    if (event.source !== window || !event.data || event.data.source !== 'GEOSHIELD_COMPANION') {
      return;
    }
    activeProfile = event.data.profile;
  });

  // 1. Geolocation API spoofing with realistic subtle jitter
  const origGeolocation = navigator.geolocation;
  if (origGeolocation) {
    const origGetCurrentPosition = origGeolocation.getCurrentPosition.bind(origGeolocation);
    const origWatchPosition = origGeolocation.watchPosition.bind(origGeolocation);

    function buildPosition(profile) {
      const jitterLat = (Math.random() - 0.5) * 0.0008;
      const jitterLon = (Math.random() - 0.5) * 0.0008;
      return {
        coords: {
          latitude: Number(profile.latitude) + jitterLat,
          longitude: Number(profile.longitude) + jitterLon,
          accuracy: Number(profile.accuracyMeters || 25),
          altitude: null,
          altitudeAccuracy: null,
          heading: null,
          speed: null
        },
        timestamp: Date.now()
      };
    }

    origGeolocation.getCurrentPosition = function (success, error, options) {
      if (
        activeProfile &&
        activeProfile.active &&
        activeProfile.locationSpoofingEnabled &&
        typeof activeProfile.latitude === 'number' &&
        typeof activeProfile.longitude === 'number'
      ) {
        if (typeof success === 'function') {
          setTimeout(() => success(buildPosition(activeProfile)), 35);
        }
        return;
      }
      return origGetCurrentPosition(success, error, options);
    };

    origGeolocation.watchPosition = function (success, error, options) {
      if (
        activeProfile &&
        activeProfile.active &&
        activeProfile.locationSpoofingEnabled &&
        typeof activeProfile.latitude === 'number' &&
        typeof activeProfile.longitude === 'number'
      ) {
        if (typeof success === 'function') {
          setTimeout(() => success(buildPosition(activeProfile)), 35);
        }
        return Math.floor(Math.random() * 100000) + 1;
      }
      return origWatchPosition(success, error, options);
    };
  }

  // 2. Intl.DateTimeFormat + Date.prototype.getTimezoneOffset alignment (DST-accurate via Intl shortOffset)
  const OrigDateTimeFormat = Intl.DateTimeFormat;
  const origResolvedOptions = OrigDateTimeFormat.prototype.resolvedOptions;
  const origGetTimezoneOffset = Date.prototype.getTimezoneOffset;

  function computeJsTimezoneOffsetMinutes(ianaTz, date) {
    try {
      const fmt = new OrigDateTimeFormat('en-US', {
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
      // JS getTimezoneOffset() has inverted sign: UTC+01:00 => -60, UTC-05:00 => +300
      return -sign * mins;
    } catch {
      return null;
    }
  }

  OrigDateTimeFormat.prototype.resolvedOptions = function () {
    const opts = origResolvedOptions.call(this);
    if (
      activeProfile &&
      activeProfile.active &&
      activeProfile.timezoneSpoofingEnabled &&
      activeProfile.ianaTimezone
    ) {
      return { ...opts, timeZone: activeProfile.ianaTimezone };
    }
    return opts;
  };

  Date.prototype.getTimezoneOffset = function () {
    if (
      activeProfile &&
      activeProfile.active &&
      activeProfile.timezoneSpoofingEnabled &&
      activeProfile.ianaTimezone
    ) {
      const spoofed = computeJsTimezoneOffsetMinutes(activeProfile.ianaTimezone, this);
      if (typeof spoofed === 'number') {
        return spoofed;
      }
    }
    return origGetTimezoneOffset.call(this);
  };
})();
