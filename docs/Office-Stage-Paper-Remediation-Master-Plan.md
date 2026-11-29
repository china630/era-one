# ERA Office — Paper Program Remediation Master Plan

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` remediation executed 2026-08-06 — in-repo lite/defer squeezed  
**Source plan:** Cursor Paper Remediation Master  
**Parent:** [`Office-Stage-Paper-Master-Plan.md`](Office-Stage-Paper-Master-Plan.md) · [`Office-Paper-GA-Checklist.md`](Office-Paper-GA-Checklist.md)

**Goal:** no in-repo *lite/defer* leftovers for Paper waves (not MS twin, not Field GA).

**Out of scope forever:** VBA/PQ/LAMBDA/Morph/OLE/SmartArt/cloud AI/GPL LO; TE live sign-off; RT-O09; Store EV; CryptoPro production.

**Canon:** dual-target SSOT `ui/*` → Solo `apps/era-office-desktop/src-tauri/assets/*`. Close `[x]` only with evidence.

---

## Phases

| Phase | ID | Status | Notes |
|-------|-----|--------|-------|
| A | R01 Pres UI + Solo Class C | `[x]` | Solo Class C; presence; REST fallback; focused ops; Control §4.22 |
| B | R03 PDF suite | `[x]` | Docs HTML IR + Pres/Tables PDF + Drive save PDF + gov_pdf |
| C | R04 Layout UI + section→PDF | `[x]` | DocOp header/footer/sections; wave_paper04; section→PDF page size |
| D | R06 Full canvas | `[x]` | drag/resize/z/image; WS object smoke; pptx object honesty |
| E | R07 Sign UX + Solo key | `[x]` | Docs sign/verify endpoints; wave_paper07; solo_sign; runbook |
| F | R09 Hybrid E2E | `[x]` | save/open Drive Tauri cmds + map bind |
| G | Hygiene 02/05/08/10 | `[x]` | CI office-gov-corpus; GA checklist refresh |

---

## Evidence log

| Date | Phase | Evidence |
|------|-------|----------|
| 2026-08-06 | Doc created | This file + links from Master / GA checklist |
| 2026-08-06 | R01 | Solo Class C · presence · REST fallback · focused DeckOps · Control §4.22 · Inventory PRE-COEDIT-* · ws tests PASS |
| 2026-08-06 | R03 | `pdf_export` Pres/Tables · engine routes · UI Download PDF · `gov_pdf` · `/export/pdf/drive` |
| 2026-08-06 | R04 | `SetHeaderFooter`/`SetSections` · wave_paper04 · section orient in PDF |
| 2026-08-06 | R06 | wave_paper06 drag/resize/z/image · `ws_add_object_fanout` · pptx object warnings |
| 2026-08-06 | R07 | docs-engine sign/verify-seal · wave_paper07 · solo_sign · runbook |
| 2026-08-06 | R09 | `hybrid_save_to_drive` / `hybrid_open_from_drive` |
| 2026-08-06 | Hyg | CI `office-gov-corpus` · About Class letters · vs-Word/Excel/PPT · wave exit checklists `[x]` |
| 2026-08-06 | Final | in-repo DoD closed; Field TE / RT-O09 / Store / product `ga` remain human-open |

---

## Field residuals (human — remain open)

- TE live sign-off · RT-O09 · Store EV / Partner Center · product `era-office` → `ga` in editions until TE
- Partner CryptoPro / ASAN/SİMA production (runbook only)
- Continuous LocalFs↔Drive sync (post PAPER-09 v1)
