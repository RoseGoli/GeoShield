const BRIDGE_URL = 'http://127.0.0.1:47821/api/profile';
const ACCEPT_LANG_RULE_ID = 1001;

const ALL_RESOURCE_TYPES = [
  'main_frame',
  'sub_frame',
  'stylesheet',
  'script',
  'image',
  'font',
  'object',
  'xmlhttprequest',
  'ping',
  'media',
  'websocket',
  'webtransport',
  'other'
];

let lastAppliedWebrtcKey = null;
let lastAppliedAcceptLang = null;

/**
 * Builds a standard RFC 9110 Accept-Language header from a BCP-47 locale tag.
 * Example: "de-DE" -> "de-DE,de;q=0.9", "en-GB" -> "en-GB,en;q=0.9".
 */
function buildAcceptLanguageHeader(locale) {
  if (!locale || typeof locale !== 'string') return null;
  const clean = locale.trim();
  if (!/^[a-zA-Z]{2,3}(?:-[a-zA-Z0-9]{2,8})*$/.test(clean)) return null;
  const base = clean.split('-')[0].toLowerCase();
  if (clean.toLowerCase() === base) {
    return clean;
  }
  return `${clean},${base};q=0.9`;
}

/**
 * Applies or clears browser-level WebRTC IP handling policy (Chromium/Firefox).
 */
async function syncWebrtcPrivacyPolicy(profile, connected) {
  const api = chrome.privacy?.network?.webRTCIPHandlingPolicy;
  if (!api) return;

  const shouldProtect = Boolean(connected && profile?.active && profile?.webrtcProtectionEnabled);
  const targetVal = shouldProtect
    ? profile.webrtcStrictMode
      ? 'disable_non_proxied_udp'
      : 'default_public_interface_only'
    : 'CLEAR';

  if (targetVal === lastAppliedWebrtcKey) return;

  try {
    if (targetVal === 'CLEAR') {
      await api.clear({});
    } else {
      await api.set({ value: targetVal });
    }
    lastAppliedWebrtcKey = targetVal;
  } catch {
    // Enterprise policy from GeoShield desktop may already lock this pref — safe to ignore.
  }
}

/**
 * Aligns HTTP Accept-Language headers with navigator.language via MV3 declarativeNetRequest.
 */
async function syncAcceptLanguageHeader(profile, connected) {
  if (!chrome.declarativeNetRequest?.updateDynamicRules) return;

  const shouldSpoof = Boolean(
    connected && profile?.active && profile?.localeSyncEnabled && profile?.locale
  );
  const headerValue = shouldSpoof ? buildAcceptLanguageHeader(profile.locale) : null;

  if (headerValue === lastAppliedAcceptLang) return;

  try {
    if (!headerValue) {
      await chrome.declarativeNetRequest.updateDynamicRules({
        removeRuleIds: [ACCEPT_LANG_RULE_ID]
      });
    } else {
      await chrome.declarativeNetRequest.updateDynamicRules({
        removeRuleIds: [ACCEPT_LANG_RULE_ID],
        addRules: [
          {
            id: ACCEPT_LANG_RULE_ID,
            priority: 1,
            action: {
              type: 'modifyHeaders',
              requestHeaders: [
                {
                  header: 'Accept-Language',
                  operation: 'set',
                  value: headerValue
                }
              ]
            },
            condition: {
              urlFilter: '*',
              resourceTypes: ALL_RESOURCE_TYPES
            }
          }
        ]
      });
    }
    lastAppliedAcceptLang = headerValue;
  } catch {
    // Graceful degradation to JS-only locale spoofing if DNR is unavailable.
  }
}

function updateBadge(profile, connected) {
  if (!chrome.action?.setBadgeText) return;
  if (connected && profile?.active) {
    const code = (profile.countryCode || 'ON').slice(0, 2).toUpperCase();
    chrome.action.setBadgeText({ text: code });
    chrome.action.setBadgeBackgroundColor({ color: '#10b981' });
  } else if (connected) {
    chrome.action.setBadgeText({ text: '' });
  } else {
    chrome.action.setBadgeText({ text: '!' });
    chrome.action.setBadgeBackgroundColor({ color: '#64748b' });
  }
}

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
    await Promise.all([
      syncWebrtcPrivacyPolicy(profile, true),
      syncAcceptLanguageHeader(profile, true)
    ]);
    updateBadge(profile, true);
  } catch {
    await chrome.storage.local.set({
      bridgeConnected: false,
      lastSync: new Date().toISOString()
    });
    await Promise.all([
      syncWebrtcPrivacyPolicy(null, false),
      syncAcceptLanguageHeader(null, false)
    ]);
    updateBadge(null, false);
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

// Fast resync when switching tabs so VPN changes propagate immediately
if (chrome.tabs?.onActivated) {
  chrome.tabs.onActivated.addListener(() => {
    void syncProfile();
  });
}

chrome.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
  if (msg && msg.type === 'SYNC_NOW') {
    void syncProfile().then(() => sendResponse({ ok: true }));
    return true;
  }
  return false;
});
