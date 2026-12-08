/**
 * GeoShield Tauri v2 Bridge — exposes the exact `window.geoShield` API
 * expected by `app.js`, powered by Tauri v2's native Rust IPC & events.
 */
(function () {
  if (window.geoShield) return;

  function getTauri() {
    const t = window.__TAURI__;
    if (!t || !t.core || !t.event) {
      throw new Error('Tauri runtime not available');
    }
    return t;
  }

  const invoke = (cmd, args) => getTauri().core.invoke(cmd, args || {});

  function subscribeEvent(eventName, callback) {
    let unlistenFn = null;
    let disposed = false;

    getTauri()
      .event.listen(eventName, (event) => {
        if (!disposed && typeof callback === 'function') {
          callback(event.payload);
        }
      })
      .then((unlisten) => {
        if (disposed) {
          unlisten();
        } else {
          unlistenFn = unlisten;
        }
      })
      .catch(() => {
        // Ignore listener errors during teardown
      });

    return function () {
      disposed = true;
      if (typeof unlistenFn === 'function') {
        unlistenFn();
      }
    };
  }

  window.geoShield = {
    getState: () => invoke('get_state'),
    setProtection: (enabled) => invoke('set_protection', { enabled: Boolean(enabled) }),
    refreshAll: (applyProtections = false) =>
      invoke('refresh_all', { applyProtections: Boolean(applyProtections) }),
    runLeakTest: () => invoke('run_leak_test'),
    updateSettings: (partial) => invoke('update_settings', { partial }),
    applyManualOverride: (overrideCfg) => invoke('apply_manual_override', { overrideCfg }),
    runProfile: (profileId) => invoke('run_profile', { profileId }),
    saveProfile: (profile) => invoke('save_profile', { profile }),
    deleteProfile: (profileId) => invoke('delete_profile', { profileId }),
    reorderProfiles: (orderedIds) => invoke('reorder_profiles', { orderedIds }),
    unlockKillSwitch: () => invoke('unlock_kill_switch'),
    checkUpdates: () => invoke('check_updates'),
    installUpdate: () => invoke('install_update'),
    restoreOriginal: () => invoke('restore_original'),
    relaunchAdmin: () => invoke('relaunch_admin'),
    clearLogs: () => invoke('clear_logs'),
    exportLogs: () => invoke('export_logs'),
    openCompanionFolder: () => invoke('open_companion_folder'),
    minimizeWindow: () => {
      invoke('window_minimize').catch(() => {});
    },
    closeWindow: () => {
      invoke('window_close').catch(() => {});
    },
    onStateUpdated: (cb) => subscribeEvent('geoshield:state-updated', cb),
    onLogAdded: (cb) => subscribeEvent('geoshield:log-added', cb)
  };
})();
