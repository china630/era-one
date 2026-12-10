# ERA Office — UI / Product Baseline (Collab v2)

**Статус:** Accepted (product direction)  
**Дата:** 7 декабря 2026 г. (вид по умолчанию — лист; решение владельца)  
**Связано:** [ADR-0026](adr/0026-sovereign-office-engine.md) · [Office-Tech-Eval-Checklist](Office-Tech-Eval-Checklist.md) · [Office-UI-Feature-Inventory](Office-UI-Feature-Inventory.md) · [Office-UI-Design-System](Office-UI-Design-System.md) · [Office-Product-Readiness-Matrix](Office-Product-Readiness-Matrix.md) · [Office-OSS-Delta](Office-OSS-Delta.md) · [Office-UI-Menu-Map](Office-UI-Menu-Map.md)  
**Код shell:** `ui/office-shell` → workspace `/office-assets/`

---

## 1. Решение одной строкой

> **Вид по умолчанию Documents — лист** (A4, поля, лента). Ориентир ощущения — WPS Writer, не копия один в один.  
> **Один UI:** веб и десктоп (`apps/era-office-desktop`) показывают одни и те же `ui/docs` и `ui/office-shell`. Отдельного редактора в Tauri нет; Solo-skin только прячет tenant-хром.  
> **TE checklist = floor** (минимальная планка живого показа).  
> **VBA runtime = never.** Пиксельный двойник Word не обещаем.  
> Автоматизация Enterprise: миграция → Era Script ([ADR-0032](adr/0032-office-vba-migration-not-runtime.md)), не исполнение VBA.

Свой engine (ADR-0026), файлы только в ERA Drive. OnlyOffice / Collabora / LibreOffice в runtime нет.

---

## 2. Два уровня (не смешивать)

| Уровень | Назначение |
|---------|------------|
| **Floor (TE / Gov Eval)** | Можно показать технарю: «не stub» — create, edit, co-edit, простой OOXML |
| **Target (Collab v2)** | Продукт, в котором **реально работают** день за днём |

Inventory и UI-доработки ведутся от **Target**; Floor остаётся gate для sign-off.

---

## 3. Never (запрещено в языке продукта и backlog P0–P2)

- VBA / macros / ActiveX / «как в Excel макросы»
- Promise pixel-perfect Word/Excel/PPT
- Cloud SaaS LLM phone-home
- GPL office runtime (LibreOffice headless и т.п.)

---

## 4. Target — Collab v2 по изданиям

### 4.1 ERA Drive (hub)

- Login, tenant, list/upload/download  
- Folders, breadcrumb, rename, move, search (search — wave 2)  
- Versions понятные человеку  
- Share UI (viewer/editor)  
- Open with Documents / Tables / Presentations  
- New document / sheet / deck  

### 4.2 ERA Documents ≈ Docs lite

**Must (target):**
- Лист A4/Letter по умолчанию. Абзац выше остатка страницы режется по строкам (widow/orphan). Не лента карточек.  
- H1–H3, lists, bold/italic/underline, links  
- Прозрачное сохранение в Drive (autosave), не «Snapshot» как главная модель  
- Co-edit: presence (имя/цвет) 2+ users  
- Comments на выделении (wave 1.5)  
- Find; word count  
- docx import/export + honest dropped-features banner  

**Must+ (O-FMT-1, MS-class capabilities — не Ribbon-паритет):**
- Абзац: justify на ленте, indent±, line/paragraph spacing  
- Списки: nest level, marker set, restart numbering  
- Стили: gallery (Normal / Quote / Caption + H1–H6)  
- Run: superscript/subscript; Format Painter; show ¶  

**Floor (уже/рядом):** create/open, H1/list/bold, WS sync, docx I/O, Drive bind.

> Возможности форматирования берём из класса офисных редакторов. UX листа и ленты — свой, с ориентиром WPS, не пиксельный Word. VBA runtime = never.

### 4.3 ERA Tables ≈ Sheets lite

**Must (target):**
- Полноценная сетка (не демо 12×6)  
- Арифметика + SUM/AVERAGE/MIN/MAX/IF/COUNT  
- Multi-sheet (2+)  
- Fill-down, resize columns, freeze header row  
- Sort / simple filter  
- Cell co-edit + presence  
- xlsx single→multi sheet progressively  

**Never:** VBA / script macros.

**Floor:** grid, SUM family, xlsx 1 sheet, WS cells.

### 4.4 ERA Presentations ≈ Slides lite

- Title/body (+ simple layouts), reorder, notes  
- pptx subset  
- После стабилизации Docs/Tables  

### 4.5 ERA Projects / Office AI

- Projects: Collab kanban (menubar, drag, assignee/due, filter, Drive picker) — не Jira / не Gantt  
- AI: in-contour summarize/rewrite assist; stub без Ollama  
- Chrome (Wave F): Google-like title/Share/save pill/icons; ERA+ menu slots from OSS-Delta  

---

## 5. Packaging

| Bundle | Состав |
|--------|--------|
| **office-mvp (demo floor)** | Drive + Documents (+ Tables для гос. показа) |
| **office-suite (target)** | + Presentations + Projects |
| **office-suite-ai** | + Office AI |

Drive **всегда** в suite.

---

## 6. Как обновлять

1. Меняется целевой UX → этот файл + Feature-Inventory.  
2. Floor TE → Tech-Eval-Checklist (живая подпись отдельна).  
3. Запрещено отвечать «готовность Office» только Implementation-Matrix или только Floor.
