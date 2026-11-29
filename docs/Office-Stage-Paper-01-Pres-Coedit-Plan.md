# ERA Office — Paper Wave 01: Presentations realtime co-edit

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` executed 2026-08-06 — Master [`Office-Stage-Paper-Master-Plan.md`](Office-Stage-Paper-Master-Plan.md)
**Evidence:** `era-pres-core` DeckOp/sync · `ws_deck_coedit` PASS · UI `connectSync` + Solo mirror  
**Wave ID:** `PAPER-01` · Control §4.22 (когда активирован)  
**Targets: Browser ✅ · Solo 🟡 (N/A multi-peer; local single-writer honesty) · Corporate ✅**  
**Effort:** L  
**Depends on:** Pres PA–PF H2H executed · `presentations-engine` put_deck · Tables/Docs WS patterns  
**Unblocks:** Paper-06 (object canvas merge) · Paper-02 (suite collab language for Pres)  
**Goal contribution (B ~90%):** closes largest suite hole — Pres is no longer a single-user island

---

## 1. Цель

Сделать **realtime co-edit для ERA Presentations** на том же классе честности, что Tables AC-T4:

- ≥2 клиентов на одном deck (Drive-bound);
- WebSocket OpLog fan-out;
- presence (user / slide / optional caret);
- **last-write / append-order honesty** на v1 (не PPT OT, не CRDT Morph);
- dual-target: Platform полный; Solo — явный N/A multi-peer + local save.

**Не цель:** animation timeline sync · Morph engine · VBA · Google Live-quality OT.

---

## 2. As-is (2026-08)

| Слой | Путь | Состояние |
|------|------|-----------|
| Model | `crates/era-pres-core` (`ErapDeck`, `ErapSlide`, `TextFrame`, `FrameOp`) | put/get whole deck |
| Engine | `services/platform/presentations-engine` | REST put_deck / get_deck → Drive; **нет WS sync** |
| UI | `ui/presentations/web` + `wave_pa.js` / `wave_ladder.js` | local edit → put |
| Solo | `assets/presentations-web` + bridge | local `.erap`; no peers |
| Honesty | [`ERA-Presentations-vs-PowerPoint.md`](ERA-Presentations-vs-PowerPoint.md) | «Co-edit: Not started» |

**Доноры для паттерна (идеи, не код):** Docs `docs-engine` WS + `ws_coedit`; Tables `tables-engine` WS + `x-era-tables-sync-mode`.

---

## 3. Целевая архитектура

```mermaid
flowchart TB
  subgraph clients [Browser clients]
    UI1[ui/presentations SPA]
    UI2[ui/presentations SPA]
  end
  subgraph eng [presentations-engine]
    WS["/api/v1/presentations/:id/sync WS"]
    OpLog[DeckOpLog append]
    Apply[apply_deck_op + flush Drive debounce]
  end
  UI1 --> WS
  UI2 --> WS
  WS --> OpLog --> Apply
  Apply --> Drive[(ERA Drive PutVersion)]
