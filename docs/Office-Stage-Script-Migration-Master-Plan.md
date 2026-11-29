# ERA Office — Script Migration Master Plan  
## VBA / Office macros → Era Script (hybrid AST + OM + LLM)

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` Phase A–G 2026-08-06 · Hardening H1–H4 → [`Office-Stage-Script-Migration-Hardening-Plan.md`](Office-Stage-Script-Migration-Hardening-Plan.md)  

**ADR:** [`0032-office-vba-migration-not-runtime.md`](adr/0032-office-vba-migration-not-runtime.md)  
**Канон:** dual-target SSOT cores → Solo assets; air-gap; **no VBA execute**  
**Не цель:** VBA twin · COM/ActiveX runtime · JS→VBA полный transpile · cloud phone-home LLM в Corp

---

## 0. Цель и определение «80–90%»

### 0.1 Продуктовая цель

Дать заказчику **Migration Studio / CLI**: открыл `.xlsm` (позже `.docm`) → получил:

- TypeScript (Era Script) модули;
- `era-migrate-manifest.json` (bindings, UDFs, events);
- human report (WARN / TODO / coverage %);
- опционально: **runnable** в sandbox на EOM v1.

### 0.2 Класс макросов (SLA scope)

**In-scope «office-shaped» (на нём меряем 80–90% LOC):**

- модули с `Range` / `Cells` / `Sheets` / `Worksheets` / `ThisWorkbook` / `Workbooks` (active = explicit bind);
- циклы, условия, `Select Case`, базовые типы, `String`/`Math` helpers;
- `MsgBox` / `InputBox` → UI stubs;
- простые `Worksheet_*` / `Workbook_*` events;
- `Public Function` UDF без COM.

**Out-of-scope для % (всегда Diagnostic, не ломают пайплайн):**

- `Declare` Win32, `CreateObject`, ADO/DAO, Outlook/Word App automation from Excel;
- External add-ins, `.xla`, encrypted vbaProject;
- тяжёлые UserForms (v1 = FormIR stub);
- p-code only modules without source (phase-2 decompiler).

### 0.3 Метрики успеха (закрывать только с evidence)

| ID | Metric | Target | Gate |
|----|--------|--------|------|
| M1 | LOC PureLang+OfficeApi → emit without `error` diagnostic | ≥80% on lab corpus | CI |
| M2 | Same on extended corpus (anon customer-like) | ≥80% | release gate |
| M3 | Runnable CRUD macros (set/get range, loop, if) | ≥90% of *crud-* fixtures | CI |
| M4 | Deterministic path (LLM off) bit-stable | 100% | CI golden |
| M5 | LLM path: post-validate parse+typecheck pass or residual WARN | 100% of accepted emits | CI |
| M6 | Zero network in Corporate default job | pass | integration |

**Запрещено** считать успехом «LLM сгенерил похожий код без validate».

---

## 1. Архитектура (end-to-end)

```mermaid
flowchart TB
  subgraph ingest [1 Extract]
    XLSM[".xlsm / .docm"]
    CFB["vbaProject.bin CFB"]
    OOXML["OOXML sheets + formulas"]
    FRM[".frm / .frx"]
    XLSM --> CFB
    XLSM --> OOXML
    CFB --> Bundle[ProjectBundle]
    FRM --> Bundle
    OOXML --> Bundle
  end

  subgraph lower [2 Lower]
    Bundle --> Parse[VBA Parser]
    Parse --> Ast[VbaAst]
    Ast --> Class[Node Classifier]
    Class --> IR[EraIr + Diagnostics]
  end

  subgraph map [3 Map]
    IR --> Pure[PureLang rules]
    IR --> OM[OM Mapper EOM table]
    IR --> Host[HostInterop stubs]
    Pure --> IR2[EraIr resolved]
    OM --> IR2
    Host --> Diag[Diagnostics]
  end

  subgraph ai [4 Optional LLM]
    IR2 --> Gate{Ambiguous / low confidence?}
    Gate -->|no| Emit
    Gate -->|yes Corp/opt-in| LLM[LLM Migration Engine]
    LLM --> Val[Validate parse + EOM allowlist]
    Val --> Emit[TS Emit + Manifest]
  end

  subgraph out [5 Output]
    Emit --> TS[".ts modules"]
    Emit --> Man[era-migrate-manifest.json]
    Emit --> Rep[report.md / JSON]
    Emit --> Sand[Sandbox run optional]
  end
