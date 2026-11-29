# ERA Office — Scenario Depth Wave A Plan (Shared)

**Дата:** 4 августа 2026 г.  
**Статус:** Executed 2026-08-04 — Control §4.1 updated; SD-05 `[blocked]` without gov samples  
**Targets: Browser ✅ · Solo ✅ · Corporate ✅** (Corporate получает shared UI через tenant; Solo — через bridge)  
**Канон:** [`Office-Scenario-Depth-Control.md`](../../Office-Scenario-Depth-Control.md) · dual-target §2  
**Связано:** Wave [B](Office-Stage-SD-Wave-B-Plan.md) · [C](Office-Stage-SD-Wave-C-Plan.md) · Lab-Demo · Product-Readiness

## Цель

Закрыть общую глубину сценария **шаблон → правка → save → PDF/export** на одном SSOT (`ui/*` + `era-*-core`), без нового редактора и без рассинхрона Browser ↔ Solo.

## Dual-target (обязательно)

1. Правки UX только в [`ui/`](../../../ui/) (+ cores при необходимости).  
2. После изменения SPA — Solo lab pack должен подхватить те же ассеты (`resolve_asset_roots` / copy в `src-tauri/assets` / `pack-office-solo-lab.ps1`).  
3. В каждом PR: `Targets: Browser | Solo | Corporate`.  
4. Platform-only не помечать как Solo-готово.

## Порядок задач (исполнение кода)

Рекомендуемый порядок внутри волны:

| Step | ID | Зависимости |
|------|-----|-------------|
| A1 | SD-01 Templates | — |
| A2 | SD-02 Autosave + recovery | A1 желательно (шаблон как стартовый dirty) |
| A3 | SD-03 Print / PDF | A1 |
| A4 | SD-07 Recent / Open last | A1–A2 |
| A5 | SD-06 Find/Replace | — (параллельно A3–A4) |
| A6 | SD-04 Compatibility report | import paths существуют |
| A7 | SD-05 Gov corpus | `[blocked]` без samples |
| A8 | SD-08 Comments/suggest polish | Browser/Corp first |

**Минимум для старта Wave B/C:** A1–A3 закрыты с evidence.

---

## SD-01 — Templates pack

| | |
|--|--|
| **Deliverable** | ≥4 шаблона: приказ, акт, смета (Tables), пилот-дек (Pres); New from template в Drive + product File→New |
| **Paths** | `testdata/office-templates/` (или `ui/.../templates/`); `ui/drive` New menu; `ui/docs`, `ui/tables`, `ui/presentations` |
| **Browser AC** | New from template создаёт объект на Drive / in-memory с ожидаемым содержимым |
| **Solo AC** | File→New from template → локальный dirty doc/sheet/deck; Save `.erad`/`.erat`/`.erap` |
| **Evidence** | unit/fixture load + Lab-Demo checklist row; Control SD-01 `[x]` |

## SD-02 — Autosave + crash recovery

| | |
|--|--|
| **Deliverable** | Draft persist (localStorage/IndexedDB) + banner Restore; Solo: dirty + draft key per path/product |
| **Paths** | `ui/docs/web/app.js` (уже есть `autosaveSnapshot` — расширить recovery UX); tables/pres аналогично; Solo boot не ломать snapshot |
| **Browser AC** | Reload mid-edit → предложение восстановить draft |
| **Solo AC** | Kill WebView / reload bridge page → restore или явный discard |
| **Evidence** | manual Lab-Demo + optional e2e; Control SD-02 |

**Note:** Docs уже debounce-snapshot на Platform — Wave A доводит **user-visible recovery**, не только silent POST.

## SD-03 — Print / PDF close-out

| | |
|--|--|
| **Deliverable** | First-class Print и/или PDF в File menu Docs/Pres/Tables (browser print CSS + PDF где engine умеет) |
| **Paths** | `ui/docs` (`file.pdf` уже задел); `ui/presentations`, `ui/tables`; Solo File wiring via boot |
| **Browser AC** | Print preview / PDF download без «скриншот как единственный путь» |
| **Solo AC** | То же из Solo File menu |
| **Evidence** | checklist + Control SD-03 |

## SD-04 — Compatibility report

| | |
|--|--|
| **Deliverable** | После import docx/xlsx/pptx — панель «что потеряно / упрощено» |
| **Paths** | engines convert return `warnings[]`; `ui/*/web` import handlers; Solo bridge import endpoints |
| **AC** | Import с неполным OOXML показывает ≥1 предупреждение или явный «full fidelity» |
| **Evidence** | unit на warnings + UI smoke; Control SD-04 |

## SD-05 — Gov corpus

| | |
|--|--|
| **Deliverable** | `testdata/gov/` docx/xlsx + golden/TE hooks |
| **Paths** | GAP-TE-DOC04 / gov xlsx в Tech-Eval-Gap-List |
| **AC** | Если samples нет → `[blocked]` в Control; иначе golden PASS |
| **Evidence** | Control SD-05 |

## SD-06 — Find / Replace

| | |
|--|--|
| **Deliverable** | Replace one / Replace all в Docs и Tables (на базе существующего Find) |
| **Paths** | `ui/docs/web`, `ui/tables/web` |
| **AC** | Replace all меняет все вхождения; undo где уже есть стек |
| **Evidence** | unit or Playwright; Control SD-06 |

## SD-07 — Recent / Open last

| | |
|--|--|
| **Deliverable** | Drive recent list; Solo recent local paths + Open last |
| **Paths** | `ui/drive`; Solo: boot/`localStorage` или desktop config; File→Open Recent |
| **AC** | После Save путь появляется в Recent; Open last открывает файл/объект |
| **Evidence** | Lab-Demo + Control SD-07 |

## SD-08 — Comments / suggest polish

| | |
|--|--|
| **Deliverable** | Привычный workflow comments/suggest в Docs (Browser/Corp) |
| **Paths** | `ui/docs` |
| **Solo** | n/a или local-only с честной пометкой в UI |
| **AC** | Add/resolve comment; suggest mode не ломает save |
| **Evidence** | Control SD-08 Browser column |

---

## Sync Solo assets (definition of done для каждого SD с UI)

После merge в `ui/`:

1. Убедиться, что Solo resolve видит repo `ui/` **или** обновить `apps/era-office-desktop/src-tauri/assets/*-web`.  
2. `.\scripts\pack-office-solo-lab.ps1 -SkipBuild` (или full) и прогнать затронутые строки Lab-Demo.  
3. Обновить [`Office-Scenario-Depth-Control.md`](../../Office-Scenario-Depth-Control.md) §4.1.

## Exit Wave A

- SD-01…SD-04, SD-06, SD-07: Browser + Solo `[x]` с evidence  
- SD-05: `[x]` или `[blocked]` с причиной  
- SD-08: Browser `[x]`  
- Product-Readiness Demo Solo остаётся 🟡 до TE, но Lab-Demo checklist расширен  

## Out of scope (Wave A)

Hybrid Drive, native render, Mail/AI Solo, full CRDT, Store EV publish.
