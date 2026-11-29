# ERA Office — Paper Wave 02: Unified collaboration canon (Docs / Tables / Pres)

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` executed 2026-08-06 — Master [`Office-Stage-Paper-Master-Plan.md`](Office-Stage-Paper-Master-Plan.md)
**Evidence:** ADR-0028 Accepted · sync_class A/B headers · `era-collab-honesty.js` wired Docs/Tables/Pres  
**Wave ID:** `PAPER-02`  
**Targets: Browser ✅ · Solo 🟡 (document N/A surfaces) · Corporate ✅**  
**Effort:** M–L  
**Depends on:** Docs OpLog + Tables sync_mode exist · Paper-01 ideally in progress or done for Pres parity  
**Unblocks:** consistent TE story · Paper-10 ga narrative  
**Goal contribution:** one mental model for «как у нас co-edit» vs МойОфис/Google claims

---

## 1. Цель

Зафиксировать и внедрить **единый канон коллаборации** suite:

| Product | Today | Canon target (v1) |
|---------|-------|-------------------|
| Documents | OpLog + insert OT lite | **Keep**; name it Class B |
| Tables | Fan-out last-write | **Class A** + optional cell-guard improvements |
| Presentations | none → Paper-01 | **Class A** (same as Tables) |

Publish:

1. Short ADR or Control appendix «Office Collaboration Classes».  
2. Identical honesty strings / headers across products.  
3. Matrix + vs-* docs aligned.  
4. Minimal code polish so banners/API match canon (not a full CRDT rewrite).

**Не цель:** full Yjs/Automerge; Excel shared-workbook; Google-quality OT everywhere.

---

## 2. Collaboration classes (канон)

| Class | Meaning | Products |
|-------|---------|----------|
| **A — Fan-out last-write lab** | Server append / last writer on same atom wins; peers see ops; no merge algebra | Tables, Pres |
| **B — OpLog + insert OT lite** | Concurrent inserts at same point both preserved (Docs); deletes/ranges limited | Documents |
| **C — Single-writer** | Solo local / offline; no peer channel | All Solo SKUs |
| **D — Not available** | Feature absent | (none after Paper-01 for Pres Platform) |

Wire header / hello field (already partially Tables):

- `x-era-*-sync-mode` or JSON hello: `sync_class: "A"|"B"|"C"`  
- Human string RU/EN in UI banner templates from one shared helper (`era-scenario-depth.js` or `office-shell`).

---

## 3. As-is gaps

| Gap | Detail |
|-----|--------|
| Naming | Docs say CRDT in old ADR intent; honesty O-H-1 OpLog; Tables different banner |
| Pres | No class until Paper-01 |
| Matrix | TE readers must hunt three docs |
| Solo | Sometimes implied as «same as browser» |

---

## 4. Work packages

### P02-A — Normative doc

| ID | Task | Paths | AC |
|----|------|-------|-----|
| P02-A1 | Write [`docs/adr/0028-office-collaboration-classes.md`](adr/0028-office-collaboration-classes.md) (Proposed→Accepted) | adr | ADR Accepted |
| P02-A2 | Link from ADR-0026 honesty note + Roadmap § collab | adr/roadmap | |
| P02-A3 | Control §2.1 dual-target + collab classes table | Control | |
| P02-A4 | One-pager in Vision / Acceptance-System pointer | products | |

**ADR must include:** air-gap OK; no phone-home presence SaaS; Solo = Class C; Never claim Excel OT.

### P02-B — API / header alignment

| ID | Task | Paths | AC |
|----|------|-------|-----|
| P02-B1 | Docs-engine hello/headers expose `sync_class=B` | `docs-engine` | test |
| P02-B2 | Tables already has mode → map to `sync_class=A` | `tables-engine` | test |
| P02-B3 | Pres after Paper-01 → `sync_class=A` | `presentations-engine` | test |
| P02-B4 | Shared OpenAPI/comment in proto or engine README | docs | |

### P02-C — UI chrome one language

| ID | Task | Paths | AC |
|----|------|-------|-----|
| P02-C1 | Shared helper `EraCollabHonesty.banner(class)` | `ui/office-shell/web` | used by 3 SPAs |
| P02-C2 | Replace divergent teBanner copy | docs/tables/pres `index.html` / js | string probe |
| P02-C3 | Help → About includes class letter | each About | |
| P02-C4 | Solo About: Class C explicit | Solo | |

### P02-D — Tables soft deepen (optional in this wave if time)

| ID | Task | Paths | AC |
|----|------|-------|-----|
| P02-D1 | Same-cell edit: show «overwritten by peer» toast with user id | `ui/tables` | manual/e2e |
| P02-D2 | Document that multi-cell paste is last-write per cell | vs-Excel | |

**Do not** implement full OT for cells in P02 unless trivial.

### P02-E — Closeout

| ID | Task | AC |
|----|------|-----|
| P02-E1 | Product-Readiness footnote collab classes | |
| P02-E2 | Lab-Demo one row «verify banner class» | |
| P02-E3 | Tech-Eval-Gap: collab honesty closed or narrowed | |
| P02-E4 | Master Paper-02 → executed | |

---

## 5. Exit checklist

- [x] ADR-0028 Accepted  
- [x] Three engines expose sync_class (Pres after Paper-01/R01)  
- [x] Shared UI helper live + Solo sync — `era-collab-honesty.js`  
- [x] vs-Word / vs-Excel / vs-PPT one paragraph each pointing to classes  
- [x] Evidence: unit tests on headers + About Class letters (Rhyg)  

**Remediation hygiene:** 2026-08-06.

---

## 6. Risks

| Risk | Mitigation |
|------|------------|
| Marketing overclaim after tidy banners | ADR + Never Excel OT sentence in every About |
| Pres blocked | Parallelize ADR first |

---

## 7. Handoff

Paper-03 PDF can cite Class C for Solo print; Paper-10 ga checklist references ADR-0028.
## Evidence closeout

Executed 2026-08-06 as part of Paper Master Program. See Master + Office-Paper-GA-Checklist.
