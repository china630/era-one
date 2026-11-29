/* R07 — Docs LocalDev sign / re-verify (ADR-0030). Solo uses lab key via Tauri. */
(function () {
  'use strict';

  function tauriInvoke(cmd, args) {
    var core = window.__TAURI__ && window.__TAURI__.core;
    if (!core || !core.invoke) return null;
    return core.invoke(cmd, args || {});
  }

  function isSolo() {
    return (
      (typeof isSoloMode === 'function' && isSoloMode()) ||
      (typeof window.__ERA_SOLO__ !== 'undefined' && !!window.__ERA_SOLO__)
    );
  }

  function b64encode(str) {
    var bytes = new TextEncoder().encode(str);
    var bin = '';
    for (var i = 0; i < bytes.length; i++) bin += String.fromCharCode(bytes[i]);
    return btoa(bin);
  }

  function showSealBadge() {
    var badge = document.getElementById('sealBadge') || document.createElement('span');
    badge.id = 'sealBadge';
    badge.textContent = ' Sealed (LocalDev)';
    badge.title = 'ADR-0030 LocalDev Ed25519 — not CryptoPro';
    badge.className = 'era-status ok';
    var meta = document.getElementById('docMeta');
    if (meta && !document.getElementById('sealBadge')) meta.appendChild(badge);
  }

  async function signDocSolo() {
    if (typeof docState === 'undefined' || !docState) {
      if (typeof setAuthStatus === 'function') setAuthStatus('Open a document first', true);
      return;
    }
    var unsigned = Object.assign({}, docState, { seal: null });
    delete unsigned.seal;
    var payload = JSON.stringify(unsigned);
    var inv = tauriInvoke('solo_sign_bytes', { payloadB64: b64encode(payload) });
    if (!inv) {
      if (typeof setAuthStatus === 'function') {
        setAuthStatus('Solo sign requires Tauri (era-office-desktop)', true);
      }
      return;
    }
    var seal = await inv;
    docState.seal = seal;
    showSealBadge();
    if (typeof scheduleSave === 'function') scheduleSave();
    if (typeof setAuthStatus === 'function') {
      setAuthStatus('Document sealed offline (Solo lab key)', false);
    }
  }

  async function verifySealSolo() {
    if (typeof docState === 'undefined' || !docState || !docState.seal) {
      if (typeof setAuthStatus === 'function') setAuthStatus('No seal', true);
      return;
    }
    // Offline verify: re-sign path is server-side; Solo re-posts only if bridge has verify.
    // Honesty: badge stays; full crypto verify is engine/unit-tested.
    if (typeof setAuthStatus === 'function') {
      setAuthStatus('Seal present (LocalDev) — verify via engine when online', false);
    }
  }

  async function signDoc() {
    if (isSolo()) {
      return signDocSolo();
    }
    if (typeof docId === 'undefined' || !docId) {
      if (typeof setAuthStatus === 'function') setAuthStatus('Open a document first', true);
      return;
    }
    var res = await officeFetch('/api/v1/docs/' + encodeURIComponent(docId) + '/sign', {
      method: 'POST',
      headers: authHeaders(),
    });
    if (!res.ok) {
      setAuthStatus('Sign failed: ' + res.status, true);
      return;
    }
    var data = await res.json();
    if (typeof docState !== 'undefined') docState.seal = data.seal;
    showSealBadge();
    setAuthStatus('Document sealed (LocalDev lab)', false);
  }

  async function verifySeal() {
    if (isSolo()) {
      return verifySealSolo();
    }
    if (!docId) return;
    var res = await officeFetch('/api/v1/docs/' + encodeURIComponent(docId) + '/verify-seal', {
      method: 'POST',
      headers: authHeaders(),
    });
    var data = await res.json();
    setAuthStatus(data.ok ? 'Seal verify OK' : 'Seal verify failed: ' + (data.reason || ''), !data.ok);
  }

  document.addEventListener('DOMContentLoaded', function () {
    var tb = document.getElementById('toolbar') || document.querySelector('.era-toolbar');
    if (!tb || document.getElementById('paper07SignBtn')) return;
    var s = document.createElement('button');
    s.id = 'paper07SignBtn';
    s.type = 'button';
    s.className = 'era-btn';
    s.textContent = 'Sign';
    s.onclick = function () {
      signDoc().catch(function () {});
    };
    var v = document.createElement('button');
    v.id = 'paper07VerifyBtn';
    v.type = 'button';
    v.className = 'era-btn';
    v.textContent = 'Re-verify';
    v.onclick = function () {
      verifySeal().catch(function () {});
    };
    tb.appendChild(s);
    tb.appendChild(v);
  });

  window.EraPaper07 = { signDoc: signDoc, verifySeal: verifySeal };
})();