```

### 3.1 DeckOp (минимальный v1)

Сериализуемый enum (serde `snake_case` tag), зеркало философии `SheetOp` / docs ops:

| Op | Payload | Notes |
|----|---------|-------|
| `set_frame_text` | `slide_id`, `frame` (title\|body\|body2), `text` / rich patch | Prefer reuse `FrameOp` if possible |
| `set_slide_layout` | `slide_id`, `layout` | |
| `set_image` | `slide_id`, `image_url` \| null | |
| `set_notes` | `slide_id`, `notes` | |
| `add_slide` | `index?`, `layout?` | |
| `delete_slide` | `slide_id` | |
| `reorder_slides` | `from`, `to` | |
| `set_hidden` | `slide_id`, `hidden` | |
| `set_deck_meta` | theme / master placeholders subset | debounce |
| `presence` | `user`, `slide_id`, `color?` | ephemeral, not persisted |

**Conflict v1:** same field last-write wins; document in `x-era-pres-sync-mode: fan-out-last-write-lab`.

### 3.2 Persistence

- In-memory OpLog + deck state per deck id (like tables).
- Debounced `put_erap` / PutVersion to Drive (reuse existing put path).
- Reopen: GET deck → clients hydrate; optional `oplog_since` later (not v1 required).

---

## 4. Work packages

### P01-A — Core ops + apply

| ID | Task | Paths | AC |
|----|------|-------|-----|
| P01-A1 | `DeckOp` + `apply_op` in `era-pres-core` or engine crate | `era-pres-core` / `presentations-engine` | unit: add/delete/reorder/set_frame |
| P01-A2 | Idempotent apply; unknown op → error string | same | test |
| P01-A3 | Golden: fixture deck + op sequence → expected JSON slide texts | `testdata/` | golden + `-update` flag |

### P01-B — Engine WS

| ID | Task | Paths | AC |
|----|------|-------|-----|
| P01-B1 | Route `WS /api/v1/presentations/:id/sync` JWT + Drive ACL | `presentations-engine` | unauth 401 |
| P01-B2 | Hello message with `sync_mode` honesty header/body | same | assert string |
| P01-B3 | Fan-out ops to peers; echo policy documented | same | integration test 2 clients |
| P01-B4 | Presence relay | same | test presence |
| P01-B5 | Debounce PutVersion | same | unit/integration |

### P01-C — UI Platform

| ID | Task | Paths | AC |
|----|------|-------|-----|
| P01-C1 | Open deck → connect WS; fallback REST if WS fail + banner | `ui/presentations` | banner text |
| P01-C2 | Local edits → ops (not full put each keystroke; batch text) | `app.js` / new `wave_paper01.js` | |
| P01-C3 | Apply remote ops → re-render filmstrip + active slide | same | |
| P01-C4 | Presence chips (roster + current slide) | chrome | |
| P01-C5 | Conflict/honesty banner (copy Tables tone) | teBanner | |
| P01-C6 | Solo: no WS; status «single-writer local» | Solo path | |

### P01-D — Docs / acceptance

| ID | Task | Paths | AC |
|----|------|-------|-----|
| P01-D1 | vs-PowerPoint: Co-edit row updated | `ERA-Presentations-vs-PowerPoint.md` | |
| P01-D2 | Control §4.22 P01 IDs | Control | |
| P01-D3 | Product-Readiness Pres BE/UI note | Matrix | |
| P01-D4 | Lab-Demo rows Pres co-edit smoke | Solo/Corp Lab-Demo | |
| P01-D5 | Inventory `PRE-COEDIT-*` | Inventory | |
| P01-D6 | Canvas note if needed | presentations-h2h canvas | era stays deep; note «co-edit lab» |

---

## 5. Dual-target rules

1. SSOT UI = `ui/presentations/web` → mirror Solo `assets/presentations-web`.  
2. Solo must **not** fake multi-peer.  
3. Corporate = same Platform WS via tenant.

---

## 6. Tests & evidence

| Evidence | Command / artifact |
|----------|-------------------|
| Unit ops | `cargo test -p era-pres-core` / engine lib |
| WS 2-client | `presentations-engine` test `ws_deck_coedit` (new) |
| UI probe | optional `server_test.go` string for sync_mode |
| Manual | Corp Lab-Demo: 2 browsers same deck |

**Правило:** не ставить `[x]` без зелёного теста или лога.

---

## 7. Honesty / walls

| Claim | Allowed? |
|-------|----------|
| «Co-edit like PowerPoint OT» | ❌ |
| «Fan-out last-write lab» | ✅ |
| Sync animations / Morph | ❌ wall |
| Execute VBA in pptx | ❌ Never |

---

## 8. Exit checklist

- [x] P01-A1…A3 — DeckOp/sync core  
- [x] P01-B1…B5 — WS `/sync` + tests  
- [x] P01-C1…C6 + Solo sync — Class C no WS; presence; REST fallback (R01)  
- [x] P01-D1…D6 — Control §4.22 · Inventory · vs-PPT  
- [x] Master Paper-01 status → executed  
- [x] No regression: put_deck / pptx / ODP still PASS  

**Remediation R01 closeout:** 2026-08-06.

---

## 9. Risks

| Risk | Mitigation |
|------|------------|
| Full-deck put races with ops | Debounce; ops authoritative while WS connected |
| Large text frames flood WS | Debounce 100–300ms; compose locally |
| Solo asset drift | checklist dual-target |

---

## 10. Handoff

Next preferred: **Paper-02** (canon language includes Pres) then **Paper-06** (canvas ops extend `DeckOp`).
## Evidence closeout

Executed 2026-08-06 as part of Paper Master Program. See Master + Office-Paper-GA-Checklist.
