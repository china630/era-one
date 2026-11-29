# ERA Office — Paper Program Master Plan (полноценность на бумаге → ~B 85–90%)

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` program executed 2026-08-06 (Paper pack) — Field GA human residuals open — see [`Office-Paper-GA-Checklist.md`](Office-Paper-GA-Checklist.md)  
**Remediation (lite/defer squeeze):** [`Office-Stage-Paper-Remediation-Master-Plan.md`](Office-Stage-Paper-Remediation-Master-Plan.md) — `[x]` 2026-08-06  
**Цель программы:** закрыть бумажные разрывы vs Libre/МойОфис (планка B), не ломая Never/ADR-0026, не обещая MS twin.  
**Не цель:** field TE/RT-O09 подписи «на веру»; VBA execute; GPL LO runtime; H2H % ради %.

**Канон dual-target:** [`Office-Scenario-Depth-Control.md`](Office-Scenario-Depth-Control.md) §2  
**Readiness SSOT:** [`Office-Product-Readiness-Matrix.md`](Office-Product-Readiness-Matrix.md)  
**H2H baseline (already done):** Docs 242/242 · Tables 268/282 · Pres 280/296  

---

## 0. Результат, который считаем успехом

| Metric | Target | 2026-08-06 |
|--------|--------|------------|
| Paper waves 01–10 | executed or explicitly deferred with ADR | `[x]` all 10 paper-executed |
| Perceived B (Libre/МойОфис scenarios) | **~85–90%** (scenario + engines floor), not 95% feature-parity | `[x]` engines+glue floor (not MS twin) |
| Walls Never | unchanged (VBA/PQ/LAMBDA/Morph timeline/OLE/SmartArt/cloud AI…) | `[x]` unchanged |
| Pres co-edit | Class A lab live | `[x]` WS + DeckOp + test |
| PDF download | Docs (+ ideally Pres/Tables) without only-browser-print | `[x]` Docs+Pres+Tables (R03) |
| Gov corpus CI | green | `[x]` PAPER-08 + CI `office-gov-corpus` |
| Collab language | ADR-0028 one suite story | `[x]` |
| Hybrid | ADR + v1 Solo↔Drive slice **or** documented forever-split | `[x]` ADR-0031 + Save/Open UI |
| Sign | in-repo LocalDev path + partner stub paper | `[x]` ADR-0030 + UI + Solo key |
| Product paper | Paper-GA checklist; no fake `ga` without human TE | `[x]` checklist; Field open |

---

## 1. Index of wave plans (10 files)

| # | Wave ID | Plan file | Effort | Primary outcome |
|---|---------|-----------|--------|-----------------|
| 1 | PAPER-01 | [`Office-Stage-Paper-01-Pres-Coedit-Plan.md`](Office-Stage-Paper-01-Pres-Coedit-Plan.md) | L | Pres WS co-edit |
| 2 | PAPER-02 | [`Office-Stage-Paper-02-Collab-Canon-Plan.md`](Office-Stage-Paper-02-Collab-Canon-Plan.md) | M–L | Collab classes ADR + UI |
| 3 | PAPER-03 | [`Office-Stage-Paper-03-PDF-Pipeline-Plan.md`](Office-Stage-Paper-03-PDF-Pipeline-Plan.md) | XL | PDF pipeline — **🟡 Docs v1 2026-08-06** (ADR-0029, rust_basic) |
| 4 | PAPER-04 | [`Office-Stage-Paper-04-Docs-Layout-Plan.md`](Office-Stage-Paper-04-Docs-Layout-Plan.md) | Epic | Headers/footers + sections |
| 5 | PAPER-05 | [`Office-Stage-Paper-05-Tables-Charts-Plan.md`](Office-Stage-Paper-05-Tables-Charts-Plan.md) | L | Charts floor + Pivot narrative |
| 6 | PAPER-06 | [`Office-Stage-Paper-06-Pres-Canvas-Plan.md`](Office-Stage-Paper-06-Pres-Canvas-Plan.md) | XL | Multi-object canvas |
| 7 | PAPER-07 | [`Office-Stage-Paper-07-Sign-Track-Plan.md`](Office-Stage-Paper-07-Sign-Track-Plan.md) | XL | Sign path ADR + LocalDev |
| 8 | PAPER-08 | [`Office-Stage-Paper-08-Gov-Corpus-Plan.md`](Office-Stage-Paper-08-Gov-Corpus-Plan.md) | M | Gov corpus + CI — **✅ executed 2026-08-06** |
| 9 | PAPER-09 | [`Office-Stage-Paper-09-Hybrid-Solo-Drive-Plan.md`](Office-Stage-Paper-09-Hybrid-Solo-Drive-Plan.md) | Epic | Hybrid v1 |
| 10 | PAPER-10 | [`Office-Stage-Paper-10-GA-Store-Plan.md`](Office-Stage-Paper-10-GA-Store-Plan.md) | M–L | Paper GA checklist |

---

## 2. Dependency graph

```mermaid
flowchart TB
  P08[PAPER-08 Gov corpus]
  P02[PAPER-02 Collab canon]
  P01[PAPER-01 Pres co-edit]
  P05[PAPER-05 Charts]
  P03[PAPER-03 PDF]
  P04[PAPER-04 Layout]
  P06[PAPER-06 Pres canvas]
  P07[PAPER-07 Sign]
  P09[PAPER-09 Hybrid]
  P10[PAPER-10 Paper GA]

  P08 --> P03
  P08 --> P04
  P08 --> P05
  P02 --> P01
  P01 --> P06
  P03 --> P04
  P05 --> P03
  P01 --> P02
  P08 --> P10
  P02 --> P10
  P01 --> P10
  P03 --> P10
  P04 --> P10
  P05 --> P10
  P06 --> P10
  P07 --> P10
  P09 --> P10
