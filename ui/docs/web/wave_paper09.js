/* R09 — Hybrid Save/Open Drive (ADR-0031) + unbound Class C banner. */
(function () {
  'use strict';

  function tauriInvoke(cmd, args) {
    var core = window.__TAURI__ && window.__TAURI__.core;
    if (!core || !core.invoke) {
      return Promise.reject(new Error('Tauri API not available'));
    }
    return core.invoke(cmd, args || {});
  }

  function token() {
    try {
      return localStorage.getItem('era_token') || '';
    } catch (e) {
      return '';
    }
  }

  function showUnboundBanner(reason) {
    var host = document.querySelector('main.era-main') || document.body;
    var b = document.getElementById('paper09Unbound');
    if (!b) {
      b = document.createElement('div');
      b.id = 'paper09Unbound';
      b.className = 'era-banner-warn';
      host.insertBefore(b, host.firstChild);
    }
    b.innerHTML =
      '<strong>Drive unbound (Class C)</strong> — ' +
      (reason || 'no token / no server_url') +
      ' · ADR-0031 hybrid save/open unavailable offline';
  }

  async function saveToDrive() {
    var path = prompt('Local file path to upload to Drive', '');
    if (path == null || !path.trim()) return;
    var tok = token();
    try {
      await tauriInvoke('hybrid_save_to_drive_preflight', { accessToken: tok || null });
      var res = await tauriInvoke('hybrid_save_to_drive', {
        localPath: path.trim(),
        accessToken: tok,
        folderId: null,
      });
      if (typeof setAuthStatus === 'function') {
        setAuthStatus('Saved to Drive: ' + (res.drive_object_id || ''), false);
      }
      var b = document.getElementById('paper09Unbound');
      if (b) b.remove();
    } catch (e) {
      showUnboundBanner(String(e));
      if (typeof setAuthStatus === 'function') setAuthStatus(String(e), true);
    }
  }

  async function openFromDrive() {
    var oid = prompt('Drive object id', '');
    if (oid == null || !oid.trim()) return;
    var dest = prompt('Local destination path', '');
    if (dest == null || !dest.trim()) return;
    var overwrite = false;
    if (typeof EraOfficeShell !== 'undefined' && EraOfficeShell.confirmAction) {
      var ok = await EraOfficeShell.confirmAction({
        title: 'Open from Drive',
        message:
          'Download Drive object to:\n' +
          dest.trim() +
          '\n\nOverwrite if the file already exists? (ADR-0031 — no silent clobber)',
        okLabel: 'Overwrite / Save',
        cancelLabel: 'Cancel',
      });
      if (!ok) return;
      overwrite = true;
    } else {
      if (!confirm('Confirm download (overwrite if exists)?')) return;
      overwrite = true;
    }
    try {
      var res = await tauriInvoke('hybrid_open_from_drive', {
        objectId: oid.trim(),
        destPath: dest.trim(),
        accessToken: token(),
        overwrite: overwrite,
      });
      if (typeof setAuthStatus === 'function') {
        setAuthStatus('Opened from Drive → ' + (res.path || dest), false);
      }
    } catch (e) {
      var msg = String(e);
      if (msg.indexOf('overwrite') >= 0 || msg.indexOf('exists') >= 0) {
        if (confirm('File exists. Confirm overwrite?')) {
          try {
            await tauriInvoke('hybrid_open_from_drive', {
              objectId: oid.trim(),
              destPath: dest.trim(),
              accessToken: token(),
              overwrite: true,
            });
            return;
          } catch (e2) {
            msg = String(e2);
          }
        }
      }
      showUnboundBanner(msg);
      if (typeof setAuthStatus === 'function') setAuthStatus(msg, true);
    }
  }

  function ensureMenu() {
    if (document.querySelector('[data-cmd="file.saveDrive"]')) return;
    var panel = document.querySelector('#menubar .era-menu .era-menu-panel');
    if (!panel) return;
    var sep = document.createElement('div');
    sep.className = 'era-menu-sep';
    sep.setAttribute('role', 'separator');
    var saveD = document.createElement('button');
    saveD.type = 'button';
    saveD.className = 'era-menu-item';
    saveD.setAttribute('data-cmd', 'file.saveDrive');
    saveD.innerHTML = '<span>Save to Drive…</span>';
    var openD = document.createElement('button');
    openD.type = 'button';
    openD.className = 'era-menu-item';
    openD.setAttribute('data-cmd', 'file.openDrive');
    openD.innerHTML = '<span>Open from Drive…</span>';
    panel.appendChild(sep);
    panel.appendChild(saveD);
    panel.appendChild(openD);
  }

  function wireHandlers(handlers) {
    if (!handlers) return;
    handlers['file.saveDrive'] = function () {
      saveToDrive().catch(function () {});
    };
    handlers['file.openDrive'] = function () {
      openFromDrive().catch(function () {});
    };
  }

  document.addEventListener('DOMContentLoaded', function () {
    ensureMenu();
    if (!token() && (typeof isSoloMode === 'function' ? isSoloMode() : window.__ERA_SOLO__)) {
      showUnboundBanner('Solo local — sign in / set server_url for hybrid');
    }
    wireHandlers(window.docsMenuHandlers);
    // Tables/Pres register menubar later — expose for re-wire
    window.EraPaper09 = {
      saveToDrive: saveToDrive,
      openFromDrive: openFromDrive,
      wireHandlers: wireHandlers,
    };
  });

  window.EraPaper09 = {
    saveToDrive: saveToDrive,
    openFromDrive: openFromDrive,
    wireHandlers: wireHandlers,
  };
})();
