const BRIDGE_URL = 'http://127.0.0.1:47821/api/profile';

async function syncProfile() {
  try {
    const res = await fetch(BRIDGE_URL, { cache: 'no-store' });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const profile = await res.json();
    await chrome.storage.local.set({
      geoShieldProfile: profile,
      bridgeConnected: true,
      lastSync: new Date().toISOString()
    });
  } catch {
    await chrome.storage.local.set({
      bridgeConnected: false,
      lastSync: new Date().toISOString()
    });
  }
}

chrome.runtime.onInstalled.addListener(() => {
  chrome.alarms.create('geoshield-sync', { periodInMinutes: 0.25 });
  void syncProfile();
});

chrome.runtime.onStartup.addListener(() => {
  chrome.alarms.create('geoshield-sync', { periodInMinutes: 0.25 });
  void syncProfile();
});

chrome.alarms.onAlarm.addListener((alarm) => {
  if (alarm.name === 'geoshield-sync') {
    void syncProfile();
  }
});

chrome.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
  if (msg && msg.type === 'SYNC_NOW') {
    void syncProfile().then(() => sendResponse({ ok: true }));
    return true;
  }
  return false;
});
