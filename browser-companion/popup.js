function render() {
  chrome.storage.local.get(['geoShieldProfile', 'bridgeConnected'], (data) => {
    const statusEl = document.getElementById('status');
    const locEl = document.getElementById('loc');
    const coordsEl = document.getElementById('coords');
    const tzEl = document.getElementById('tz');

    if (!data.bridgeConnected || !data.geoShieldProfile) {
      statusEl.textContent = 'Disconnected';
      statusEl.className = 'err';
      locEl.textContent = 'Start GeoShield app';
      coordsEl.textContent = '—';
      tzEl.textContent = '—';
      return;
    }

    const p = data.geoShieldProfile;
    statusEl.textContent = p.locationSpoofingEnabled ? 'Spoofing Active' : 'Connected (Idle)';
    statusEl.className = 'ok';
    locEl.textContent = p.city ? `${p.city}, ${p.countryCode}` : '—';
    coordsEl.textContent =
      typeof p.latitude === 'number' && typeof p.longitude === 'number'
        ? `${p.latitude.toFixed(3)}, ${p.longitude.toFixed(3)}`
        : '—';
    tzEl.textContent = p.ianaTimezone || '—';
  });
}

document.getElementById('btnSync').addEventListener('click', () => {
  chrome.runtime.sendMessage({ type: 'SYNC_NOW' }, () => render());
});

render();
