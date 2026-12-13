function render() {
  chrome.storage.local.get(['geoShieldProfile', 'bridgeConnected'], (data) => {
    const statusEl = document.getElementById('status');
    const locEl = document.getElementById('loc');
    const coordsEl = document.getElementById('coords');
    const tzEl = document.getElementById('tz');
    const localeEl = document.getElementById('locale');
    const webrtcEl = document.getElementById('webrtc');

    if (!data.bridgeConnected || !data.geoShieldProfile) {
      statusEl.textContent = 'Disconnected';
      statusEl.className = 'err';
      locEl.textContent = 'Start GeoShield app';
      coordsEl.textContent = '—';
      tzEl.textContent = '—';
      localeEl.textContent = '—';
      webrtcEl.textContent = 'Inactive';
      webrtcEl.className = 'val muted';
      return;
    }

    const p = data.geoShieldProfile;
    if (p.active) {
      statusEl.textContent = 'Spoofing Active';
      statusEl.className = 'ok';
    } else {
      statusEl.textContent = 'Connected (Idle)';
      statusEl.className = 'warn';
    }

    locEl.textContent = p.city ? `${p.city}, ${p.countryCode || ''}` : '—';
    coordsEl.textContent =
      p.active && p.locationSpoofingEnabled && typeof p.latitude === 'number' && typeof p.longitude === 'number'
        ? `${p.latitude.toFixed(3)}, ${p.longitude.toFixed(3)}`
        : 'Passthrough';
    tzEl.textContent =
      p.active && p.timezoneSpoofingEnabled && p.ianaTimezone ? p.ianaTimezone : 'System';
    localeEl.textContent =
      p.active && p.localeSyncEnabled && p.locale ? p.locale : 'Browser default';

    if (p.active && p.webrtcProtectionEnabled) {
      webrtcEl.textContent = p.webrtcStrictMode ? 'Strict (Zero-Leak)' : 'Balanced';
      webrtcEl.className = 'val ok';
    } else {
      webrtcEl.textContent = 'Off';
      webrtcEl.className = 'val muted';
    }
  });
}

document.getElementById('btnSync').addEventListener('click', () => {
  chrome.runtime.sendMessage({ type: 'SYNC_NOW' }, () => render());
});

render();
