/**
 * Content script (ISOLATED world) that syncs the latest GeoShield profile from
 * chrome.storage.local to inject.js (MAIN world) and maintains a same-tab
 * sessionStorage bootstrap seed so navigations start spoofed at millisecond 0.
 */
(function () {
  const SEED_KEY = '__geoshield_profile_seed_v2';

  function pushProfile(profile, connected) {
    const effective = connected && profile ? profile : null;
    try {
      if (effective && effective.active) {
        sessionStorage.setItem(SEED_KEY, JSON.stringify(effective));
      } else {
        sessionStorage.removeItem(SEED_KEY);
      }
    } catch {
      // sessionStorage may be blocked on sandboxed iframes or data: URLs
    }

    window.postMessage(
      {
        source: 'GEOSHIELD_COMPANION',
        profile: effective
      },
      '*'
    );
  }

  chrome.storage.local.get(['geoShieldProfile', 'bridgeConnected'], (data) => {
    pushProfile(data.geoShieldProfile || null, Boolean(data.bridgeConnected));
  });

  chrome.storage.onChanged.addListener((changes, area) => {
    if (area !== 'local') return;
    if (changes.geoShieldProfile || changes.bridgeConnected) {
      chrome.storage.local.get(['geoShieldProfile', 'bridgeConnected'], (data) => {
        pushProfile(data.geoShieldProfile || null, Boolean(data.bridgeConnected));
      });
    }
  });
})();