```

### 1.1 Принцип: один core, два host’а

| Host | Extract/AST/Map/Emit | LLM |
|------|----------------------|-----|
| **Solo** | `crates/*` native (позже Wasm) | off default; opt-in cloud **forbidden in air-gap SKU** |
| **Corporate** | same crates in `services/platform/migration-engine` | on-prem only (vLLM/Ollama) |

---

## 2. Канонические артефакты данных

### 2.1 `ProjectBundle` (extractor output)

```json
{
  "source": { "path": "budget.xlsm", "sha256": "...", "kind": "xlsm" },
  "modules": [
    { "name": "Module1", "kind": "std", "source": "Option Explicit\n..." }
  ],
  "document_modules": [
    { "name": "ThisWorkbook", "kind": "workbook" },
    { "name": "Sheet1", "kind": "worksheet", "sheet_name": "Data" }
  ],
  "forms": [ { "name": "frmExport", "form_ir": null, "raw_ref": "..." } ],
  "references": [ { "name": "VBA", "guid": "..." } ],
  "workbook": {
    "sheets": ["Data", "Summary"],
    "udf_formula_hits": ["MY coST", "MyCost"]
  },
  "shadow_vba_blob_b64": null
}
```

### 2.2 `VbaAst` — классификация узлов

Каждый stmt/expr получает `class`:

| class | Meaning |
|-------|---------|
| `pure_lang` | Dim, For, If, Select, operators, VBA string/math |
| `office_api` | Excel/Word OM calls |
| `event` | `Worksheet_Change`, `Workbook_Open`, … |
| `host_interop` | Declare, CreateObject, App.Run external |
| `ambiguous` | Variant late-binding, unclear callee |
| `form_ui` | UserForm / controls |

### 2.3 `EraIr` (язык-независимый)

Примеры узлов (норматив для emit):

| EraIr op | Notes |
|----------|-------|
| `Let { name, ty, init }` | types: number/string/bool/unknown |
| `ForRange { i, from, to, body }` | |
| `If { cond, then, else }` | |
| `Call { callee, args, effectful, async_required }` | |
| `OmGetSheet { name }` / `OmGetRange { sheet, a1 }` | |
| `OmSetValues { range, value }` | value scalar or 2D |
| `OmGetValues { range }` | |
| `UiMsgBox { text, buttons }` | stub→dialog |
| `EventBind { source, event, handler }` | |
| `UdfDecl { name, params, body }` | |
| `Stub { reason, original_span }` | never silent |

### 2.4 Diagnostics (стабильные коды)

| Code | Severity | Example |
|------|----------|---------|
| `E_WIN32_DECLARE` | error | Declare Function |
| `E_CREATE_OBJECT` | error | CreateObject("…") |
| `E_UNSUPPORTED_OM` | error | PivotCaches, etc. |
| `W_APPROX_OM` | warn | `Select`/`Activate` → rebound |
| `W_ASYNC_INJECTED` | info | fn marked async |
| `W_LLM_REWRITTEN` | info | subtree id |
| `I_SHADOW_AVAILABLE` | info | blob preserved |

Severity `error` ⇒ artifact **not Runnable**; emit всё равно (с stubs), если policy `emit_partial=true` (default).

### 2.5 Emit: Era Script TS + manifest

```ts
// generated — do not hand-edit without Migration Studio
import { workbook, ui } from "@era/script";

export async function exportSummary(): Promise<void> {
  const sh = workbook.sheet("Data");
  const vals = await sh.range("A1:B10").getValues();
  // ...
  await ui.msgBox("Done");
}
```

```json
{
  "eom_version": "1.0",
  "source_sha256": "...",
  "modules": [{ "name": "Module1", "path": "Module1.ts" }],
  "udfs": [{ "excel_name": "MyCost", "export": "myCost" }],
  "events": [{ "sheet": "Data", "event": "change", "handler": "onDataChange" }],
  "coverage": { "loc_total": 120, "loc_resolved": 102, "pct": 85.0 },
  "diagnostics": []
}
```

---

## 3. Era Object Model (EOM) v1 — Excel-first

Без EOM mapper не даст 80%. EOM v1 = **минимальный SDK**, на который маппится VBA subset.

### 3.1 Surface (normative)

```text
workbook.sheet(name|index) -> Sheet
sheet.range(a1) -> Range
range.getValues() / setValues(v)
range.getFormulas() / setFormulas(v)   // lite
range.clear()
sheet.name
workbook.sheetNames()
ui.msgBox(text, opts?)
ui.inputBox(prompt) -> string | null
app.suspendCalc(fn) / app.suspendScreen(fn)  // may no-op
sheet.on("change"|"selectionChange", handler)
workbook.on("open"|"beforeClose", handler)
registerUdf(name, fn)
```

### 3.2 VBA → EOM map table (data-driven)

Хранить в `crates/era-om-map/maps/excel_v1.yaml` (пример строк):

| VBA pattern | EOM | fidelity |
|-------------|-----|----------|
| `Sheets("X").Range("A1").Value = v` | `sheet("X").range("A1").setValues(v)` | exact |
| `Range("A1").Value` (implicit ActiveSheet) | bind `sheet(__active__).…` + `W_APPROX_OM` | approx |
| `Cells(r,c)` | `range` via A1 convert | exact |
| `UsedRange` | `sheet.usedRange()` (impl later) or stub | stub until core exists |
| `Select` / `Activate` / `Selection` | rewrite to explicit range last-bound | approx |
| `Application.ScreenUpdating = False` | `app.suspendScreen` or no-op | approx |
| `MsgBox` | `ui.msgBox` | exact stub |
| `PivotTables`… | stub `E_UNSUPPORTED_OM` | error |

Расширение EOM только через version bump + golden.

### 3.3 Collab honesty

Не маппить «ActiveSheet» как глобальный singleton в multi-peer без bind. Manifest фиксирует `default_sheet` на миграции; runtime использует explicit ids.

---

## 4. Слои пайплайна (WP)

### Phase A — Extract + Corpus + Diagnostics-only  
**Цель:** измерить реальный % host_interop до обещаний.  
**Статус:** `[x]` 2026-08-06

| ID | Task | Paths | AC |
|----|------|-------|-----|
| A1 | Crate `era-vba-extract`: ZIP xlsm → locate `vbaProject.bin` | `crates/era-vba-extract` | `[x]` |
| A2 | CFB parse → module source texts (ERA lab CFB `/VBA_SRC/*`) | same | `[x]` golden `testdata/vba/extract/lab_crud.golden.json` |
| A3 | List sheets + scan formulas for UDF-like names | same | `[x]` |
| A4 | CLI `era-vba-migrate extract` → ProjectBundle JSON | `crates/era-vba-migrate` | `[x]` |
| A5 | Lab corpus ≥15 synthetic macros | `testdata/vba/corpus/` (16 `.bas`) | `[x]` |
| A6 | Report classifier counts (no emit yet) | CLI stderr + test | `[x]` lab: host_interop ≈2.8% · office_shaped ≈85% |

**Honesty:** Phase A reads **ERA lab CFB** (`/ERA_LAB` + `/VBA_SRC/*`) and `.bas`. **H2:** MS-OVBA dir+module decompress → `vba_format=ms_ovba` (p-code-only still unsupported; no third-party `ovba` crate).

**Exit A:** `[x]` corpus + extract green; known % Win32 in lab.  
**Evidence:** `cargo test -p era-vba-extract` · `.\scripts\run-vba-migrate-corpus.ps1`

### Phase B — Parser + PureLang → EraIr → TS  
**Цель:** 100% bit-stable на pure fixtures.  
**Статус:** `[x]` 2026-08-06

| ID | Task | AC |
|----|------|-----|
| B1 | `era-vba-ast` hand-written recursive descent (PureLang) | `[x]` + fuzz smoke |
| B2 | Lower PureLang → EraIr | `[x]` |
| B3 | `era-migrate-emit` TS pretty print | `[x]` goldens in `testdata/vba/emit/` |
| B4 | `ERA_UPDATE_GOLDEN=1` discipline | `[x]` |

**Goldens:** `04_select_case.golden.ts` · `12_string_math.golden.ts` · `pure_sumto.golden.ts`  
**CLI:** `era-vba-migrate transpile path.bas`  

**Exit B:** `[x]` `For/If/Dim/math/string` golden PASS.  
**Evidence:** `cargo test -p era-vba-ast -p era-migrate-emit`

### Phase C — OM Mapper EOM v1  
**Цель:** M3 runnable CRUD ≥90% fixtures; M1 ≥80% lab LOC.

| ID | Task | AC | Status |
|----|------|-----|--------|
| C1 | `era-om-map` + `excel_v1.yaml` | table loaded | `[x]` |
| C2 | Rewrite office_api → EraIr OM ops | golden | `[x]` |
| C3 | Implicit ActiveSheet → approx + WARN | | `[x]` |
| C4 | Async rule: effectful chain ⇒ async fn + await | golden | `[x]` |
| C5 | Stub host_interop with codes | never panic | `[x]` |
| C6 | Coverage counters in manifest | M1 measurable | `[x]` |
| C7 | Minimal `@era/script` types (`.d.ts`) for emit | | `[x]` |

**Crates:** `era-om-map` · `era-script-sdk/era-script.d.ts` · CLI `transpile` → `lower_module_eom`  
**Goldens:** `01_crud_loop.eom.golden.ts` · `05_msgbox.eom.golden.ts` · `11_activesheet.eom.golden.ts`  

**Exit C:** `[x]` M1 lab office-shaped **94.9%** (37/39) · M3 CRUD fixtures **4/4** ≥90% resolve + async · CreateObject → `E_CREATE_OBJECT` (no panic).  
**Evidence:** `cargo test -p era-om-map --test phase_c` — PASS 2026-08-06.  
**Deferred to D/F:** Worksheet_Change event binder (50% on `07_`), Form.Show (`14_` 0%) — out of EOM v1 CRUD scope.

### Phase D — Events + UDF  
| ID | Task | AC | Status |
|----|------|-----|--------|
| D1 | Event binder emit `sheet.on` / `workbook.on` | golden | `[x]` |
| D2 | UDF decl → `registerUdf` | golden | `[x]` |
| D3 | Hook registry in `era-tables-core` calc (feature-flag) | unit | `[x]` |
| D4 | Formula scan links udf names → manifest | | `[x]` |

**Crates:** emit events/UDF · `era-tables-core` feature `script-udf` · CLI `migrate-xlsm`  
**Goldens:** `06_udf_mycost.eom.golden.ts` · `07_event_change.eom.golden.ts` · `08_event_open.eom.golden.ts`  

**Exit D:** `[x]` lab `.xlsm` (MyCost + FillColumn + Workbook_Open) → TS + linked manifest.  
**Evidence:** `cargo test -p era-om-map --test phase_d` · `cargo test -p era-vba-migrate --test phase_d_e2e` · `cargo test -p era-tables-core --features script-udf udf` — PASS 2026-08-06.

### Phase E — LLM (optional, Corporate)  
| ID | Task | AC | Status |
|----|------|-----|--------|
| E1 | Trait `LlmRewrite: subtree → EraIr` | mock | `[x]` |
| E2 | Prompt = EOM schema + forbidden + local env | | `[x]` |
| E3 | Post-validate: parse TS + allowlist imports | reject→WARN keep stub | `[x]` |
| E4 | On-prem adapter (HTTP to local vLLM) | no egress | `[x]` |
| E5 | Solo: LLM disabled unless explicit flag | | `[x]` |

**Crate:** `era-migrate-llm` — `DisabledLlm` (default) · `MockLlmRewrite` · `OnPremHttpLlm` (loopback only)  
**CLI:** `transpile --llm mock` · `transpile --llm http://127.0.0.1:…` (omit = M4 path)  

**Exit E:** `[x]` LLM optional + validate; CreateObject never rewritten; M4 golden `01_crud_loop` bit-stable with LLM off; egress URLs rejected.  
**Note (Phase F canon):** `Form.Show` → `ui.openModal` (deterministic FormIR), **not** mock→`msgBox`.  
**Evidence:** `cargo test -p era-migrate-llm --test phase_e` — PASS 2026-08-06.

### Phase F — Forms + Shadow + Studio  
| ID | Task | AC | Status |
|----|------|-----|--------|
| F1 | FormIR from `.frm` lite → JSON modal schema | | `[x]` |
| F2 | Shadow blob preserve/restore on xlsx/xlsm export | | `[x]` |
| F3 | Migration Studio UI (Platform) + Solo CLI parity | dual-target | `[x]` |
| F4 | Corporate job API `POST /api/v1/migrate/vba` | authz+license | `[x]` |

**Crates/UI:** `era-vba-form` · `inject_shadow_vba*` · `ui/office-migration/web/` · `services/platform/migration-engine`  
**CLI:** `form-ir` · `restore-shadow` · `migrate-xlsm --forms-dir` → `studio-report.json`  
**Emit:** `frmX.Show` → `ui.openModal("frmX")` (FormIR schema separate JSON)

**Exit F:** `[x]` demo path — Studio + API + CLI; honesty banner; shadow restore without execute.  
**Evidence:** `cargo test -p era-om-map --test phase_f` · `cargo test -p era-vba-extract shadow_roundtrip` · `cargo test -p era-migration-engine` — PASS 2026-08-06.

### Phase G — Docs pack (Word)  
Word `.docm` OM subset — map `word_v1.yaml`.

| ID | Task | AC | Status |
|----|------|-----|--------|
| G1 | `word_v1.yaml` + Word peel/rewrite | map loads | `[x]` |
| G2 | lab `.docm` extract (`word/vbaProject.bin`) | roundtrip | `[x]` |
| G3 | Emit `doc.content` / `selection` / `range` + `doc.on` | golden | `[x]` |
| G4 | CLI `migrate-docm` + `extract` `.docm` + shadow `--package word` | smoke | `[x]` |

**Surface:** `doc.content|selection|range(a,b).{getText,setText,insertAfter,clear}` · `doc.on("open"|"close")`  
**Corpus:** `20_word_insert` · `21_word_selection` · `22_word_doc_open`  
**Goldens:** `20_*.eom.golden.ts` · `21_*` · `22_*`

**Exit G:** `[x]` lab docm → Era Script Docs EOM; no Word twin claim.  
**Evidence:** `cargo test -p era-om-map --test phase_g` — PASS 2026-08-06.

---

## 5. Репозиторий (целевая раскладка)

```text
crates/era-vba-extract/       # xlsm/docm → ProjectBundle
crates/era-vba-ast/           # parse + classify + lower
crates/era-om-map/            # EOM tables + rewrite
crates/era-migrate-emit/      # TS + manifest + report
crates/era-migrate-llm/       # optional
crates/era-script-sdk/        # @era/script facade (Rust host + d.ts)
crates/era-vba-migrate/       # CLI binary
services/platform/migration-engine/  # Corporate jobs (Phase F)
testdata/vba/
  corpus/                     # inputs
  extract/*.golden.json
  emit/*.golden.ts
  diagnostics/*.golden.json
ui/office-migration/web/      # Studio (Phase F) — SSOT → Solo mirror if needed
```

Workspace: добавить crates в `Cargo.toml` / `go.work` не требуется (Rust-only).

---

## 6. Sandbox runtime (после emit)

Отдельный WP, но нужен для M3:

- Host: QuickJS or Wasmtime;
- Inject only EOM hostfunctions;
- Limits: CPU ms, mem, no FS/net default;
- Bind to open `.erat` workbook snapshot.

**Не** является VBA-движком. Inventory: `TBL-SCRIPT-SANDBOX` planned.

---

## 7. Solo vs Corporate

| Topic | Solo | Corporate |
|-------|------|-----------|
| Entry | CLI / later desktop menu «Migrate macros…» | Workspace job + Studio |
| LLM | off | on-prem only |
| Output | folder next to file | Drive object + ACL |
| License | module `office-tables` or future `office-migrate` | same + audit log |
| Air-gap | full offline AST+map | full offline; LLM local |

---

## 8. Тестирование и golden (обязательно)

1. **Extract goldens** — bundle JSON canonical.  
2. **Emit goldens** — `.ts` + diagnostics (LLM off).  
3. **Corpus gate** — script `scripts/run-vba-migrate-corpus.ps1` → coverage ≥ M1.  
4. **Fuzz** — parser `FuzzVbaParse` on random ASCII VBA-like.  
5. **Security tests** — emit must not include `createObject`, `Deno.`, `fs.`, raw `fetch` unless policy.

Обновление golden: только `-update`, не молча.

---

## 9. Honesty / RFQ language (канон)

| Говорим | Не говорим |
|---------|------------|
| Миграция макросов Excel → Era Script | Поддержка VBA |
| 80–90% LOC на office-shaped классе | Любой макрос заведётся |
| Sandbox Era Script | Совместимость .xlsm macros |
| Shadow VBA при экспорте | Исполняем VBA |

Walls неизменны: Inventory `TBL-VBA` / `DOC-VBA` = never.

---

## 10. Порядок внедрения (algorithm)

```text
FOR phase in [A Extract, B PureLang, C OM, D Events/UDF, E LLM, F Studio/Shadow]:
  implement WPs → goldens green → update this plan checklist
  IF M1/M3 regress: do not mark [x]
PARALLEL: grow testdata/vba/corpus from real anon samples
AFTER C: decide EOM v1.1 backlog from top unsupported OM hits
NEVER: merge VBA interpreter into tables/docs engines
```

---

## 11. Exit checklist программы (in-repo DoD)

- [x] ADR-0032 Accepted (this decision locked)  
- [x] Phase A extract + corpus ≥15  
- [x] Phase B PureLang goldens  
- [x] Phase C M1 ≥80% lab · M3 ≥90% crud (M1 94.9%; M3 4/4; evidence `phase_c`)  
- [x] Phase D UDF + events smoke (e2e lab xlsm + goldens)  
- [x] Phase E LLM optional + validate (`era-migrate-llm`; M4 off by default)  
- [x] Phase F CLI + Corporate API + Studio lite  
- [x] Phase G Word `.docm` EOM (`word_v1` + `migrate-docm`; evidence `phase_g`)  
- [x] Vision + Inventory rows for migrate/script (not VBA)  
- [x] CI corpus script wired (H1: `scripts/run-vba-migrate-corpus.ps1`; M2 via `-Customer`)  

Hardening H1–H4: [`Office-Stage-Script-Migration-Hardening-Plan.md`](Office-Stage-Script-Migration-Hardening-Plan.md).  
Field/TE demo pack: `testdata/vba/demo/` (human TE sign-off still open).

---

## 12. Риски

| Risk | Mitigation |
|------|------------|
| Обещать 90% на любом VBA | SLA только office-shaped; report class breakdown |
| LLM галлюцинирует API | allowlist validate; reject |
| ActiveSheet в collab | approx + explicit bind |
| Scope → Word+Excel+Forms day 1 | Excel-first hard |
| Security regression | never execute VBA; sandbox deny-by-default |
| Endless OM surface | versioned yaml; data from corpus frequency |

---

## 13. Handoff / зависимости продукта

| Depends on | Why |
|------------|-----|
| `era-tables-core` calc | UDF registry |
| Tables xlsx I/O | open workbook for sandbox |
| ADR-0009 air-gap | LLM policy |
| Future Era Script runtime | runnable badge |

**Unblocks:** Enterprise RFQ automation chapter · Migration Pack SKU · coexistence story without VBA runtime.

---

## 14. Immediate next steps (start coding)

1. Scaffold `crates/era-vba-extract` + `testdata/vba/corpus/01_crud_loop.bas` embedded in minimal xlsm **or** `.bas` fixtures first (xlsm wrapper second).  
2. Prefer **`.bas` fixtures** for Phase B speed; xlsm extract in A1–A2.  
3. Lock `excel_v1.yaml` skeleton (20 rows) before parser completeness.  
4. Wire workspace member + `cargo test -p era-vba-extract`.  

Первый PR = Phase A skeleton + 5 fixtures + ADR/plan links — без LLM.
