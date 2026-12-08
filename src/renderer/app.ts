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

  let currentState: DashboardState | null = null;
  let presetsLoaded = false;
  let toastTimer: number | null = null;
  let editorMode: 'auto' | 'manual' = 'auto';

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

  function setShieldData(cellId: string, key: string, vector: LeakVectorStatus, enabled: boolean): void {
    const el = byId<HTMLDivElement>(cellId);
    const level = enabled ? vector.status : 'unknown';
    el.className = `shield-cell level-${level}`;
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

    // Align caret cleanly above hovered cell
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
    const row = byId<HTMLDivElement>('quickProfilesRow');
    row.innerHTML = '';
    for (const prof of state.settings.profiles) {
      const btn = document.createElement('button');
      const isActive = state.settings.protectionEnabled && state.settings.activeProfileId === prof.id;
      btn.className = `profile-chip${isActive ? ' active' : ''}`;
      btn.title = `One-click run "${prof.name}"`;

      const flag = document.createElement('span');
      flag.className = 'flag-box flag-xs';
      flag.innerHTML = renderFlagSvg(prof.mode === 'manual' ? prof.location.countryCode : state.activeTarget?.countryCode);

      const label = document.createElement('span');
      label.textContent = prof.name;

      btn.append(flag, label);
      btn.addEventListener('click', async () => {
        const res = await window.geoShield.runProfile(prof.id);
        showToast(res.message);
      });
      row.appendChild(btn);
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
      byId<HTMLInputElement>('chkProfLocation').checked = profile.locationSpoofingEnabled;
      byId<HTMLInputElement>('chkProfTimezone').checked = profile.timezoneSpoofingEnabled;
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
      byId<HTMLInputElement>('chkProfStrictRtc').checked = false;
      byId<HTMLInputElement>('chkProfIpv6').checked = true;
      byId<HTMLInputElement>('chkProfDns').checked = true;
      byId<HTMLInputElement>('chkProfLocation').checked = true;
      byId<HTMLInputElement>('chkProfTimezone').checked = true;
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
      locationSpoofingEnabled: byId<HTMLInputElement>('chkProfLocation').checked,
      timezoneSpoofingEnabled: byId<HTMLInputElement>('chkProfTimezone').checked,
      localeSyncEnabled: byId<HTMLInputElement>('chkProfLocale').checked
    };
  }

  function renderProfilesManager(state: DashboardState): void {
    const list = byId<HTMLDivElement>('profilesList');
    list.innerHTML = '';

    for (const prof of state.settings.profiles) {
      const isActive = state.settings.protectionEnabled && state.settings.activeProfileId === prof.id;
      const card = document.createElement('div');
      card.className = `profile-card${isActive ? ' active' : ''}`;

      const top = document.createElement('div');
      top.className = 'profile-card-top';

      const left = document.createElement('div');
      left.className = 'profile-card-left';
      const flag = document.createElement('div');
      flag.className = 'flag-box flag-sm';
      flag.innerHTML = renderFlagSvg(prof.mode === 'manual' ? prof.location.countryCode : null);

      const copy = document.createElement('div');
      const title = document.createElement('div');
      title.className = 'profile-card-title';
      title.textContent = prof.name;
      const sub = document.createElement('div');
      sub.className = 'profile-card-sub';
      sub.textContent =
        prof.mode === 'auto'
          ? 'Auto-sync to active VPN IP'
          : `${prof.location.city}, ${prof.location.countryCode} (${prof.location.ianaTimezone})`;
      copy.append(title, sub);
      left.append(flag, copy);

      const runBtn = document.createElement('button');
      runBtn.className = 'btn btn-solid btn-xs';
      runBtn.textContent = isActive ? 'Active' : 'Run';
      runBtn.addEventListener('click', async () => {
        const res = await window.geoShield.runProfile(prof.id);
        showToast(res.message);
        setView('home');
      });

      top.append(left, runBtn);

      const tags = document.createElement('div');
      tags.className = 'profile-tags';
      const tagList: string[] = [];
      if (prof.killSwitchEnabled) tagList.push('Kill Switch');
      if (prof.webrtcStrictMode) tagList.push('Strict WebRTC');
      if (prof.blockIpv6Leak) tagList.push('IPv6 Block');
      if (prof.dnsIpProtectionEnabled) tagList.push('DNS Shield');
      if (prof.localeSyncEnabled) tagList.push('Locale Sync');
      for (const t of tagList) {
        const s = document.createElement('span');
        s.className = 'mini-tag';
        s.textContent = t;
        tags.appendChild(s);
      }

      const actions = document.createElement('div');
      actions.className = 'profile-actions';
      const editBtn = document.createElement('button');
      editBtn.className = 'btn btn-outline btn-xs';
      editBtn.textContent = 'Edit';
      editBtn.addEventListener('click', () => openProfileEditor(prof));

      const delBtn = document.createElement('button');
      delBtn.className = 'btn btn-danger btn-xs';
      delBtn.textContent = 'Delete';
      delBtn.disabled = state.settings.profiles.length <= 1;
      delBtn.addEventListener('click', async () => {
        const res = await window.geoShield.deleteProfile(prof.id);
        showToast(res.message);
      });

      actions.append(editBtn, delBtn);
      card.append(top, tags, actions);
      list.appendChild(card);
    }
  }

  function createLogLine(entry: LogEntry): HTMLDivElement {
    const line = document.createElement('div');
    line.className = `log-line log-sev-${entry.severity}`;
    const time = new Date(entry.timestamp).toLocaleTimeString([], { hour12: false });
    line.textContent = `[${time}] [${entry.category}] ${entry.message}`;
    return line;
  }

  function renderLogs(logs: LogEntry[]): void {
    const box = byId<HTMLDivElement>('logContainer');
    box.innerHTML = '';
    for (const entry of logs.slice(0, 80)) {
      box.appendChild(createLogLine(entry));
    }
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
      subtitle.textContent = 'Timezone, WebRTC, DNS & Kill Switch armed';
    }

    // Notice / Kill Switch Strip
    const alertStrip = byId<HTMLDivElement>('alertStrip');
    const alertText = byId<HTMLSpanElement>('alertText');
    const alertAction = byId<HTMLButtonElement>('btnAlertAction');
    if (state.killSwitchEngaged) {
      alertStrip.className = 'notice-bar killswitch';
      alertText.textContent = state.killSwitchReason ?? 'VPN dropped — real IP leak blocked';
      alertAction.textContent = 'Unlock';
      alertAction.classList.remove('hidden');
    } else if (!state.isAdmin) {
      alertStrip.className = 'notice-bar';
      alertText.textContent = 'Administrator access required for OS shields';
      alertAction.textContent = 'Run as Admin';
      alertAction.classList.remove('hidden');
    } else if (state.settings.warnWhenVpnDisconnected && !state.vpnStatus.connected) {
      alertStrip.className = 'notice-bar';
      alertText.textContent = 'No active VPN tunnel detected';
      alertAction.classList.add('hidden');
    } else {
      alertStrip.className = 'notice-bar hidden';
    }

    // Location & Flag Card
    const target = state.activeTarget;
    byId<HTMLDivElement>('flagMount').innerHTML = renderFlagSvg(target?.countryCode);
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

    // Quick Profiles & Profiles Manager
    renderQuickProfiles(state);
    renderProfilesManager(state);

    // 5-cell Shield Bar + Custom Hover Popover Data
    setShieldData('pillWebRtc', 'webrtc', state.leakReport.webrtc, enabled);
    setShieldData('pillDns', 'dns', state.leakReport.dns, enabled);
    setShieldData('pillIpv6', 'ipv6', state.leakReport.ipv6, enabled);
    setShieldData('pillTz', 'timezone', state.leakReport.timezone, enabled);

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
    setShieldData('pillKillSwitch', 'killswitch', ksStatus, enabled);

    // Settings controls
    const privTag = byId<HTMLSpanElement>('settingsPrivBadge');
    privTag.textContent = state.isAdmin ? 'Admin' : 'Standard';
    privTag.className = state.isAdmin ? 'priv-tag' : 'priv-tag warn';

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

    // Styled Shield Popover hover handlers
    const cells = document.querySelectorAll<HTMLElement>('.shield-cell[data-shield]');
    for (const cell of cells) {
      const key = cell.dataset.shield ?? '';
      cell.addEventListener('mouseenter', () => showShieldPopover(key, cell));
      cell.addEventListener('mouseleave', () => hideShieldPopover());
    }

    // Master Power Toggle
    byId<HTMLButtonElement>('btnMasterPower').addEventListener('click', async () => {
      if (!currentState || currentState.isBusy) return;
      const res = await window.geoShield.setProtection(!currentState.settings.protectionEnabled);
      showToast(res.message);
    });

    // Alert bar button (Unlock Kill Switch or Elevate Admin)
    byId<HTMLButtonElement>('btnAlertAction').addEventListener('click', async () => {
      if (currentState?.killSwitchEngaged) {
        const res = await window.geoShield.unlockKillSwitch();
        showToast(res.message);
        return;
      }
      const res = await window.geoShield.relaunchAdmin();
      if (!res.ok) showToast(res.message);
    });

    byId<HTMLButtonElement>('btnQuickRescan').addEventListener('click', async () => {
      const res = await window.geoShield.refreshAll(Boolean(currentState?.settings.protectionEnabled));
      showToast(res.message);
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
      await window.geoShield.clearLogs();
    });
    byId<HTMLButtonElement>('btnExportLogs').addEventListener('click', async () => {
      const res = await window.geoShield.exportLogs();
      showToast(res.message);
    });
  }

  async function init(): Promise<void> {
    bindEvents();
    window.geoShield.onStateUpdated((state) => renderState(state));
    window.geoShield.onLogAdded((entry) => {
      const box = byId<HTMLDivElement>('logContainer');
      box.prepend(createLogLine(entry));
      while (box.children.length > 80) box.lastElementChild?.remove();
    });

    const initial = await window.geoShield.getState();
    if (initial) renderState(initial);
  }

  void init();
})();