```

**Hard edges:**

- **06 after 01** (ops on WS).  
- **04a after 03** preferred (PDF consumes headers); 04a may ship HTML preview if 03 slips.  
- **10 last** among program (aggregates evidence).

**Soft / parallel:**

- **08** can start day 0 (synthetic corpus).  
- **02** ADR can start day 0; Pres class waits on 01.  
- **07** and **09** parallel to engines after ADR bandwidth.  
- **05** parallel to 01/02.

---

## 3. Execution phases (batches)

### Phase Glue — Paper-A

| Order | Wave | Notes |
|-------|------|-------|
| 1 | **08** | ✅ executed 2026-08-06 — gov corpus CI green |
| 2 | **02** | ✅ executed — ADR-0028 + banners + Pres Class A |
| 3 | **01** | ✅ executed — WS DeckOp co-edit |
| 4 | **02** finish | ✅ Pres sync_class=A |

### Phase Engines — Paper-B

| Order | Wave | Notes |
|-------|------|-------|
| 5 | **05** | ✅ executed |
| 6 | **03** | ✅ Docs v1 PDF |
| 7 | **06** | ✅ lite object canvas |

### Phase Heavy — Paper-C

| Order | Wave | Notes |
|-------|------|-------|
| 8 | **04a** | ✅ headers/footers/{page} |
| 9 | **04b** | ✅ sections[] lite |

### Phase Product — Paper-D

| Order | Wave | Notes |
|-------|------|-------|
| 10 | **07** | ✅ ADR-0030 + LocalDev |
| 11 | **09** | ✅ ADR-0031 + Tauri slice |
| 12 | **10** | ✅ Office-Paper-GA-Checklist |

---

## 4. TODO ALGORITHM (for Agent / human executor)

Copy this algorithm literally when running the program. Do **not** skip closeout.

```text
ALGORITHM PaperProgramExecute:

  STATE:
    waves := [08, 02, 01, 05, 03, 06, 04a, 04b, 07, 09, 10]
    // note: 02 appears twice conceptually — first ADR, later Pres wire;
    // implement as: 02-ADR early, 02-FINISH after 01

  INIT:
    Create todo list with one todo per wave ID + "master-closeout"
    Mark first actionable wave in_progress
    NEVER edit .cursor/plans user plan files unless asked
    NEVER claim [x] without evidence (test log / golden / doc link)

  FOR each waveId in execution_order:
    1. READ the wave plan file completely
    2. MARK todo waveId in_progress
    3. VERIFY depends_on:
         - if hard dependency not executed → either execute dependency first
           OR mark blocked with reason in Control
    4. IMPLEMENT work packages in plan order (A→B→C…)
    5. RUN evidence commands listed in wave plan
    6. UPDATE docs closeout (Control, Matrix, vs-*, Lab-Demo, inventory)
    7. DUAL-TARGET: mirror ui/* to Solo assets when UI touched
    8. SET wave plan status line to [x] executed + date
    9. MARK todo waveId completed
    10. COMMIT only if user explicitly asked (default: no commit)

  AFTER all waves:
    UPDATE this Master status to [x] executed OR
      [x] executed-with-residuals (list human TE/RT-O09/EV)
    UPDATE Control «Следующее»
    RUN Paper-10 checklist script if present
    MARK master-closeout completed

  ON FAILURE:
    Do not mark wave [x]
    Record blocker in wave plan Risks / Control [blocked]
    Continue only with independent parallel waves (08, 07, 05…)
```

### 4.1 Todo list template (create at start)

```text
[x] paper-08-gov-corpus          // 2026-08-06
[ ] paper-02-collab-adr          // ADR + Docs/Tables first
[ ] paper-01-pres-coedit
[ ] paper-02-collab-pres-wire   // after 01
[ ] paper-05-charts
[ ] paper-03-pdf
[ ] paper-06-pres-canvas
[ ] paper-04a-headers
[ ] paper-04b-sections
[ ] paper-07-sign
[ ] paper-09-hybrid
[ ] paper-10-ga-checklist
[ ] paper-master-closeout
```

### 4.2 Invariants (every wave)

1. **Targets: Browser | Solo | Corporate** stated in PR/notes.  
2. **No VBA / PQ / LAMBDA / GPL LO / cloud phone-home.**  
3. **Honesty > H2H score.**  
4. **task-acceptance:** Control/Matrix/vs-* updated with evidence.  
5. **Site commits separate** (if any site touch — unlikely here).  
6. Prefer extending existing engines over new microservices unless plan says otherwise.

### 4.3 Stop conditions (escalate to human)

- Need customer PII samples (use synthetic — Paper-08).  
- Need EV certificate / Partner Center credentials.  
- Need legal sign-off on Sign/ASAN claims.  
- Architecture fork Chrome PDF vs pure Rust (decide via ADR-0029, don’t stall forever).

---

## 5. Control integration (when program starts)

Add to [`Office-Scenario-Depth-Control.md`](Office-Scenario-Depth-Control.md):

- Header: **Paper Program** → this Master  
- §4.22… tracking rows PAPER-01…10  
- «Следующее»: Paper-08 / Paper-02 / Paper-01  

(Executor updates statuses as waves complete.)

---

## 6. Parallelization rules

| Can parallel | Cannot parallel |
|--------------|-----------------|
| 08 ∥ 02-ADR ∥ 05 ∥ 07-ADR | 06 before 01 |
| 07-impl ∥ 09 after ADRs | 10 before evidence exists |
| 03 HTML path ∥ 05 | Fake 10 ga |

Max recommended concurrent eng streams: **2** (context quality).

---

## 7. Out of program (explicit backlog after Master)

- ERA Script **Wasm sandbox** (Roadmap §6) — new plan `PAPER-11` later  
- Full CRDT / Excel OT  
- Pivot cache engine  
- Continuous hybrid sync  
- OMML / animation timeline / SmartArt  
- Field RT-O09 / Store EV (human)

---

## 8. Master exit checklist

- [x] All 10 wave plans status `[x]` or deferred with ADR link  
- [x] Todo algorithm list all completed  
- [x] Control § Paper rows green/blocked explained  
- [x] Matrix residuals only human/ops (TE/RT-O09/Store)  
- [x] Dual-target clean for all UI waves (ui/ + Solo assets)  
- [x] `cargo test` cores green; gov corpus green — **PAPER-08 ✅**; also sync/ws/sign/pdf/hybrid  
- [x] This Master status updated  
- [x] User briefed: B% estimate + residual Never walls / Field GA  


---

## 9. How to launch (prompt for Agent)

```text
Execute Office Paper Program per docs/Office-Stage-Paper-Master-Plan.md
using the TODO ALGORITHM in §4.
Start Phase Glue: PAPER-08 ✅ → PAPER-02 ADR → PAPER-01 → PAPER-02 finish.
Do not stop between waves in a phase unless hard-blocked.
Do not commit unless I ask.
Do not touch Never walls / VBA.
Update each wave plan status and Control as you go.
```

---

## 10. Traceability to original «10 gaps»

| Gap # | Title | Wave |
|-------|-------|------|
| 1 | Pres realtime co-edit | PAPER-01 |
| 2 | Unified collab model | PAPER-02 |
| 3 | PDF/print pipeline | PAPER-03 |
| 4 | Docs layout engine | PAPER-04 |
| 5 | Tables charts + analytics narrative | PAPER-05 |
| 6 | Pres object canvas | PAPER-06 |
| 7 | Sign/crypto path | PAPER-07 |
| 8 | Gov OOXML corpus gates | PAPER-08 |
| 9 | Hybrid Solo↔Drive | PAPER-09 |
| 10 | ga + Store paper | PAPER-10 |
