# ERA Office — Scenario Depth Waves NX–NC (Donor extras ladder → deep)

**Дата:** 7 августа 2026 г.  
**Статус:** `[x]` executed — Control §4.23–4.28  
**Targets: Browser ✅ · Solo ✅ · Corporate ✅**  
**Зависимость:** H2H canvases (6 donors) · D–M / TA–TF / PA–PF complete  
**Связано:** [`Office-Scenario-Depth-Control.md`](Office-Scenario-Depth-Control.md) · polish DP-* §4.29+

## Цель

Закрыть **donor extras** (`era=none`, Effort ≠ `—`) по Docs / Tables / Presentations полным ladder **без пауз**. Walls (`—`) не трогаем.

| Wave | Filter | Target | Docs | Tables | Pres |
|------|--------|--------|------|--------|------|
| **NX** | none ∧ S/M/L | lite | @mentions · Pageless | WPS cloud sync sheet | — |
| **NY** | none ∧ XL/Epic | lite | Smart chips · WPS PDF toolkit | Named functions · FILTER spill · OO pivot lite | Q&A · Sheets embed · notes co-edit |
| **NZ** | lite ∧ S/M/L | mid | @mentions · Pageless | WPS sync | — |
| **NA** | lite ∧ XL/Epic | mid | chips · PDF toolkit | named fn · spill · pivot | Q&A · embed · notes |
| **NB** | mid ∧ S/M/L | deep | @mentions · Pageless | WPS sync | — |
| **NC** | mid ∧ XL/Epic | deep | chips · PDF toolkit | named fn · spill · pivot | Q&A · embed · notes |

## Честные границы

- **@mentions** — parse `@name` in comments + autocomplete; Solo local / Platform peers.  
- **Pageless** — CSS continuous canvas; print stays paged.  
- **Smart chips** — date/person tokens as marks; export plain.  
- **WPS PDF toolkit** — Save as PDF + honesty (OCR/merge out).  
- **WPS cloud sync** — Drive ACL / Solo FS banner (not WPS cloud).  
- **Named functions** — formula aliases ≠ LAMBDA.  
- **FILTER/UNIQUE/SORT** — scalar/first + `#SPILL` honesty ≠ dynamic arrays.  
- **OO pivot lite** — crosstab deepen ≠ Pivot cache.  
- **Q&A** — static Q&A slide layout; live polls wall-honesty.  
- **Sheets embed** — snapshot paste + stale-link honesty.  
- **Notes co-edit** — notes ops on Pres co-edit path + Solo Class C.

## Dual-target

1. Docs: [`ui/docs/web/wave_nx.js`](../ui/docs/web/wave_nx.js) + menus.  
2. Tables: [`ui/tables/web/wave_nx.js`](../ui/tables/web/wave_nx.js) + [`crates/era-tables-core`](../crates/era-tables-core) (`named_functions`, FILTER/UNIQUE/SORT, `SetNamedFunctions` op). Crosstab **writes cells**; FILTER demo seeds formulas.  
3. Pres: [`ui/presentations/web/wave_nx.js`](../ui/presentations/web/wave_nx.js) + [`crates/era-pres-core`](../crates/era-pres-core) (`new_qa`, `set_embed_snapshot`). Notes banner + set_notes flush.  
4. Solo: assets synced under `apps/era-office-desktop/src-tauri/assets/*-web`.

## Walls (stay none — catalog rows only; not donor-only extras)

Docs: ONLYOFFICE plugins marketplace.  
Tables (7): LAMBDA · PQ · VBA · Solver · external links · Add-ins · track-changes.  
Pres (8): Morph · timeline · SmartArt · OLE · Designer · coach · VBA · Add-ins.  

Donor-only items (QUERY / IMPORTRANGE / Apps Script / Explore AI / Slides AI / WPS AI / Google Morph duplicate) are **not** catalog rows — presence lives in G/O/WPS columns.

## Evidence

- `cargo test -p era-tables-core --lib` (named_functions + FILTER scalar)  
- Canvas extras → deep; walls unchanged  
- Control §4.23–4.28  

## Out of scope

Word/Excel/PPT twin · OCR/merge suite · live Google polls · OT cross-app embed · LAMBDA  
