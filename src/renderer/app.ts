(function () {
  type AppSettings = import('../shared/types').AppSettings;
  type DashboardState = import('../shared/types').DashboardState;
  type LeakVectorStatus = import('../shared/types').LeakVectorStatus;
  type LocationPreset = import('../shared/types').LocationPreset;
  type LogEntry = import('../shared/types').LogEntry;
  type ManualOverrideConfig = import('../shared/types').ManualOverrideConfig;
  type ProtectionProfile = import('../shared/types').ProtectionProfile;

  function byId<T extends HTMLElement>(id: string): T {
    const el = document.getElementById(id);
    if (!el) throw new Error(`Missing DOM element #${id}`);
    return el as T;
  }

  function renderFlagSvg(code: string | null | undefined): string {
    const cc = (code ?? '').trim().toUpperCase();
    const wrap = (body: string): string =>
      `<svg viewBox="0 0 36 24" xmlns="http://www.w3.org/2000/svg">${body}</svg>`;
    const hStripes = (c1: string, c2: string, c3: string): string =>
      wrap(`<rect width="36" height="8" fill="${c1}"/><rect y="8" width="36" height="8" fill="${c2}"/><rect y="16" width="36" height="8" fill="${c3}"/>`);
    const vStripes = (c1: string, c2: string, c3: string): string =>
      wrap(`<rect width="12" height="24" fill="${c1}"/><rect x="12" width="12" height="24" fill="${c2}"/><rect x="24" width="12" height="24" fill="${c3}"/>`);
    const nordic = (bg: string, cross: string, inner?: string): string =>
      wrap(
        `<rect width="36" height="24" fill="${bg}"/><rect x="10" width="5" height="24" fill="${cross}"/><rect y="9.5" width="36" height="5" fill="${cross}"/>` +
          (inner ? `<rect x="11.2" width="2.6" height="24" fill="${inner}"/><rect y="10.7" width="36" height="2.6" fill="${inner}"/>` : '')
      );

    switch (cc) {
      case 'US':
        return wrap(
          `<rect width="36" height="24" fill="#B22234"/>` +
            `<rect y="2" width="36" height="2" fill="#FFF"/><rect y="6" width="36" height="2" fill="#FFF"/>` +
            `<rect y="10" width="36" height="2" fill="#FFF"/><rect y="14" width="36" height="2" fill="#FFF"/>` +
            `<rect y="18" width="36" height="2" fill="#FFF"/><rect y="22" width="36" height="2" fill="#FFF"/>` +
            `<rect width="15" height="13" fill="#3C3B6E"/>` +
            `<g fill="#FFF"><circle cx="3" cy="3" r="0.8"/><circle cx="7.5" cy="3" r="0.8"/><circle cx="12" cy="3" r="0.8"/>` +
            `<circle cx="5.2" cy="6.5" r="0.8"/><circle cx="9.8" cy="6.5" r="0.8"/>` +
            `<circle cx="3" cy="10" r="0.8"/><circle cx="7.5" cy="10" r="0.8"/><circle cx="12" cy="10" r="0.8"/></g>`
        );
      case 'GB':
      case 'UK':
        return wrap(
          `<rect width="36" height="24" fill="#012169"/>` +
            `<path d="M0 0L36 24M36 0L0 24" stroke="#FFF" stroke-width="4.5"/>` +
            `<path d="M0 0L36 24M36 0L0 24" stroke="#C8102E" stroke-width="2"/>` +
            `<path d="M18 0V24M0 12H36" stroke="#FFF" stroke-width="6.5"/>` +
            `<path d="M18 0V24M0 12H36" stroke="#C8102E" stroke-width="3.6"/>`
        );
      case 'CA':
        return wrap(
          `<rect width="36" height="24" fill="#FFF"/><rect width="9" height="24" fill="#D80621"/><rect x="27" width="9" height="24" fill="#D80621"/>` +
            `<path d="M18 5.5L19.4 9.5L22.5 8.5L21 12L23.5 13L20.5 14.5L21 16.5H18.7V19H17.3V16.5H15L15.5 14.5L12.5 13L15 12L13.5 8.5L16.6 9.5Z" fill="#D80621"/>`
        );
      case 'CH':
        return wrap(`<rect width="36" height="24" fill="#D52B1E"/><rect x="15.5" y="5.5" width="5" height="13" fill="#FFF"/><rect x="11.5" y="9.5" width="13" height="5" fill="#FFF"/>`);
      case 'DE': return hStripes('#111111', '#DD0000', '#FFCE00');
      case 'NL': return hStripes('#AE1C28', '#FFFFFF', '#21468B');
      case 'LU': return hStripes('#EA141D', '#FFFFFF', '#51ADDA');
      case 'AT': return hStripes('#ED2939', '#FFFFFF', '#ED2939');
      case 'HU': return hStripes('#CD2A3E', '#FFFFFF', '#436F4D');
      case 'BG': return hStripes('#FFFFFF', '#00966E', '#D62612');
      case 'RU': return hStripes('#FFFFFF', '#0039A6', '#D52B1E');
      case 'IR': return hStripes('#239F40', '#FFFFFF', '#DA0000');
      case 'FR': return vStripes('#002395', '#FFFFFF', '#ED2939');
      case 'IT': return vStripes('#009246', '#FFFFFF', '#CE2B37');
      case 'IE': return vStripes('#169B62', '#FFFFFF', '#FF883E');
      case 'BE': return vStripes('#111111', '#FAE042', '#ED2939');
      case 'RO': return vStripes('#002B7F', '#FCD116', '#CE1126');
      case 'MX': return vStripes('#006847', '#FFFFFF', '#CE1126');
      case 'SE': return nordic('#006AA7', '#FECC00');
      case 'FI': return nordic('#FFFFFF', '#003580');
      case 'DK': return nordic('#C60C30', '#FFFFFF');
      case 'NO': return nordic('#BA0C2F', '#FFFFFF', '#00205B');
      case 'IS': return nordic('#02529C', '#FFFFFF', '#DC1E35');
      case 'ES': return wrap(`<rect width="36" height="6" fill="#AA151B"/><rect y="6" width="36" height="12" fill="#F1BF00"/><rect y="18" width="36" height="6" fill="#AA151B"/>`);
      case 'PL': return wrap(`<rect width="36" height="12" fill="#FFF"/><rect y="12" width="36" height="12" fill="#DC143C"/>`);
      case 'UA': return wrap(`<rect width="36" height="12" fill="#005BBB"/><rect y="12" width="36" height="12" fill="#FFD500"/>`);
      case 'CZ': return wrap(`<rect width="36" height="12" fill="#FFF"/><rect y="12" width="36" height="12" fill="#D7141A"/><polygon points="0,0 17,12 0,24" fill="#11457E"/>`);
      case 'PT': return wrap(`<rect width="14" height="24" fill="#006600"/><rect x="14" width="22" height="24" fill="#FF0000"/><circle cx="14" cy="12" r="4" fill="#FFCC00"/>`);
      case 'GR': return wrap(`<rect width="36" height="24" fill="#0D5EAF"/><rect y="2.7" width="36" height="2.7" fill="#FFF"/><rect y="8" width="36" height="2.7" fill="#FFF"/><rect y="13.3" width="36" height="2.7" fill="#FFF"/><rect y="18.7" width="36" height="2.7" fill="#FFF"/><rect width="13" height="13.3" fill="#0D5EAF"/><rect x="5.2" width="2.6" height="13.3" fill="#FFF"/><rect y="5.3" width="13" height="2.6" fill="#FFF"/>`);
      case 'TR': return wrap(`<rect width="36" height="24" fill="#E30A17"/><circle cx="14.5" cy="12" r="5.5" fill="#FFF"/><circle cx="16.2" cy="12" r="4.4" fill="#E30A17"/><circle cx="22" cy="12" r="1.9" fill="#FFF"/>`);
      case 'AE': return wrap(`<rect width="9" height="24" fill="#FF0000"/><rect x="9" width="27" height="8" fill="#00732F"/><rect x="9" y="8" width="27" height="8" fill="#FFF"/><rect x="9" y="16" width="27" height="8" fill="#111"/>`);
      case 'IL': return wrap(`<rect width="36" height="24" fill="#FFF"/><rect y="3" width="36" height="2.8" fill="#0038B8"/><rect y="18.2" width="36" height="2.8" fill="#0038B8"/><polygon points="18,7.5 21.8,14.2 14.2,14.2" fill="none" stroke="#0038B8" stroke-width="1.3"/><polygon points="18,16.5 21.8,9.8 14.2,9.8" fill="none" stroke="#0038B8" stroke-width="1.3"/>`);
      case 'JP': return wrap(`<rect width="36" height="24" fill="#FFF"/><circle cx="18" cy="12" r="6.2" fill="#BC002D"/>`);
      case 'KR': return wrap(`<rect width="36" height="24" fill="#FFF"/><circle cx="18" cy="12" r="5.5" fill="#C60C30"/><path d="M12.5 12A5.5 5.5 0 0 0 23.5 12A2.75 2.75 0 0 1 18 12A2.75 2.75 0 0 0 12.5 12Z" fill="#003478"/>`);
      case 'SG': return wrap(`<rect width="36" height="12" fill="#EF3340"/><rect y="12" width="36" height="12" fill="#FFF"/><circle cx="8.5" cy="6" r="3.6" fill="#FFF"/><circle cx="9.8" cy="6" r="3.1" fill="#EF3340"/>`);
      case 'HK': return wrap(`<rect width="36" height="24" fill="#DE2910"/><circle cx="18" cy="12" r="4.8" fill="#FFF"/>`);
      case 'TW': return wrap(`<rect width="36" height="24" fill="#FE0000"/><rect width="18" height="12" fill="#000095"/><circle cx="9" cy="6" r="3.2" fill="#FFF"/>`);
      case 'IN': return wrap(`<rect width="36" height="8" fill="#FF9933"/><rect y="8" width="36" height="8" fill="#FFF"/><rect y="16" width="36" height="8" fill="#138808"/><circle cx="18" cy="12" r="2.7" fill="none" stroke="#000080" stroke-width="1.2"/>`);
      case 'AU':
      case 'NZ':
        return wrap(
          `<rect width="36" height="24" fill="#012169"/>` +
            `<path d="M0 0L16 11M16 0L0 11" stroke="#FFF" stroke-width="2.2"/><path d="M8 0V11M0 5.5H16" stroke="#FFF" stroke-width="3.2"/><path d="M8 0V11M0 5.5H16" stroke="#C8102E" stroke-width="1.7"/>` +
            `<g fill="${cc === 'NZ' ? '#C8102E' : '#FFF'}"><circle cx="27" cy="6" r="1.4"/><circle cx="31" cy="11" r="1.2"/><circle cx="24" cy="12" r="1.2"/><circle cx="27.5" cy="18" r="1.5"/></g>`
        );
      case 'BR': return wrap(`<rect width="36" height="24" fill="#009C3B"/><polygon points="18,3 32,12 18,21 4,12" fill="#FFDF00"/><circle cx="18" cy="12" r="4.6" fill="#002776"/>`);
      case 'AR': return wrap(`<rect width="36" height="8" fill="#74ACDF"/><rect y="8" width="36" height="8" fill="#FFF"/><rect y="16" width="36" height="8" fill="#74ACDF"/><circle cx="18" cy="12" r="2.3" fill="#F6B40E"/>`);
      case 'CL': return wrap(`<rect width="36" height="12" fill="#FFF"/><rect y="12" width="36" height="12" fill="#D52B1E"/><rect width="12" height="12" fill="#0039A6"/><circle cx="6" cy="6" r="2.2" fill="#FFF"/>`);
      case 'ZA': return wrap(`<rect width="36" height="12" fill="#DE3831"/><rect y="12" width="36" height="12" fill="#002395"/><path d="M0 0L15 12L0 24M15 12H36" stroke="#FFF" stroke-width="6" fill="none"/><path d="M0 0L15 12L0 24M15 12H36" stroke="#007A4D" stroke-width="3.8" fill="none"/><polygon points="0,3.5 10.5,12 0,20.5" fill="#111"/>`);
      default:
        return wrap(`<rect width="36" height="24" fill="#1F2430"/><circle cx="18" cy="12" r="7" fill="none" stroke="#6B7280" stroke-width="1.4"/><ellipse cx="18" cy="12" rx="3.4" ry="7" fill="none" stroke="#6B7280" stroke-width="1.2"/><line x1="11" y1="12" x2="25" y2="12" stroke="#6B7280" stroke-width="1.2"/>`);
    }
  }

  const ICON_SHIELD = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>`;
  const ICON_SLIDERS = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="M3.6 9h16.8M3.6 15h16.8M12 3a13.5 13.5 0 0 0 0 18M12 3a13.5 13.5 0 0 1 0 18"/></svg>`;
  const ICON_EDIT = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 20h9"/><path d="M16.5 3.5a2.12 2.12 0 1 1 3 3L7 19l-4 1 1-4L16.5 3.5z"/></svg>`;
  const ICON_TRASH = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/><path d="M10 11v6M14 11v6"/></svg>`;
  const ICON_GRIP = `<svg viewBox="0 0 12 16" fill="currentColor"><circle cx="3.5" cy="3" r="1.2"/><circle cx="8.5" cy="3" r="1.2"/><circle cx="3.5" cy="8" r="1.2"/><circle cx="8.5" cy="8" r="1.2"/><circle cx="3.5" cy="13" r="1.2"/><circle cx="8.5" cy="13" r="1.2"/></svg>`;
  const ICON_UP = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="18 15 12 9 6 15"/></svg>`;
  const ICON_DOWN = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="6 9 12 15 18 9"/></svg>`;

  function profileTheme(p: ProtectionProfile): 'stealth' | 'manual' | 'auto' {
    if (p.mode === 'manual') return 'manual';
    if (p.webrtcStrictMode) return 'stealth';
    return 'auto';
  }

  let currentState: DashboardState | null = null;
  let presetsLoaded = false;
  let toastTimer: number | null = null;
  let editorMode: 'auto' | 'manual' = 'auto';
  let lastFlagCode: string | null | undefined = undefined;
  let lastProfilesSig = '';
  let lastLogSig = '';
  let prevProtectionEnabled: boolean | null = null;
  let showBrowserPolicyNotice = false;
  let policyNoticeEpoch = 0;
  let alertHideTimer: number | null = null;
  let alertFadeTimer: number | null = null;
  let activeAlertKey: string | null = null;
  let alertIsTransient = false;
  let alertRemainingMs = 0;
  let alertTimerStartedAt = 0;
  const dismissedAlertKeys = new Set<string>();
  const ALERT_AUTO_DISMISS_MS = 5000;

  function clearAlertTimers(): void {
    if (alertHideTimer !== null) {
      window.clearTimeout(alertHideTimer);
      alertHideTimer = null;
    }
    if (alertFadeTimer !== null) {
      window.clearTimeout(alertFadeTimer);
      alertFadeTimer = null;
    }
  }

  function dismissActiveAlert(): void {
    clearAlertTimers();
    const strip = byId<HTMLDivElement>('alertStrip');
    if (activeAlertKey) {
      dismissedAlertKeys.add(activeAlertKey);
    }
    if (showBrowserPolicyNotice && activeAlertKey?.startsWith('policy:')) {
      showBrowserPolicyNotice = false;
      if (currentState) {
        localStorage.setItem(`geoshield_policy_notice_${currentState.updateState.currentVersion}`, '1');
      }
    }
    alertIsTransient = false;
    activeAlertKey = null;
    strip.classList.add('notice-leaving');
    alertFadeTimer = window.setTimeout(() => {
      alertFadeTimer = null;
      strip.className = 'notice-bar floating-notice hidden';
    }, 180);
  }

  function scheduleAlertAutoDismiss(delayMs: number): void {
    clearAlertTimers();
    alertRemainingMs = Math.max(400, delayMs);
    alertTimerStartedAt = Date.now();
    alertHideTimer = window.setTimeout(() => {
      alertHideTimer = null;
      dismissActiveAlert();
    }, alertRemainingMs);
  }

  interface ShieldInfo {
    title: string;
    badge: string;
    level: string;
    summary: string;
    details: string;
  }

  const shieldInfoMap = new Map<string, ShieldInfo>();

  function showToast(message: string, durationMs = 2600): void {
    if (!message) return;
    const toast = byId<HTMLDivElement>('toast');
    toast.textContent = message;
    toast.classList.remove('hidden');
    if (toastTimer) window.clearTimeout(toastTimer);
    toastTimer = window.setTimeout(() => toast.classList.add('hidden'), durationMs);
  }

  function setView(view: 'home' | 'settings' | 'profiles'): void {
    byId<HTMLElement>('viewHome').classList.toggle('hidden', view !== 'home');
    byId<HTMLElement>('viewSettings').classList.toggle('hidden', view !== 'settings');
    byId<HTMLElement>('viewProfiles').classList.toggle('hidden', view !== 'profiles');
    if (view !== 'profiles') {
      byId<HTMLDivElement>('profileEditor').classList.add('hidden');
    }
  }

  function setShieldData(cellId: string, baseClass: string, key: string, vector: LeakVectorStatus, enabled: boolean): void {
    const el = byId<HTMLDivElement>(cellId);
    const level = enabled ? vector.status : 'unknown';
    el.className = `shield-cell ${baseClass} level-${level}`;
    const badgeText = !enabled
      ? 'OFF'
      : vector.status === 'protected'
        ? 'PROTECTED'
        : vector.status === 'leak'
          ? 'LEAK'
          : vector.status === 'warning'
            ? 'WARNING'
            : 'CHECKING';
    shieldInfoMap.set(key, {
      title: vector.title,
      badge: badgeText,
      level,
      summary: enabled ? vector.summary : 'Protection turned off',
      details: enabled ? vector.details : 'Turn on Protection to activate this shield automatically.'
    });
  }

  function showShieldPopover(key: string, cell: HTMLElement): void {
    const info = shieldInfoMap.get(key);
    if (!info) return;
    const pop = byId<HTMLDivElement>('shieldPopover');
    byId<HTMLSpanElement>('popoverTitle').textContent = info.title;
    const badge = byId<HTMLSpanElement>('popoverBadge');
    badge.textContent = info.badge;
    badge.className = `popover-badge level-${info.level}`;
    byId<HTMLDivElement>('popoverSummary').textContent = info.summary;
    byId<HTMLDivElement>('popoverDetails').textContent = info.details;

    const anchor = cell.closest('.shield-popover-anchor') as HTMLElement | null;
    if (anchor) {
      const aRect = anchor.getBoundingClientRect();
      const cRect = cell.getBoundingClientRect();
      const centerPct = ((cRect.left + cRect.width / 2 - aRect.left) / aRect.width) * 100;
      byId<HTMLDivElement>('popoverCaret').style.left = `${Math.min(92, Math.max(8, centerPct))}%`;
    }
    pop.classList.remove('hidden');
  }

  function hideShieldPopover(): void {
    byId<HTMLDivElement>('shieldPopover').classList.add('hidden');
  }

  function populateSelect(sel: HTMLSelectElement, presets: LocationPreset[], filter: string, selectedId: string | null): void {
    const q = filter.trim().toLowerCase();
    const list = q
      ? presets.filter(
          (p) =>
            p.label.toLowerCase().includes(q) ||
            p.countryCode.toLowerCase().includes(q) ||
            p.ianaTimezone.toLowerCase().includes(q)
        )
      : presets;
    sel.innerHTML = '';
    for (const p of list) {
      const opt = document.createElement('option');
      opt.value = p.id;
      opt.textContent = p.label;
      if (p.id === selectedId) opt.selected = true;
      sel.appendChild(opt);
    }
  }

  function fillManualInputs(preset: LocationPreset): void {
    byId<HTMLInputElement>('txtManualCity').value = preset.city;
    byId<HTMLInputElement>('txtManualCountryCode').value = preset.countryCode;
    byId<HTMLInputElement>('txtManualLat').value = String(preset.latitude);
    byId<HTMLInputElement>('txtManualLon').value = String(preset.longitude);
    byId<HTMLInputElement>('txtManualTz').value = preset.ianaTimezone;
    byId<HTMLDivElement>('manualFlagMount').innerHTML = renderFlagSvg(preset.countryCode);
  }

  function renderQuickProfiles(state: DashboardState): void {
    const grid = byId<HTMLDivElement>('quickProfilesRow');
    grid.innerHTML = '';

    // Always show only the last 2 profiles on the main screen so layout stays rock-solid
    const all = state.settings.profiles;
    const visible = all.slice(-2);
    grid.classList.toggle('single', visible.length === 1);

    const manageBtn = byId<HTMLButtonElement>('btnManageProfiles');
    manageBtn.textContent = all.length > 2 ? `All (${all.length})` : 'Manage';

    for (const prof of visible) {
      const theme = profileTheme(prof);
      const isActive = state.settings.protectionEnabled && state.settings.activeProfileId === prof.id;

      const card = document.createElement('button');
      card.className = `qp-card theme-${theme}${isActive ? ' active' : ''}`;
      card.title = `One-click activate "${prof.name}"`;

      const left = document.createElement('div');
      left.className = 'qp-left';

      const iconWrap = document.createElement('span');
      iconWrap.className = 'qp-icon';
      iconWrap.innerHTML =
        theme === 'manual'
          ? renderFlagSvg(prof.location.countryCode)
          : theme === 'stealth'
            ? ICON_SHIELD
            : ICON_SLIDERS;

      const text = document.createElement('div');
      text.className = 'qp-text';
      const nameEl = document.createElement('span');
      nameEl.className = 'qp-name';
      nameEl.textContent = prof.name;
      const subEl = document.createElement('span');
      subEl.className = 'qp-sub';
      subEl.textContent =
        theme === 'manual'
          ? `${prof.location.city}, ${prof.location.countryCode}`
          : theme === 'stealth'
            ? 'Strict · Kill Switch'
            : 'Auto · VPN WebRTC';
      text.append(nameEl, subEl);
      left.append(iconWrap, text);

      const dot = document.createElement('span');
      dot.className = 'qp-dot';

      card.append(left, dot);
      card.addEventListener('click', async () => {
        const res = await window.geoShield.runProfile(prof.id);
        showToast(res.message);
      });
      grid.appendChild(card);
    }
  }

  function openProfileEditor(profile?: ProtectionProfile): void {
    const editor = byId<HTMLDivElement>('profileEditor');
    editor.classList.remove('hidden');

    if (profile) {
      byId<HTMLSpanElement>('editorTitle').textContent = 'Edit Profile';
      byId<HTMLInputElement>('hidProfileId').value = profile.id;
      byId<HTMLInputElement>('txtProfName').value = profile.name;
      setEditorMode(profile.mode);
      byId<HTMLSelectElement>('selProfPreset').value = profile.location.presetId ?? '';
      byId<HTMLInputElement>('txtProfCity').value = profile.location.city;
      byId<HTMLInputElement>('txtProfCC').value = profile.location.countryCode;
      byId<HTMLInputElement>('txtProfLat').value = String(profile.location.latitude);
      byId<HTMLInputElement>('txtProfLon').value = String(profile.location.longitude);
      byId<HTMLInputElement>('txtProfTz').value = profile.location.ianaTimezone;
      byId<HTMLDivElement>('profFlagMount').innerHTML = renderFlagSvg(profile.location.countryCode);
      byId<HTMLInputElement>('chkProfKillSwitch').checked = profile.killSwitchEnabled;
      byId<HTMLInputElement>('chkProfStrictRtc').checked = profile.webrtcStrictMode;
      byId<HTMLInputElement>('chkProfIpv6').checked = profile.blockIpv6Leak;
      byId<HTMLInputElement>('chkProfDns').checked = profile.dnsIpProtectionEnabled;
      byId<HTMLInputElement>('chkProfLocation').checked = profile.locationSpoofingEnabled && profile.timezoneSpoofingEnabled;
      byId<HTMLInputElement>('chkProfLocale').checked = profile.localeSyncEnabled;
    } else {
      const def = currentState?.presets[0];
      byId<HTMLSpanElement>('editorTitle').textContent = 'New Profile';
      byId<HTMLInputElement>('hidProfileId').value = '';
      byId<HTMLInputElement>('txtProfName').value = '';
      setEditorMode('auto');
      if (def) {
        byId<HTMLSelectElement>('selProfPreset').value = def.id;
        byId<HTMLInputElement>('txtProfCity').value = def.city;
        byId<HTMLInputElement>('txtProfCC').value = def.countryCode;
        byId<HTMLInputElement>('txtProfLat').value = String(def.latitude);
        byId<HTMLInputElement>('txtProfLon').value = String(def.longitude);
        byId<HTMLInputElement>('txtProfTz').value = def.ianaTimezone;
        byId<HTMLDivElement>('profFlagMount').innerHTML = renderFlagSvg(def.countryCode);
      }
      byId<HTMLInputElement>('chkProfKillSwitch').checked = true;
      byId<HTMLInputElement>('chkProfStrictRtc').checked = true;
      byId<HTMLInputElement>('chkProfIpv6').checked = true;
      byId<HTMLInputElement>('chkProfDns').checked = true;
      byId<HTMLInputElement>('chkProfLocation').checked = true;
      byId<HTMLInputElement>('chkProfLocale').checked = false;
    }
    editor.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
  }

  function setEditorMode(mode: 'auto' | 'manual'): void {
    editorMode = mode;
    byId<HTMLButtonElement>('btnProfModeAuto').classList.toggle('active', mode === 'auto');
    byId<HTMLButtonElement>('btnProfModeManual').classList.toggle('active', mode === 'manual');
    byId<HTMLDivElement>('profManualFields').classList.toggle('hidden', mode === 'auto');
  }

  function collectEditorProfile(): ProtectionProfile | null {
    const name = byId<HTMLInputElement>('txtProfName').value.trim();
    if (!name) {
      showToast('Please enter a profile name.');
      return null;
    }
    const presetId = byId<HTMLSelectElement>('selProfPreset').value || null;
    const preset = currentState?.presets.find((p) => p.id === presetId);
    const cc = byId<HTMLInputElement>('txtProfCC').value.trim().toUpperCase() || 'US';
    const lat = Number.parseFloat(byId<HTMLInputElement>('txtProfLat').value);
    const lon = Number.parseFloat(byId<HTMLInputElement>('txtProfLon').value);
    const locTz = byId<HTMLInputElement>('chkProfLocation').checked;

    return {
      id: byId<HTMLInputElement>('hidProfileId').value.trim(),
      name,
      mode: editorMode,
      location: {
        presetId,
        country: preset?.country ?? cc,
        countryCode: cc,
        city: byId<HTMLInputElement>('txtProfCity').value.trim() || 'Custom',
        latitude: Number.isFinite(lat) ? lat : 0,
        longitude: Number.isFinite(lon) ? lon : 0,
        ianaTimezone: byId<HTMLInputElement>('txtProfTz').value.trim() || 'UTC',
        locale: preset?.locale ?? 'en-US'
      },
      killSwitchEnabled: byId<HTMLInputElement>('chkProfKillSwitch').checked,
      webrtcStrictMode: byId<HTMLInputElement>('chkProfStrictRtc').checked,
      blockIpv6Leak: byId<HTMLInputElement>('chkProfIpv6').checked,
      dnsIpProtectionEnabled: byId<HTMLInputElement>('chkProfDns').checked,
      locationSpoofingEnabled: locTz,
      timezoneSpoofingEnabled: locTz,
      localeSyncEnabled: byId<HTMLInputElement>('chkProfLocale').checked
    };
  }

  let draggingProfileId: string | null = null;

  async function moveProfileByDelta(profileId: string, delta: -1 | 1): Promise<void> {
    if (!currentState) return;
    const ids = currentState.settings.profiles.map((p) => p.id);
    const idx = ids.indexOf(profileId);
    const targetIdx = idx + delta;
    if (idx < 0 || targetIdx < 0 || targetIdx >= ids.length) return;
    const [moved] = ids.splice(idx, 1);
    ids.splice(targetIdx, 0, moved);
    await window.geoShield.reorderProfiles(ids);
  }

  async function reorderByDrop(draggedId: string, targetId: string): Promise<void> {
    if (!currentState || draggedId === targetId) return;
    const ids = currentState.settings.profiles.map((p) => p.id);
    const fromIdx = ids.indexOf(draggedId);
    const toIdx = ids.indexOf(targetId);
    if (fromIdx < 0 || toIdx < 0) return;
    const [moved] = ids.splice(fromIdx, 1);
    ids.splice(toIdx, 0, moved);
    await window.geoShield.reorderProfiles(ids);
  }

  function renderProfilesManager(state: DashboardState): void {
    const list = byId<HTMLDivElement>('profilesList');
    list.innerHTML = '';

    const total = state.settings.profiles.length;
    const homeStartIdx = Math.max(0, total - 2);

    state.settings.profiles.forEach((prof, index) => {
      const theme = profileTheme(prof);
      const isActive = state.settings.protectionEnabled && state.settings.activeProfileId === prof.id;
      const shownOnHome = index >= homeStartIdx;

      const card = document.createElement('div');
      card.className = `profile-card theme-${theme}${isActive ? ' active' : ''}`;
      card.draggable = true;
      card.dataset.profileId = prof.id;

      card.addEventListener('dragstart', (e) => {
        draggingProfileId = prof.id;
        card.classList.add('dragging');
        if (e.dataTransfer) {
          e.dataTransfer.effectAllowed = 'move';
          e.dataTransfer.setData('text/plain', prof.id);
        }
      });
      card.addEventListener('dragend', () => {
        draggingProfileId = null;
        card.classList.remove('dragging');
        for (const el of list.querySelectorAll('.drag-over')) el.classList.remove('drag-over');
      });
      card.addEventListener('dragover', (e) => {
        if (!draggingProfileId || draggingProfileId === prof.id) return;
        e.preventDefault();
        if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
        card.classList.add('drag-over');
      });
      card.addEventListener('dragleave', () => {
        card.classList.remove('drag-over');
      });
      card.addEventListener('drop', (e) => {
        e.preventDefault();
        card.classList.remove('drag-over');
        if (draggingProfileId && draggingProfileId !== prof.id) {
          void reorderByDrop(draggingProfileId, prof.id);
        }
      });

      const top = document.createElement('div');
      top.className = 'profile-card-top';

      const left = document.createElement('div');
      left.className = 'profile-card-left';

      const grip = document.createElement('span');
      grip.className = 'drag-grip';
      grip.title = 'Drag to reorder';
      grip.innerHTML = ICON_GRIP;

      const avatar = document.createElement('div');
      if (theme === 'manual') {
        avatar.className = 'flag-box flag-sm';
        avatar.innerHTML = renderFlagSvg(prof.location.countryCode);
      } else {
        avatar.className = 'profile-avatar';
        avatar.innerHTML = theme === 'stealth' ? ICON_SHIELD : ICON_SLIDERS;
      }

      const copy = document.createElement('div');
      const title = document.createElement('div');
      title.className = 'profile-card-title';
      const titleSpan = document.createElement('span');
      titleSpan.textContent = prof.name;
      title.appendChild(titleSpan);
      if (isActive) {
        const chip = document.createElement('span');
        chip.className = 'active-chip';
        chip.textContent = 'Active';
        title.appendChild(chip);
      }
      if (shownOnHome && total > 2) {
        const homeChip = document.createElement('span');
        homeChip.className = 'home-chip';
        homeChip.textContent = 'Home';
        title.appendChild(homeChip);
      }

      const sub = document.createElement('div');
      sub.className = 'profile-card-sub';
      sub.textContent =
        prof.mode === 'auto'
          ? 'Automatic VPN IP sync'
          : `${prof.location.city}, ${prof.location.countryCode} · ${prof.location.ianaTimezone}`;
      copy.append(title, sub);
      left.append(grip, avatar, copy);

      const controls = document.createElement('div');
      controls.className = 'profile-card-controls';

      if (!isActive) {
        const runBtn = document.createElement('button');
        runBtn.className = `btn ${theme === 'stealth' ? 'btn-violet' : 'btn-primary'} btn-xs`;
        runBtn.textContent = 'Run';
        runBtn.addEventListener('click', async () => {
          const res = await window.geoShield.runProfile(prof.id);
          showToast(res.message);
          setView('home');
        });
        controls.appendChild(runBtn);
      }

      const editBtn = document.createElement('button');
      editBtn.className = 'mini-icon-btn';
      editBtn.title = 'Edit profile';
      editBtn.innerHTML = ICON_EDIT;
      editBtn.addEventListener('click', () => openProfileEditor(prof));

      const delBtn = document.createElement('button');
      delBtn.className = 'mini-icon-btn danger';
      delBtn.title = 'Delete profile';
      delBtn.innerHTML = ICON_TRASH;
      delBtn.disabled = total <= 1;
      delBtn.addEventListener('click', async () => {
        const res = await window.geoShield.deleteProfile(prof.id);
        showToast(res.message);
      });

      controls.append(editBtn, delBtn);
      top.append(left, controls);

      const footer = document.createElement('div');
      footer.className = 'profile-footer-row';

      const tags = document.createElement('div');
      tags.className = 'profile-tags';
      const coloredTags: Array<[string, string]> = [];
      if (prof.webrtcStrictMode) coloredTags.push(['Strict WebRTC', 'tag-violet']);
      if (prof.killSwitchEnabled) coloredTags.push(['Kill Switch', 'tag-amber']);
      if (prof.dnsIpProtectionEnabled) coloredTags.push(['DNS Shield', 'tag-blue']);
      if (prof.blockIpv6Leak) coloredTags.push(['IPv6 Block', 'tag-sky']);
      if (prof.localeSyncEnabled) coloredTags.push(['Locale Sync', 'tag-teal']);

      for (const [label, cls] of coloredTags) {
        const s = document.createElement('span');
        s.className = `mini-tag ${cls}`;
        s.textContent = label;
        tags.appendChild(s);
      }

      const arrows = document.createElement('div');
      arrows.className = 'reorder-arrows';
      const upBtn = document.createElement('button');
      upBtn.className = 'mini-icon-btn';
      upBtn.title = 'Move up';
      upBtn.innerHTML = ICON_UP;
      upBtn.disabled = index === 0;
      upBtn.addEventListener('click', () => void moveProfileByDelta(prof.id, -1));

      const downBtn = document.createElement('button');
      downBtn.className = 'mini-icon-btn';
      downBtn.title = 'Move down';
      downBtn.innerHTML = ICON_DOWN;
      downBtn.disabled = index === total - 1;
      downBtn.addEventListener('click', () => void moveProfileByDelta(prof.id, 1));

      arrows.append(upBtn, downBtn);
      footer.append(tags, arrows);

      card.append(top, footer);
      list.appendChild(card);
    });
  }

  function createLogLine(entry: LogEntry): HTMLDivElement {
    const line = document.createElement('div');
    line.className = `log-line log-sev-${entry.severity}`;
    const time = new Date(entry.timestamp).toLocaleTimeString([], { hour12: false });
    line.textContent = `[${time}] [${entry.category}] ${entry.message}`;
    return line;
  }

  function renderLogs(logs: LogEntry[]): void {
    const drawer = document.querySelector<HTMLDetailsElement>('.log-drawer');
    if (drawer && !drawer.open) return;
    const sig = `${logs.length}:${logs[0]?.id ?? ''}`;
    if (sig === lastLogSig) return;
    lastLogSig = sig;
    const box = byId<HTMLDivElement>('logContainer');
    box.innerHTML = '';
    for (const entry of logs.slice(0, 60)) {
      box.appendChild(createLogLine(entry));
    }
  }

  function renderUpdateUi(state: DashboardState): void {
    const u = state.updateState;
    byId<HTMLSpanElement>('valAppVersion').textContent = `v${u.currentVersion}`;
    byId<HTMLSpanElement>('valUpdateMsg').textContent = u.message;

    const headerPill = byId<HTMLSpanElement>('headerUpdateDot');
    const isAvail = u.status === 'available' || u.status === 'downloading' || u.status === 'installing';
    headerPill.classList.toggle('hidden', !isAvail);
    headerPill.textContent = u.status === 'downloading' ? `${u.downloadProgress}%` : `v${u.latestVersion ?? ''}`;

    const btnCheck = byId<HTMLButtonElement>('btnCheckUpdate');
    const btnInstall = byId<HTMLButtonElement>('btnInstallUpdate');
    const progWrap = byId<HTMLDivElement>('updateProgressWrap');
    const progBar = byId<HTMLDivElement>('updateProgressBar');

    btnCheck.disabled = u.status === 'checking' || u.status === 'downloading' || u.status === 'installing';
    btnInstall.classList.toggle('hidden', u.status !== 'available');
    btnInstall.disabled = u.status === 'downloading' || u.status === 'installing';

    const showProg = u.status === 'downloading' || u.status === 'installing';
    progWrap.classList.toggle('hidden', !showProg);
    progBar.style.width = `${u.downloadProgress}%`;
  }

  function renderState(state: DashboardState): void {
    currentState = state;
    const enabled = state.settings.protectionEnabled;
    const overall = state.leakReport.overall;

    let bodyState = 'state-off';
    if (state.killSwitchEngaged) {
      bodyState = 'state-killswitch';
    } else if (state.isBusy) {
      bodyState = enabled ? 'state-protected' : 'state-off';
    } else if (enabled) {
      bodyState =
        overall === 'leak'
          ? 'state-leak'
          : overall === 'warning'
            ? 'state-warning'
            : 'state-protected';
    }
    document.body.className = bodyState;

    const powerBtn = byId<HTMLButtonElement>('btnMasterPower');
    powerBtn.disabled = state.isBusy;
    powerBtn.setAttribute('aria-pressed', String(enabled));

    const heading = byId<HTMLSpanElement>('statusHeading');
    const subtitle = byId<HTMLDivElement>('statusSubtitle');
    if (state.killSwitchEngaged) {
      heading.textContent = 'Internet Blocked';
      subtitle.textContent = 'Kill Switch active — waiting for VPN to reconnect';
    } else if (state.isBusy) {
      heading.textContent = enabled ? 'Syncing' : 'Restoring';
      subtitle.textContent = enabled
        ? 'Synchronizing timezone, WebRTC & DNS shields...'
        : 'Restoring original Windows configuration...';
    } else if (!enabled) {
      heading.textContent = 'Protection Off';
      subtitle.textContent = 'Click power to enable automatic leak protection';
    } else if (overall === 'leak') {
      heading.textContent = 'Leak Detected';
      subtitle.textContent = 'Hover shields below for details or click Re-check';
    } else if (!state.vpnStatus.connected) {
      heading.textContent = 'Shields Ready';
      subtitle.textContent = 'Local shields active · Connect any VPN for IP privacy';
    } else {
      heading.textContent = 'Protected';
      const activeProf = state.settings.profiles.find((p) => p.id === state.settings.activeProfileId);
      subtitle.textContent = activeProf
        ? `${activeProf.name} active · All leak shields synced`
        : 'Timezone, WebRTC, DNS & Kill Switch armed';
    }

    // Persistent Run-as-Admin controls — ALWAYS stay visible until the app is elevated as Admin
    const needsAdmin = !state.isAdmin;
    byId<HTMLDivElement>('adminStrip').classList.toggle('hidden', !needsAdmin);
    byId<HTMLButtonElement>('headerAdminPill').classList.toggle('hidden', !needsAdmin);
    byId<HTMLButtonElement>('btnSettingsRunAdmin').classList.toggle('hidden', !needsAdmin);

    // Trigger a one-time auto-dismissing notice when browser DNS/WebRTC policies are newly applied
    // or on first run after an app upgrade so open Chromium/Firefox sessions reload cleanly.
    const policyNoticeKey = `geoshield_policy_notice_${state.updateState.currentVersion}`;
    if (enabled && state.isAdmin) {
      const justEnabled = prevProtectionEnabled === false;
      const firstRunOnVersion = !localStorage.getItem(policyNoticeKey);
      if (justEnabled || firstRunOnVersion) {
        if (!showBrowserPolicyNotice) {
          policyNoticeEpoch += 1;
        }
        showBrowserPolicyNotice = true;
      }
    } else if (!enabled) {
      showBrowserPolicyNotice = false;
    }
    prevProtectionEnabled = enabled;

    // Reset VPN-disconnected notice dismissal once a VPN reconnects so a future drop notifies cleanly
    if (state.vpnStatus.connected) {
      dismissedAlertKeys.delete('novpn');
    }

    // Floating Notice / Kill Switch / Update / Browser Policy Strip (zero layout shift + 5s auto-dismiss)
    const alertStrip = byId<HTMLDivElement>('alertStrip');
    const alertText = byId<HTMLSpanElement>('alertText');
    const alertAction = byId<HTMLButtonElement>('btnAlertAction');

    let nextKey: string | null = null;
    let nextClass = 'notice-bar floating-notice';
    let nextText = '';
    let nextBtnLabel: string | null = null;
    let nextTransient = false;

    const updKey = `update:${state.updateState.latestVersion ?? 'latest'}`;
    const polKey = `policy:${state.updateState.currentVersion}:${policyNoticeEpoch}`;

    if (state.killSwitchEngaged) {
      nextKey = 'killswitch';
      nextClass = 'notice-bar floating-notice killswitch';
      nextText = state.killSwitchReason ?? 'VPN dropped — real IP leak blocked';
      nextBtnLabel = 'Unlock';
      nextTransient = false;
    } else if (state.updateState.status === 'available' && !dismissedAlertKeys.has(updKey)) {
      nextKey = updKey;
      nextClass = 'notice-bar floating-notice update-info auto-dismiss';
      nextText = `GeoShield v${state.updateState.latestVersion} available`;
      nextBtnLabel = 'Update Now';
      nextTransient = true;
    } else if (
      state.settings.warnWhenVpnDisconnected &&
      !state.vpnStatus.connected &&
      !dismissedAlertKeys.has('novpn')
    ) {
      nextKey = 'novpn';
      nextClass = 'notice-bar floating-notice auto-dismiss';
      nextText = 'No active VPN tunnel detected';
      nextBtnLabel = null;
      nextTransient = true;
    } else if (showBrowserPolicyNotice && !dismissedAlertKeys.has(polKey)) {
      nextKey = polKey;
      nextClass = 'notice-bar floating-notice update-info auto-dismiss';
      nextText = 'DNS/WebRTC policy updated — reload chrome://policy or restart browser';
      nextBtnLabel = 'Copy & OK';
      nextTransient = true;
    }

    if (nextKey) {
      const keyChanged = nextKey !== activeAlertKey;
      activeAlertKey = nextKey;
      alertIsTransient = nextTransient;
      alertText.textContent = nextText;
      if (nextBtnLabel) {
        alertAction.textContent = nextBtnLabel;
        alertAction.classList.remove('hidden');
      } else {
        alertAction.classList.add('hidden');
      }
      if (keyChanged || alertStrip.classList.contains('hidden')) {
        if (alertFadeTimer !== null) {
          window.clearTimeout(alertFadeTimer);
          alertFadeTimer = null;
        }
        // Reset animation cleanly when switching notices
        alertStrip.className = 'notice-bar floating-notice hidden';
        void alertStrip.offsetWidth;
        alertStrip.className = nextClass;
        if (nextTransient) {
          scheduleAlertAutoDismiss(ALERT_AUTO_DISMISS_MS);
        } else {
          clearAlertTimers();
        }
      }
    } else {
      clearAlertTimers();
      activeAlertKey = null;
      alertIsTransient = false;
      alertStrip.className = 'notice-bar floating-notice hidden';
    }

    // Location & Flag Card (memoize SVG injection to prevent DOM churn)
    const target = state.activeTarget;
    if (target?.countryCode !== lastFlagCode) {
      lastFlagCode = target?.countryCode;
      byId<HTMLDivElement>('flagMount').innerHTML = renderFlagSvg(target?.countryCode);
    }
    byId<HTMLSpanElement>('valCity').textContent = state.killSwitchEngaged
      ? 'Connection Locked'
      : (target?.city ?? 'Detecting...');
    byId<HTMLDivElement>('valCountry').textContent = state.killSwitchEngaged
      ? 'Waiting for VPN tunnel to resume'
      : target
        ? `${target.country}${state.geoIp?.isp ? ` · ${state.geoIp.isp}` : ''}`
        : 'Waiting for GeoIP';

    const modeBadge = byId<HTMLSpanElement>('valModeBadge');
    modeBadge.textContent = state.settings.autoMode ? 'AUTO' : 'MANUAL';
    modeBadge.className = state.settings.autoMode ? 'mode-tag' : 'mode-tag manual';

    byId<HTMLSpanElement>('valPublicIp').textContent = state.killSwitchEngaged
      ? 'Blocked (Safe)'
      : (state.geoIp?.ip ?? 'Offline');
    byId<HTMLSpanElement>('valVpnAdapter').textContent = state.vpnStatus.connected
      ? (state.vpnStatus.adapterName ?? 'Connected')
      : 'Not connected';

    byId<HTMLSpanElement>('valSystemTz').textContent = state.leakReport.systemTimezone;
    const tzInd = byId<HTMLSpanElement>('valTzBadge');
    tzInd.className =
      state.leakReport.timezone.status === 'protected'
        ? 'tz-indicator ok'
        : state.leakReport.timezone.status === 'leak'
          ? 'tz-indicator warn'
          : 'tz-indicator';

    const profSig = `${enabled}:${state.settings.activeProfileId}:${JSON.stringify(state.settings.profiles)}`;
    if (profSig !== lastProfilesSig) {
      lastProfilesSig = profSig;
      renderQuickProfiles(state);
      renderProfilesManager(state);
    }
    renderUpdateUi(state);

    setShieldData('pillWebRtc', 'shield-webrtc', 'webrtc', state.leakReport.webrtc, enabled);
    setShieldData('pillDns', 'shield-dns', 'dns', state.leakReport.dns, enabled);
    setShieldData('pillIpv6', 'shield-ipv6', 'ipv6', state.leakReport.ipv6, enabled);
    setShieldData('pillTz', 'shield-zone', 'timezone', state.leakReport.timezone, enabled);

    const ksStatus: LeakVectorStatus = state.killSwitchEngaged
      ? {
          status: 'leak',
          title: 'VPN Kill Switch',
          summary: 'LOCKED — Internet cut off',
          details: `${state.killSwitchReason ?? 'VPN disconnected'}. Non-VPN internet is blocked via Windows Firewall while waiting for any VPN to reconnect.`
        }
      : state.settings.killSwitchEnabled && enabled
        ? {
            status: 'protected',
            title: 'VPN Kill Switch',
            summary: 'Armed (2s monitor)',
            details: 'Automatically cuts off non-VPN internet via Windows Firewall if your VPN drops or stalls, preventing real IP leaks.'
          }
        : {
            status: 'warning',
            title: 'VPN Kill Switch',
            summary: 'Disabled',
            details: 'Enable Kill Switch in Settings or a Profile to block internet if your VPN disconnects.'
          };
    setShieldData('pillKillSwitch', 'shield-kill', 'killswitch', ksStatus, enabled);

    const privTag = byId<HTMLSpanElement>('settingsPrivBadge');
    privTag.textContent = state.isAdmin ? 'Admin' : 'Standard';
    privTag.className = state.isAdmin ? 'priv-tag' : 'priv-tag warn';

    byId<HTMLInputElement>('chkAutoUpdate').checked = state.settings.autoCheckUpdates;
    byId<HTMLInputElement>('chkKillSwitch').checked = state.settings.killSwitchEnabled;
    byId<HTMLInputElement>('chkAutoMode').checked = state.settings.autoMode;
    byId<HTMLDivElement>('manualPanel').classList.toggle('hidden', state.settings.autoMode);
    byId<HTMLInputElement>('chkWebRtcStrict').checked = state.settings.webrtcStrictMode;
    byId<HTMLInputElement>('chkBlockIpv6').checked = state.settings.blockIpv6Leak;
    byId<HTMLInputElement>('chkLocaleSync').checked = state.settings.localeSyncEnabled;
    byId<HTMLInputElement>('chkBridge').checked = state.settings.localBridgeEnabled;
    byId<HTMLInputElement>('chkStartup').checked = state.settings.startupWithWindows;
    byId<HTMLInputElement>('chkMinTray').checked = state.settings.minimizeToTray;
    byId<HTMLInputElement>('chkRestoreOnExit').checked = state.settings.restoreOnExit;
    byId<HTMLInputElement>('chkWarnVpn').checked = state.settings.warnWhenVpnDisconnected;

    if (!presetsLoaded && state.presets.length > 0) {
      presetsLoaded = true;
      populateSelect(byId<HTMLSelectElement>('selPreset'), state.presets, '', state.settings.manualOverride.presetId);
      populateSelect(byId<HTMLSelectElement>('selProfPreset'), state.presets, '', state.settings.manualOverride.presetId);
      const m = state.settings.manualOverride;
      byId<HTMLInputElement>('txtManualCity').value = m.city;
      byId<HTMLInputElement>('txtManualCountryCode').value = m.countryCode;
      byId<HTMLInputElement>('txtManualLat').value = String(m.latitude);
      byId<HTMLInputElement>('txtManualLon').value = String(m.longitude);
      byId<HTMLInputElement>('txtManualTz').value = m.ianaTimezone;
      byId<HTMLDivElement>('manualFlagMount').innerHTML = renderFlagSvg(m.countryCode);
    }

    renderLogs(state.logs);
  }

  async function updateSetting(partial: Partial<AppSettings>): Promise<void> {
    const res = await window.geoShield.updateSettings(partial);
    if (res.requiresAdmin) showToast('Administrator privileges required.');
  }

  function bindEvents(): void {
    byId<HTMLButtonElement>('btnWinMin').addEventListener('click', () => window.geoShield.minimizeWindow());
    byId<HTMLButtonElement>('btnWinClose').addEventListener('click', () => window.geoShield.closeWindow());
    byId<HTMLButtonElement>('btnOpenSettings').addEventListener('click', () => setView('settings'));
    byId<HTMLButtonElement>('btnBackHome').addEventListener('click', () => setView('home'));
    byId<HTMLButtonElement>('btnOpenProfiles').addEventListener('click', () => setView('profiles'));
    byId<HTMLButtonElement>('btnManageProfiles').addEventListener('click', () => setView('profiles'));
    byId<HTMLButtonElement>('btnProfilesBack').addEventListener('click', () => setView('home'));

    byId<HTMLButtonElement>('headerUpdateDot').addEventListener('click', () => setView('settings'));

    // One-click Copy Public IP
    byId<HTMLButtonElement>('btnCopyIp').addEventListener('click', async () => {
      const ip = currentState?.geoIp?.ip;
      if (!ip) return;
      try {
        await navigator.clipboard.writeText(ip);
        showToast(`Copied ${ip} to clipboard`);
      } catch {
        showToast('Unable to copy IP');
      }
    });

    // Active Shields Inspector — accessible via hover, click/tap, AND keyboard focus
    let pinnedShieldKey: string | null = null;
    const cells = document.querySelectorAll<HTMLElement>('.shield-cell[data-shield]');
    for (const cell of cells) {
      const key = cell.dataset.shield ?? '';
      cell.addEventListener('mouseenter', () => showShieldPopover(key, cell));
      cell.addEventListener('mouseleave', () => {
        if (pinnedShieldKey !== key) hideShieldPopover();
      });
      cell.addEventListener('focus', () => showShieldPopover(key, cell));
      cell.addEventListener('blur', () => {
        if (pinnedShieldKey === key) pinnedShieldKey = null;
        hideShieldPopover();
      });
      cell.addEventListener('click', () => {
        if (pinnedShieldKey === key) {
          pinnedShieldKey = null;
          hideShieldPopover();
        } else {
          pinnedShieldKey = key;
          showShieldPopover(key, cell);
        }
      });
    }

    // Keyboard Escape navigation — closes open editor, popover, or sub-views cleanly
    document.addEventListener('keydown', (e) => {
      if (e.key !== 'Escape') return;
      if (pinnedShieldKey) {
        pinnedShieldKey = null;
        hideShieldPopover();
        return;
      }
      const editor = byId<HTMLDivElement>('profileEditor');
      if (!editor.classList.contains('hidden')) {
        editor.classList.add('hidden');
        return;
      }
      if (!byId<HTMLElement>('viewProfiles').classList.contains('hidden') ||
          !byId<HTMLElement>('viewSettings').classList.contains('hidden')) {
        setView('home');
      }
    });

    byId<HTMLButtonElement>('btnMasterPower').addEventListener('click', async () => {
      if (!currentState || currentState.isBusy) return;
      const res = await window.geoShield.setProtection(!currentState.settings.protectionEnabled);
      showToast(res.message);
    });

    const triggerAdminElevation = async (): Promise<void> => {
      const res = await window.geoShield.relaunchAdmin();
      showToast(res.message);
    };

    byId<HTMLButtonElement>('btnRunAdminBanner').addEventListener('click', triggerAdminElevation);
    byId<HTMLButtonElement>('headerAdminPill').addEventListener('click', triggerAdminElevation);
    byId<HTMLButtonElement>('btnSettingsRunAdmin').addEventListener('click', triggerAdminElevation);

    const alertStripEl = byId<HTMLDivElement>('alertStrip');
    alertStripEl.addEventListener('mouseenter', () => {
      if (!alertIsTransient || alertHideTimer === null) return;
      const elapsed = Date.now() - alertTimerStartedAt;
      alertRemainingMs = Math.max(800, alertRemainingMs - elapsed);
      clearAlertTimers();
    });
    alertStripEl.addEventListener('mouseleave', () => {
      if (!alertIsTransient || !activeAlertKey || alertStripEl.classList.contains('hidden')) return;
      scheduleAlertAutoDismiss(alertRemainingMs);
    });

    byId<HTMLButtonElement>('btnAlertAction').addEventListener('click', async () => {
      if (currentState?.killSwitchEngaged) {
        const res = await window.geoShield.unlockKillSwitch();
        showToast(res.message);
        return;
      }
      if (currentState?.updateState.status === 'available') {
        dismissActiveAlert();
        const res = await window.geoShield.installUpdate();
        showToast(res.message);
        return;
      }
      if (showBrowserPolicyNotice) {
        dismissActiveAlert();
        try {
          await navigator.clipboard.writeText('chrome://policy');
          showToast('Copied chrome://policy — open it & click Reload policies', 3600);
        } catch {
          showToast('Open chrome://policy & click Reload policies (or restart browser)', 3600);
        }
      }
    });

    byId<HTMLButtonElement>('btnQuickRescan').addEventListener('click', async () => {
      const res = await window.geoShield.refreshAll(Boolean(currentState?.settings.protectionEnabled));
      showToast(res.message);
    });

    // Software Update buttons
    byId<HTMLButtonElement>('btnCheckUpdate').addEventListener('click', async () => {
      const res = await window.geoShield.checkUpdates();
      showToast(res.message);
    });

    byId<HTMLButtonElement>('btnInstallUpdate').addEventListener('click', async () => {
      const res = await window.geoShield.installUpdate();
      showToast(res.message);
    });

    byId<HTMLInputElement>('chkAutoUpdate').addEventListener('change', (e) => {
      void updateSetting({ autoCheckUpdates: (e.target as HTMLInputElement).checked });
    });

    // Profiles Editor Events
    byId<HTMLButtonElement>('btnNewProfile').addEventListener('click', () => openProfileEditor());
    byId<HTMLButtonElement>('btnCancelProfile').addEventListener('click', () => {
      byId<HTMLDivElement>('profileEditor').classList.add('hidden');
    });
    byId<HTMLButtonElement>('btnProfModeAuto').addEventListener('click', () => setEditorMode('auto'));
    byId<HTMLButtonElement>('btnProfModeManual').addEventListener('click', () => setEditorMode('manual'));

    byId<HTMLSelectElement>('selProfPreset').addEventListener('change', (e) => {
      const preset = currentState?.presets.find((p) => p.id === (e.target as HTMLSelectElement).value);
      if (preset) {
        byId<HTMLInputElement>('txtProfCity').value = preset.city;
        byId<HTMLInputElement>('txtProfCC').value = preset.countryCode;
        byId<HTMLInputElement>('txtProfLat').value = String(preset.latitude);
        byId<HTMLInputElement>('txtProfLon').value = String(preset.longitude);
        byId<HTMLInputElement>('txtProfTz').value = preset.ianaTimezone;
        byId<HTMLDivElement>('profFlagMount').innerHTML = renderFlagSvg(preset.countryCode);
      }
    });

    byId<HTMLInputElement>('txtProfCC').addEventListener('input', (e) => {
      byId<HTMLDivElement>('profFlagMount').innerHTML = renderFlagSvg((e.target as HTMLInputElement).value);
    });

    byId<HTMLButtonElement>('btnSaveProfile').addEventListener('click', async () => {
      const prof = collectEditorProfile();
      if (!prof) return;
      const res = await window.geoShield.saveProfile(prof);
      showToast(res.message);
      if (res.ok) byId<HTMLDivElement>('profileEditor').classList.add('hidden');
    });

    byId<HTMLButtonElement>('btnSaveRunProfile').addEventListener('click', async () => {
      const prof = collectEditorProfile();
      if (!prof) return;
      const saveRes = await window.geoShield.saveProfile(prof);
      if (!saveRes.ok) {
        showToast(saveRes.message);
        return;
      }
      const fresh = await window.geoShield.getState();
      const saved = fresh.settings.profiles.find((p) => p.name === prof.name);
      byId<HTMLDivElement>('profileEditor').classList.add('hidden');
      if (saved) {
        const runRes = await window.geoShield.runProfile(saved.id);
        showToast(runRes.message);
        setView('home');
      }
    });

    // Settings Toggles
    byId<HTMLInputElement>('chkKillSwitch').addEventListener('change', (e) => {
      void updateSetting({ killSwitchEnabled: (e.target as HTMLInputElement).checked });
    });
    byId<HTMLInputElement>('chkAutoMode').addEventListener('change', (e) => {
      const autoMode = (e.target as HTMLInputElement).checked;
      byId<HTMLDivElement>('manualPanel').classList.toggle('hidden', autoMode);
      void updateSetting({ autoMode });
    });
    byId<HTMLInputElement>('chkWebRtcStrict').addEventListener('change', (e) => {
      void updateSetting({ webrtcStrictMode: (e.target as HTMLInputElement).checked });
    });
    byId<HTMLInputElement>('chkBlockIpv6').addEventListener('change', (e) => {
      void updateSetting({ blockIpv6Leak: (e.target as HTMLInputElement).checked });
    });
    byId<HTMLInputElement>('chkLocaleSync').addEventListener('change', (e) => {
      void updateSetting({ localeSyncEnabled: (e.target as HTMLInputElement).checked });
    });
    byId<HTMLInputElement>('chkBridge').addEventListener('change', (e) => {
      void updateSetting({ localBridgeEnabled: (e.target as HTMLInputElement).checked });
    });
    byId<HTMLInputElement>('chkStartup').addEventListener('change', (e) => {
      void updateSetting({ startupWithWindows: (e.target as HTMLInputElement).checked });
    });
    byId<HTMLInputElement>('chkMinTray').addEventListener('change', (e) => {
      void updateSetting({ minimizeToTray: (e.target as HTMLInputElement).checked });
    });
    byId<HTMLInputElement>('chkRestoreOnExit').addEventListener('change', (e) => {
      void updateSetting({ restoreOnExit: (e.target as HTMLInputElement).checked });
    });
    byId<HTMLInputElement>('chkWarnVpn').addEventListener('change', (e) => {
      void updateSetting({ warnWhenVpnDisconnected: (e.target as HTMLInputElement).checked });
    });

    byId<HTMLInputElement>('txtPresetSearch').addEventListener('input', (e) => {
      if (!currentState) return;
      populateSelect(
        byId<HTMLSelectElement>('selPreset'),
        currentState.presets,
        (e.target as HTMLInputElement).value,
        byId<HTMLSelectElement>('selPreset').value
      );
    });

    byId<HTMLSelectElement>('selPreset').addEventListener('change', (e) => {
      const preset = currentState?.presets.find((p) => p.id === (e.target as HTMLSelectElement).value);
      if (preset) fillManualInputs(preset);
    });

    byId<HTMLInputElement>('txtManualCountryCode').addEventListener('input', (e) => {
      byId<HTMLDivElement>('manualFlagMount').innerHTML = renderFlagSvg((e.target as HTMLInputElement).value);
    });

    byId<HTMLButtonElement>('btnApplyManual').addEventListener('click', async () => {
      const presetId = byId<HTMLSelectElement>('selPreset').value || null;
      const preset = currentState?.presets.find((p) => p.id === presetId);
      const lat = Number.parseFloat(byId<HTMLInputElement>('txtManualLat').value);
      const lon = Number.parseFloat(byId<HTMLInputElement>('txtManualLon').value);
      if (!Number.isFinite(lat) || !Number.isFinite(lon)) {
        showToast('Enter valid coordinates.');
        return;
      }
      const cc = byId<HTMLInputElement>('txtManualCountryCode').value.trim().toUpperCase() || 'US';
      const override: ManualOverrideConfig = {
        presetId,
        country: preset?.country ?? cc,
        countryCode: cc,
        city: byId<HTMLInputElement>('txtManualCity').value.trim() || 'Custom',
        latitude: lat,
        longitude: lon,
        ianaTimezone: byId<HTMLInputElement>('txtManualTz').value.trim() || 'UTC',
        locale: preset?.locale ?? 'en-US'
      };
      const res = await window.geoShield.applyManualOverride(override);
      showToast(res.ok ? `Location set to ${override.city}` : res.message);
      setView('home');
    });

    byId<HTMLButtonElement>('btnOpenCompanion').addEventListener('click', async () => {
      const res = await window.geoShield.openCompanionFolder();
      showToast(res.message);
    });
    byId<HTMLButtonElement>('btnRunLeakTest').addEventListener('click', async () => {
      const res = await window.geoShield.runLeakTest();
      showToast(res.message);
    });
    byId<HTMLButtonElement>('btnRestoreOriginal').addEventListener('click', async () => {
      const res = await window.geoShield.restoreOriginal();
      showToast(res.message);
    });
    byId<HTMLButtonElement>('btnClearLogs').addEventListener('click', async () => {
      lastLogSig = '';
      await window.geoShield.clearLogs();
    });

    const logDrawer = document.querySelector<HTMLDetailsElement>('.log-drawer');
    logDrawer?.addEventListener('toggle', () => {
      if (logDrawer.open && currentState) {
        lastLogSig = '';
        renderLogs(currentState.logs);
      }
    });
    const handleExportDiagnostics = async (): Promise<void> => {
      const btn = byId<HTMLButtonElement>('btnExportDiagnostics');
      if (btn) btn.disabled = true;
      try {
        const res = await window.geoShield.exportLogs();
        showToast(res.message);
      } finally {
        if (btn) btn.disabled = false;
      }
    };
    byId<HTMLButtonElement>('btnExportLogs').addEventListener('click', handleExportDiagnostics);
    byId<HTMLButtonElement>('btnExportDiagnostics')?.addEventListener('click', handleExportDiagnostics);
  }

  async function init(): Promise<void> {
    bindEvents();
    window.geoShield.onStateUpdated((state) => renderState(state));
    window.geoShield.onLogAdded((entry) => {
      const drawer = document.querySelector<HTMLDetailsElement>('.log-drawer');
      if (!drawer || !drawer.open) return;
      const box = byId<HTMLDivElement>('logContainer');
      box.prepend(createLogLine(entry));
      while (box.children.length > 60) box.lastElementChild?.remove();
    });

    const initial = await window.geoShield.getState();
    if (initial) renderState(initial);
  }

  void init();
})();
