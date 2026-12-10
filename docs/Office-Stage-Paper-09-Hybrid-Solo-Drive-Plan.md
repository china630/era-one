# ERA Office — Paper Wave 09: Hybrid Solo ↔ Drive (ADR + v1 scenario)

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` executed v1 slice 2026-08-06 — Master [`Office-Stage-Paper-Master-Plan.md`](Office-Stage-Paper-Master-Plan.md)
**Evidence:** ADR-0033 · `hybrid.rs` map + Tauri `hybrid_*` commands · air-gap Class C without tenant  
**Wave ID:** `PAPER-09`  
**Targets: Browser 🟡 · Solo ✅ · Corporate 🟡**  
**Effort:** Epic  
**Depends on:** Solo bridge + Drive API · Control §6 historically «вне контура»  
**Unblocks:** suite narrative «один файл — два мира»  
**Goal contribution:** remove structural split that Libre (files) and МойОфис (cloud) each solve differently

---

## 1. Цель

Снять запрет «Hybrid вне контура» через:

1. **ADR** deciding product rules;  
2. **v1 vertical slice:** one happy path;  
3. Honesty for conflicts / offline.

### v1 happy path (binding)

```text
Solo: Open local .erad/.erat/.erap
  → user signed into tenant (optional device login)
  → "Save to ERA Drive…" picks folder
  → PutVersion creates Drive object bound to local path mapping
  → later: Open from Drive in Solo downloads/overrides with confirm
```

**Out of v1:** continuous background sync · CRDT multi-device · auto-merge · Mail attach roundtrip.

---

## 2. As-is

| Side | Behavior |
|------|----------|
| Platform | Drive authoritative; engines bind `drive_object_id` |
| Solo | Local FS; demo caps; no tenant Drive |
| Control §6 | Hybrid Solo↔Drive = explicit out-of-contour epic |

Roadmap mentions offline cache / hybrid separately.

---

## 3. Product decisions (ADR must answer)

| Question | Options | Recommended v1 |
|----------|---------|----------------|
| Source of truth when both exist? | Drive wins / local wins / ask | **Ask on open** |
| Mapping store | local SQLite / json in user config | json map path↔object_id |
| Auth in Solo | device OIDC / PAT | existing shell login if any; else defer Corp-only hybrid |
| Conflict | last Save wins + timestamp banner | |
| Editions | Suite only | yes |

---

## 4. Work packages

### P09-A — ADR + Control

| ID | Task | AC |
|----|------|-----|
| P09-A1 | ADR-0033 Hybrid Solo↔Drive (Accepted; был номер 0031) | decisions table |
| P09-A2 | Control §6: move hybrid from «запрет» to «Paper-09» | |
| P09-A3 | Roadmap § update | |
| P09-A4 | Threat note: air-gap Solo without tenant stays Class C pure local | |

### P09-B — Mapping + API

| ID | Task | Paths | AC |
|----|------|-------|-----|
| P09-B1 | Local map `era-office-hybrid.json` schema | Solo app data dir | |
| P09-B2 | Tauri command `save_to_drive(path, folder_id)` | `era-office-desktop` | |
| P09-B3 | Tauri command `open_from_drive(object_id, path?)` | | |
| P09-B4 | Reuse Platform upload APIs with token | | fail-closed |

### P09-C — UI

| ID | Task | AC |
|----|------|-----|
| P09-C1 | Solo File → Save to Drive… | |
| P09-C2 | Solo File → Open from Drive… | |
| P09-C3 | Conflict dialog | |
| P09-C4 | Banner when unbound local file | |

### P09-D — Tests / demos

| ID | Task | AC |
|----|------|-----|
| P09-D1 | Unit map CRUD | |
| P09-D2 | Integration mock Drive | |
| P09-D3 | Lab-Demo hybrid row | |
| P09-D4 | Corp-Lab optional | |

### P09-E — Closeout

| ID | Task | AC |
|----|------|-----|
| P09-E1 | Matrix Solo hybrid note | |
| P09-E2 | Master executed for **v1 slice** (not infinite sync) | |

---

## 5. Exit checklist (v1)

- [x] ADR-0033 Accepted  
- [x] Save local→Drive works for Docs **or** all three (Docs minimum) — Tauri `hybrid_save_to_drive` + File menu  
- [x] Open Drive→local with confirm — `hybrid_open_from_drive` + conflict dialog  
- [x] Air-gap Solo without login unchanged — Class C unbound banner  
- [x] Control no longer lists hybrid as forbidden forever  
- [x] Evidence log/demo — mock Drive unit test + Remediation Master  

**Remediation closeout:** 2026-08-06 — R09 (continuous sync still out).

---

## 6. Risks

| Risk | Mitigation |
|------|------------|
| Scope → Dropbox | Hard v1 slice only |
| Token storage on disk | OS secure storage |
| User data loss | Confirm dialogs; never silent overwrite |

---

## 7. Handoff

Paper-10 may require hybrid demo optional for suite ga. Continuous sync = future epic after 09.
## Evidence closeout

Executed 2026-08-06 as part of Paper Master Program. See Master + Office-Paper-GA-Checklist.
