/**
 * Content script (isolated world) that loads the latest synced GeoShield profile
 * from chrome.storage.local and passes it to inject.js running in the page's MAIN world.
 */
(function () {
  const script = document.createElement('script');
  script.src = chrome.runtime.getURL('inject.js');
  script.async = false;
  (document.head || document.documentElement).appendChild(script);
  script.onload = () => script.remove();

  function pushProfile(profile) {
    if (!profile) return;
    window.postMessage(
      {
        source: 'GEOSHIELD_COMPANION',
        profile
      },
      '*'
    );
  }

  chrome.storage.local.get(['geoShieldProfile', 'bridgeConnected'], (data) => {
    if (data.bridgeConnected && data.geoShieldProfile) {
      pushProfile(data.geoShieldProfile);
    }
  });

  chrome.storage.onChanged.addListener((changes, area) => {
    if (area === 'local' && changes.geoShieldProfile?.newValue) {
      pushProfile(changes.geoShieldProfile.newValue);
    }
  });
})();
