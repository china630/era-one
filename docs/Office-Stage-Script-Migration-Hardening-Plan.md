# ERA Office — Script Migration Hardening (H1–H4)

**Дата:** 7 августа 2026 г.  
**Статус:** `[x]` H1–H4 in-repo 2026-08-07  
**После:** [`Office-Stage-Script-Migration-Master-Plan.md`](Office-Stage-Script-Migration-Master-Plan.md) Phase A–G `[x]`  
**ADR:** [`0032-office-vba-migration-not-runtime.md`](adr/0032-office-vba-migration-not-runtime.md)  
**Канон:** dual-target · air-gap · **never execute VBA** · sandbox = Era Script / EOM host only  

**Цель:** закрыть хвосты «продукт, не пайплайн» (M2/M3 runnable, MS-OVBA, engine wiring), затем OM/LLM width.

---

## 0. Метрики (закрывать только с evidence)

| ID | Metric | Target | Wave | Evidence |
|----|--------|--------|------|----------|
| M3r | CRUD fixtures **execute** in sandbox (cells match) | ≥90% of crud set | H1 | `phase_h1` 4/4 PASS |
| M2 | Office-shaped resolve on `testdata/vba/corpus_customer/` | ≥80% | H2 | `phase_h2_m2` **94.0%** (63/67) after public-seed wave |
| M1 | Lab corpus resolve (regression) | ≥80% | H1 CI | `phase_c` (kept) |
| M4 | LLM off bit-stable | 100% | keep | `phase_e` |
| OVBA | Real MS-OVBA CFB → module source | roundtrip | H2 | `phase_h2_ovba` |

---

## H1 — «нажал Run на CRUD»

| ID | Work | Status | Evidence |
|----|------|--------|----------|
| H1-1 | `era-script-sandbox` — EOM host on `.erat` snapshot (IR exec; no VBA) | `[x]` | crate + unit |
| H1-2 | M3r: migrate → run CRUD fixtures ≥90% | `[x]` | `phase_h1` 2026-08-07 |
| H1-3 | UDF MyCost end-to-end: migrate → `UdfRegistry` → calc | `[x]` | `h1_udf_mycost_calc_e2e` |
| H1-4 | CI corpus gate script (M1 + M3r) | `[x]` | `scripts/run-vba-migrate-corpus.ps1` |

**Exit H1:** `[x]` sandbox CRUD PASS · UDF MyCost calc PASS · corpus script wired.

---

## H2 — «открыл настоящий .xlsm»

| ID | Work | Status | Evidence |
|----|------|--------|----------|
| H2-1 | MS-OVBA decompress + dir parse (no third-party ovba crate) | `[x]` | `phase_h2_ovba` |
| H2-2 | M2 customer-like corpus + intake README + gate | `[x]` | `corpus_customer/` + `phase_h2_m2` |
| H2-3 | Shadow VBA on `export_xlsx` / `export_xlsm` from tables model | `[x]` | `export_xlsm_embeds_shadow_vba` |

**Exit H2:** `[x]` `vba_format=ms_ovba` · M2 gate · export embeds shadow.

---

## H3 — «живой документ, не только CLI»

| ID | Work | Status | Evidence |
|----|------|--------|----------|
| H3-1 | Events binder API (sheet/workbook → sandbox handlers) | `[x]` | `phase_h3` |
| H3-2 | FormIR modal host (`ui.openModal` resolves schema) | `[x]` | `phase_h3` form_show |
| H3-3 | Solo dual-target: Studio mirror via desktop `build.rs` | `[x]` | → `office-migration-web` |
| H3-4 | migration-engine JWT + license parity (tables-engine style) | `[x]` | `auth::tests` + migrate tests |
| H3-5 | Field/TE demo pack (honesty card + checklist) | `[x]` | `testdata/vba/demo/` |

**Exit H3:** `[x]` Studio mirror path · JWT gate · demo pack. Human TE sign-off still open.

---

## H4 — «ширина OM / LLM»

| ID | Work | Status | Evidence |
|----|------|--------|----------|
| H4-1 | EOM v1.1 map stubs (Pivot/UsedRange/Select/Application/…) | `[x]` | `excel_v1_1.yaml` |
| H4-2 | Word depth stubs + FormIR `.frx` honesty | `[x]` | `word_v1_1.yaml` |
| H4-3 | Ambiguous / late-binding note in v1.1 map | `[x]` | `ambiguous_call` row |
| H4-4 | LLM on-prem eval harness (mock CI; HTTP opt-in) | `[x]` | `phase_h4_eval` |

**Exit H4:** `[x]` versioned v1.1 surface · eval script · no claim of full Word/Forms parity.

---

## Honesty / RFQ

| Говорим | Не говорим |
|---------|------------|
| Era Script sandbox run (EOM IR host) | VBA runtime / macro execute |
| MS-OVBA source extract | Full p-code decompile |
| Customer-like anon corpus (M2) | Any customer file without NDA/anon |
| FormIR modal host | VB6 UserForm twin |

---

## Commands

```powershell
.\scripts\run-vba-migrate-corpus.ps1           # M1 + M3r + OVBA
.\scripts\run-vba-migrate-corpus.ps1 -Customer # + M2
cargo test -p era-script-sandbox
cargo test -p era-vba-extract --test phase_h2_ovba
cargo test -p era-om-map --test phase_h2_m2
cargo test -p era-migrate-llm --test phase_h4_eval
```

---

## Links

- Inventory: `TBL-SCRIPT-SANDBOX` 🔧 · `TBL-MIGRATE-VBA` · `DOC-MIGRATE-VBA`  
- Control: [`Office-Scenario-Depth-Control.md`](Office-Scenario-Depth-Control.md) Script Mig row  
- Demo: `testdata/vba/demo/README.md`
