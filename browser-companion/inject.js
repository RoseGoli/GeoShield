/**
 * Page-context script overriding navigator.geolocation with subtle realistic jitter
 * and matching Intl.DateTimeFormat resolvedOptions timezone when GeoShield spoofing is active.
 */
(function () {
  let activeProfile = null;

  window.addEventListener('message', (event) => {
    if (event.source !== window || !event.data || event.data.source !== 'GEOSHIELD_COMPANION') {
      return;
    }
    activeProfile = event.data.profile;
  });

  const origGeolocation = navigator.geolocation;
  if (origGeolocation) {
    const origGetCurrentPosition = origGeolocation.getCurrentPosition.bind(origGeolocation);
    const origWatchPosition = origGeolocation.watchPosition.bind(origGeolocation);

    function buildPosition(profile) {
      // Add tiny +/- 0.0004 degree jitter (~30-45m) to avoid identical static coordinates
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

  // Align Intl.DateTimeFormat timezone if timezone spoofing is enabled
  const OrigDateTimeFormat = Intl.DateTimeFormat;
  const origResolvedOptions = OrigDateTimeFormat.prototype.resolvedOptions;
  OrigDateTimeFormat.prototype.resolvedOptions = function () {
    const opts = origResolvedOptions.call(this);
    if (activeProfile && activeProfile.timezoneSpoofingEnabled && activeProfile.ianaTimezone) {
      return { ...opts, timeZone: activeProfile.ianaTimezone };
    }
    return opts;
  };
})();
