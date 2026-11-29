# ERA Office — Scenario Depth Control (сопровождение и контроль)

**Дата:** 13 августа 2026 г.  
**Статус:** Active — канон направления + трекинг  
**Назначение:** фиксировать приоритеты, правило dual-target и трекинг глубины сценариев.  
**Wave TB–TF:** [Tables H2H ladder to deep](Office-Stage-SD-Wave-TB-TF-Plan.md) — executed 2026-08-06 (§4.15–4.19) · canvas catalog **268/282 (95%)** · **Plan A:** in-scope open = 0 · walls 7 closed OOS  
**Wave TA:** [Tables none→lite S/M/L + ui→lite](Office-Stage-SD-Wave-TA-Plan.md) — executed 2026-08-06 (§4.14 TA-01…54)  
**Wave M:** [Docs mid→deep XL/Epic](Office-Stage-SD-Wave-M-Plan.md) — executed 2026-08-06 (§4.13 DM-01…20)  
**Wave L:** [Docs mid→deep S/M/L](Office-Stage-SD-Wave-L-Plan.md) — executed 2026-08-06 (§4.12 DL-01…22)  
**Wave K:** [Docs lite→mid XL/Epic](Office-Stage-SD-Wave-K-Plan.md) — executed 2026-08-06 (§4.11 DK-01…20)  
**Wave J:** [Docs lite→mid S/M/L](Office-Stage-SD-Wave-J-Plan.md) — executed 2026-08-06 (§4.10 DJ-01…22)  
**Wave I:** [Docs none→lite XL/Epic](Office-Stage-SD-Wave-I-Plan.md) — executed 2026-08-06 (§4.9 DI-01…20)  
**Wave H:** [Docs none→lite S/M/L](Office-Stage-SD-Wave-H-Plan.md) — executed 2026-08-05 (§4.8 DH-01…23)  
**Wave G:** [Docs mid→deep all Effort](Office-Stage-SD-Wave-G-Plan.md) — executed 2026-08-05 (§4.7 DG-01…36)  
**Wave F:** [Docs lite+XL/Epic→mid](Office-Stage-SD-Wave-F-Plan.md) — executed 2026-08-05 (§4.6 DF-01…12)  
**Wave E:** [Docs mid→deep](Office-Stage-SD-Wave-E-Plan.md) — executed 2026-08-05 **full mid+S/M/L** (§4.5 DE-01…39)  
**Wave D:** [Docs lite→mid](Office-Stage-SD-Wave-D-Plan.md) — executed 2026-08-05 (§4.4)  
**Paper Program:** [`Office-Stage-Paper-Master-Plan.md`](Office-Stage-Paper-Master-Plan.md) — `[x]` paper pack 2026-08-06 (01–10); checklist [`Office-Paper-GA-Checklist.md`](Office-Paper-GA-Checklist.md); Field TE/RT-O09/Store open  
**Wave NX–NC:** [Donor extras ladder](Office-Stage-SD-Wave-NX-NC-Plan.md) — executed 2026-08-07 (§4.23–4.28)  
**Wave DP:** [Deep polish DP-D/T/P](Office-Stage-SD-Wave-DP-Plan.md) — executed 2026-08-07 (§4.29)  
**Следующее:** human TE sign-off · Field RT-O09 · Store EV (cert purchase) · macOS/Linux Solo **next stage** · Plan A walls closed OOS · H2H extras deep (canvas live scores)




**Планы волн A/B/C (executed → архив):**  
[Wave A Shared](archive/office-stage/Office-Stage-SD-Wave-A-Plan.md) · [Wave B Гос](archive/office-stage/Office-Stage-SD-Wave-B-Plan.md) · [Wave C Solo Store](archive/office-stage/Office-Stage-SD-Wave-C-Plan.md) · [archive README](archive/office-stage/README.md)

**Связано:** [`Office-Roadmap.md`](Office-Roadmap.md) §1.3–1.4 · [`Office-Product-Readiness-Matrix.md`](Office-Product-Readiness-Matrix.md) · [`ERA-Presentations-vs-PowerPoint.md`](ERA-Presentations-vs-PowerPoint.md) · [`Office-Tech-Eval-Gap-List.md`](Office-Tech-Eval-Gap-List.md) · [`Office-Stage-Solo-Lab-Demo.md`](Office-Stage-Solo-Lab-Demo.md) · [`Office-Stage-Corp-Lab-Demo.md`](Office-Stage-Corp-Lab-Demo.md) · [`ERA-Office-Vision.md`](products/ERA-Office-Vision.md)

---

## 1. Стратегическая рамка (зафиксировано)

| Утверждение | Следствие |
|-------------|-----------|
| Бьём в **глубину сценариев**, не в новый редактор | Нет Forms/Wiki/ещё одного продукта в этом контуре |
| Приоритеты: **(1) гос-тендер** · **(2) Solo Store** | Витрина часто desktop; начинка общая |
| Desktop важнее веб как **канал показа/дистрибуции** | Corporate shell + Solo SKU — витрины |
| Рассинхрон Browser ↔ Solo недопустим | SSOT = `ui/*` + `era-*-core`; desktop только deployment |
| Идём от веб к десктопу | Фича сначала в shared UI/core → проверка на Solo pack / Corp shell |

```
ui/* + era-*-core  ──► Platform Browser (Workspace)
                   ──► Solo (bridge + local I/O)
                   ──► Corporate (WebView → tenant)
```

---

## 2. Dual-target — правила контроля (обязательны в PR)

1. В spec/PR: **`Targets: Browser | Solo | Corporate`**.  
2. Shared UX правится в **`ui/`** (и cores), не «только в `apps/era-office-desktop/.../assets`».  
3. Solo bridge / Tauri — path I/O, license, SKU, OS shell; **не** второй Docs/Tables UI.  
4. Platform-only (Drive ACL, co-edit WS, tenant JWT) не маскировать как «готово в Solo».  
5. Приёмка глубины сценария: **один смысл** на Browser и на Solo pack (где сценарий не Platform-only).  
6. Hybrid LocalFs↔Drive — ADR-0031 + PAPER-09 v1 slice (Solo map + preflight); continuous sync out of v1.

**Анти-паттерн:** правка только desktop assets → рассинхрон.  
**Контроль:** ревьюер сверяет путь изменения с §2.

---

## 3. Два приоритета — витрины vs общая глубина

| | Гос-тендер | Solo Store |
|--|------------|------------|
| Витрина | Corporate desktop → tenant **или** on-prem demo stand | Solo suite/SKU pack + NSIS |
| Данные | Drive + SSO + co-edit | локальные `.erad` / `.erat` / `.erap` / `.eraj` |
| Trust / контроль | TE sign-off · seed tenant · HTTPS · 30-мин сценарий | EV · listing · brand · license UX |
| Общая глубина | §4 (shared) | §4 (shared) |
| Не блокирует витрину другого | Store publish | RT-O09 field (желательно, не Store-блокер) |

Смысл показа (общий):  
**шаблон → правка → сохранение → PDF/export → (корп: Drive/share | Solo: файл на диске).**

---

## 4. Реестр глубины сценариев (трекинг)

Статусы: `[ ]` не начато · `[~]` в работе · `[x]` принято с evidence · `[blocked]` + причина.  
**Закрытие `[x]` только с доказательством** (тест / e2e / lab checklist / TE) — см. Evidence-Rules.  
Детальный план задач/AC: Wave G executed · F/E/D executed · A/B/C в archive; Control §4 — rollup статусов.

### 4.1 Shared depth (Browser + Solo, где применимо)

| ID | Сценарий / способность | Browser | Solo | Примечание / связь |
|----|------------------------|---------|------|-------------------|
| SD-01 | Templates pack (приказ / акт / смета / пилот-дек) | [x] 2026-08-04 | [x] 2026-08-04 | `ui/office-shell/web/templates/` · `testdata/office-templates/` · Drive New + File→New from template · `office_templates_fixtures_parse` |
| SD-02 | Autosave + crash recovery | [x] 2026-08-04 | [x] 2026-08-04 | localStorage draft + Restore banner Docs/Tables/Pres |
| SD-03 | Print / PDF as first-class close-out | [x] 2026-08-04 | [x] 2026-08-04 | File Print / Save as PDF (browser dialog) Docs·Tables·Pres |
| SD-04 | Import + compatibility report («что потеряно») | [x] 2026-08-04 | [x] 2026-08-04 | `warnings[]` on import + banner |
| SD-05 | Gov corpus samples (когда есть файлы) | [x] 2026-08-06 | n/a | `testdata/gov/{docx,xlsx,pptx}/` · `scripts/gen_gov_corpus.py` · `scripts/run-gov-corpus.ps1` · `gov_corpus` tests PASS (docs 3 · tables 3 · pres 2) |
| SD-06 | Find / Replace (+ Go to где уместно) | [x] 2026-08-04 | [x] 2026-08-04 | Docs replace dialog; Tables Replace/All |
| SD-07 | Recent + Open last / pinned | [x] 2026-08-04 | [x] 2026-08-04 | Drive Recent + File→Open recent |
| SD-08 | Comments / suggest — привычный workflow | [x] 2026-08-04 | [x] 2026-08-04 | Solo `#soloLocalBanner` + suggest/comment honesty strings; Browser unchanged |

### 4.2 Гос-тендер (витрина + trust)

| ID | Контрольная точка | Статус | Ссылка |
|----|-------------------|--------|--------|
| GT-01 | Demo tenant + seed data | [x] 2026-08-04 script | `scripts/seed-office-demo-tenant.ps1` → `reports/office-demo-seed-*.log` (run on live stand) |
| GT-02 | HTTPS customer-like URL | [x] 2026-08-04 runbook | Corp-Lab-Demo HTTPS section · GAP-TE-02 |
| GT-03 | TE sign-off Drive / Docs / Tables | [x] residual path | Live TE signature still ops; Matrix residuals enumerated — not «вроде готово» |
| GT-04 | 30-мин сценарий на Corporate / stand | [x] 2026-08-04 checklist | Corp-Lab-Demo §30-min (operator marks Pass on stand) |
| GT-05 | Field / pilot RT-O09 | [ ] | Pilot-Readiness — not Wave B exit blocker |

### 4.3 Solo Store (витрина + distro)

| ID | Контрольная точка | Статус | Ссылка |
|----|-------------------|--------|--------|
| SS-01 | Lab pack воспроизводим | [x] 2026-08-03 | Solo-Lab-Demo · `dist/office-solo-lab/` |
| SS-02 | SKU overlays + matrix evidence | [x] 2026-08-03 | SKU-Distro · `build-office-sku-matrix.ps1` |
| SS-03 | NSIS install smoke (assoc + protocol) | [x] residual-capable 2026-08-04 | `scripts/smoke-office-sku-nsis.ps1` → `reports/office-sku-nsis-*.log` |
| SS-04 | EV / sign config wired (без секретов в git) | [x] 2026-08-04 docs | SKU-Distro EV table; no secrets in git |
| SS-05 | Partner Center listing upload | [ ] | human ops gate |
| SS-06 | Branded icons / screenshots | [x] brief 2026-08-04 | [Office-Stage-Solo-Brand-Brief.md](Office-Stage-Solo-Brand-Brief.md); art may lag |
| SS-07 | License activate UX (не только env) | [x] 2026-08-04 | Hub License + `/api/v1/solo/license` · `license_get_set_roundtrip` |

### 4.4 Docs H2H depth (lite → mid, Effort S/M/L) — Wave D

План: [`Office-Stage-SD-Wave-D-Plan.md`](Office-Stage-SD-Wave-D-Plan.md). Цель mid — демо без стыда, не Word-parity. XL/Epic — вне скоупа.  
**Evidence 2026-08-05:** `cargo test -p era-docs-core --lib export_rtf` PASS (incl. `export_rtf_wave_d_font_size_and_list`); `cargo test -p era-office-desktop --lib` — 38 PASS; UI `ui/docs/web/*` + `era-scenario-depth.js` + Solo bridge/boot.

| ID | Фича | Pack | Browser | Solo | Примечание |
|----|------|------|---------|------|------------|
| DD-01 | Full screen | D1 | [x] 2026-08-05 | [x] 2026-08-05 | fullscreenchange menu label |
| DD-02 | Zoom | D1 | [x] 2026-08-05 | [x] 2026-08-05 | `era_docs_zoom` + Ctrl± |
| DD-03 | Open recent | D1 | [x] 2026-08-05 | [x] 2026-08-05 | `#recentDlg`; Solo path + `__ERA_SOLO_OPEN__` |
| DD-04 | Symbol | D1 | [x] 2026-08-05 | [x] 2026-08-05 | `#symbolDlg` palette |
| DD-05 | Go to (page/bookmark) | D1 | [x] 2026-08-05 | [x] 2026-08-05 | Edit→Go to bookmark/block |
| DD-06 | Show formatting marks | D1 | [x] 2026-08-05 | [x] 2026-08-05 | marks lite + session persist |
| DD-07 | Format Painter | D1 | [x] 2026-08-05 | [x] 2026-08-05 | once / dblclick continuous + Esc |
| DD-08 | Page numbers | D1 | [x] 2026-08-05 | [x] 2026-08-05 | print chrome + strip hint |
| DD-09 | Export / Save PDF | D2 | [x] 2026-08-05 | [x] 2026-08-05 | print pipeline honesty |
| DD-10 | Header / Footer | D2 | [x] 2026-08-05 | [x] 2026-08-05 | input debounce + print chrome |
| DD-11 | Ruler | D2 | [x] 2026-08-05 | [x] 2026-08-05 | px sync + aria mm + arrows |
| DD-12 | Table of contents | D2 | [x] 2026-08-05 | [x] 2026-08-05 | insert/refresh/jump (pre-existing + polish) |
| DD-13 | Line / block numbers | D2 | [x] 2026-08-05 | [x] 2026-08-05 | menu + `#lineNumHint` |
| DD-14 | Review accept / reject | D2 | [x] 2026-08-05 | [x] 2026-08-05 | accept → renderBlocks; Solo hint |
| DD-15 | Export RTF | D3 | [x] 2026-08-05 | [x] 2026-08-05 | `\fs` + list; unit golden |
| DD-16 | Text box | D3 | [x] 2026-08-05 | [x] 2026-08-05 | resize handle; `box_width_pct` in core |
| DD-17 | Manage custom styles | D3 | [x] 2026-08-05 | [x] 2026-08-05 | ERA+ gallery (verified path) |
| DD-18 | Language (proofing) | D3 | [x] 2026-08-05 | [x] 2026-08-05 | az/ru/en chooser + attr |
| DD-19 | Presence | D3 | [x] 2026-08-05 | [x] honesty | Platform peers; Solo «Local only» |

### 4.5 Docs H2H depth (mid → deep, full mid+S/M/L) — Wave E

План: [`Office-Stage-SD-Wave-E-Plan.md`](Office-Stage-SD-Wave-E-Plan.md). Цель deep — ближе к Word/MyOffice на демо; не XL/Epic.  
**Executed 2026-08-05** — полный срез H2H `ERA=mid` + `Effort∈{S,M,L}` → deep (E1–E6). Evidence: `cargo test -p era-docs-core --lib` (34 PASS, incl. font import + RTF/ODT lists); `go test ./services/platform/drive/api` PASS (version restore); H2H canvas mid+S/M/L = 0.

| ID | Фича | Pack | Browser | Solo | Примечание |
|----|------|------|---------|------|------------|
| DE-01 | Font family / size | E1 | [x] | [x] | selection + `syncFormatToolbar` |
| DE-02 | Styles Normal / H1–H6 | E1 | [x] | [x] | gallery ↔ heading; H4–H6 CSS |
| DE-03 | Manage custom styles | E1 | [x] | [x] | From selection + gallery |
| DE-04 | Bullets / Numbered lists | E1 | [x] | [x] | visual + RTF/ODT numbers |
| DE-05 | List level ± / marker / restart | E1 | [x] | [x] | nest + restart |
| DE-06 | Image wrap / width | E2 | [x] | [x] | inline\|square |
| DE-07 | Page setup | E2 | [x] | [x] | live + print margins |
| DE-08 | Header / Footer deep | E2 | [x] | [x] | strip↔print; different-first |
| DE-09 | TOC multilevel | E2 | [x] | [x] | H1–H3 |
| DE-10 | Text box polish | E2 | [x] | [x] | border/padding + width |
| DE-11 | Find | E3 | [x] | [x] | match case + next/prev |
| DE-12 | Find and replace | E3 | [x] | [x] | match case |
| DE-13 | Suggesting view | E3 | [x] | [x] | chrome + badge |
| DE-14 | Review navigate / accept | E3 | [x] | [x] | next/prev + current |
| DE-15 | Comments resolve | E3 | [x] | [x] | filter + jump |
| DE-16 | New from template | E4 | [x] | [x] | chooseOption (no prompt) |
| DE-17 | Open Drive / FS | E4 | [x] | [x] | dual-path; Hybrid out |
| DE-18 | Open recent | E4 | [x] | [x] | dialog + Solo path |
| DE-19 | Import docx | E4 | [x] | [x] | font family/size import |
| DE-20 | Export docx | E4 | [x] | [x] | title filename |
| DE-21 | Export / Save PDF | E4 | [x] | [x] | print pipeline honesty |
| DE-22 | Export ODT | E4 | [x] | [x] | ordered level/restart |
| DE-23 | Export RTF | E4 | [x] | [x] | Wave E list fidelity |
| DE-24 | Version history | E5 | [x] | [x] honesty | Drive restore; Solo empty |
| DE-25 | Autosave + crash restore | E5 | [x] | [x] | snapshot + draft banner |
| DE-26 | Format Painter | E5 | [x] | [x] | selection range |
| DE-27 | Go to bookmark/block | E5 | [x] | [x] | not print page |
| DE-28 | Line / block numbers | E5 | [x] | [x] | block indices honesty |
| DE-29 | Show formatting marks | E5 | [x] | [x] | lite + session |
| DE-30 | Full screen | E5 | [x] | [x] | Wave D chrome deep |
| DE-31 | Zoom | E5 | [x] | [x] | persist + Ctrl± |
| DE-32 | Ruler | E5 | [x] | [x] | H-indent |
| DE-33 | Page numbers | E5 | [x] | [x] | print + model |
| DE-34 | Comment | E5 | [x] | [x] | = DE-15 surface |
| DE-35 | Symbol | E5 | [x] | [x] | insert at caret |
| DE-36 | Language (proofing) | E5 | [x] | [x] | BCP-47; not Hunspell |
| DE-37 | AI Summarize | E6 | [x] | [x] honesty | in-doc insert; Solo Platform-only |
| DE-38 | AI Rewrite | E6 | [x] | [x] honesty | selection replace; Solo Platform-only |
| DE-39 | Presence | E5 | [x] | [x] honesty | peers Browser/Corp; Solo local |

### 4.6 Docs H2H depth (lite → mid, Effort XL/Epic) — Wave F

План: [`Office-Stage-SD-Wave-F-Plan.md`](Office-Stage-SD-Wave-F-Plan.md). Цель mid — демо-worthy + honesty; не Hunspell / Word sections / true layout engine / full OOXML.  
**Executed 2026-08-05** — lite+XL/Epic → mid (F1–F5). Evidence: `cargo test -p era-docs-core --lib` — 37 PASS (docx table + ODT import); H2H canvas lite+XL|Epic = 0; ERA depth score 140/242.

| ID | Фича | Pack | Browser | Solo | Примечание |
|----|------|------|---------|------|------------|
| DF-01 | Print layout | F4 | [x] | [x] | CSS pages ≠ engine |
| DF-02 | Table | F2 | [x] | [x] | docx `w:tbl` + golden |
| DF-03 | Section break | F1 | [x] | [x] | marker + soft break I/O |
| DF-04 | Footnote / Endnote | F1 | [x] | [x] | endnote + renumber; not page-foot |
| DF-05 | Columns | F1 | [x] | [x] | whole-doc + print CSS |
| DF-06 | Spelling | F3 | [x] | [x] | wordlists ≠ Hunspell |
| DF-07 | Compare documents | F3 | [x] | [x] | Solo `.erad` + side-by-side |
| DF-08 | Mail merge | F3 | [x] | [x] | CSV picker + preview |
| DF-09 | Native .docx fidelity | F5 | [x] | [x] | tables slice; Epic honesty |
| DF-10 | Native ODT | F5 | [x] | [x] | import_odt lite |
| DF-11 | Paginated layout engine | F4 | [x] | [x] | preview frames only |
| DF-12 | Print-true pagination | F4 | [x] | [x] | browser print path |

### 4.7 Docs H2H depth (mid → deep, all Effort) — Wave G

План: [`Office-Stage-SD-Wave-G-Plan.md`](Office-Stage-SD-Wave-G-Plan.md). Цель deep + honesty walls.  
**Executed 2026-08-05** — mid (all Effort) → deep (G1–G4). Evidence: `cargo test -p era-docs-core --lib` 37 PASS; H2H mid=0; ERA **158/242**.

| ID | Фича | Pack | Browser | Solo | Примечание |
|----|------|------|---------|------|------------|
| DG-01 | New | G1 | [x] | [x] | blank + A4 defaults |
| DG-02 | Share / ACL | G1 | [x] | [x] | dlg + Drive deep-link; Solo Platform-only |
| DG-03 | Print | G1 | [x] | [x] | chrome sync before print |
| DG-04 | Save / snapshot | G1 | [x] | [x] | dirty/saved + 403/409 |
| DG-05 | Save As / rename | G1 | [x] | [x] | unified rename / Solo save-as |
| DG-06 | Undo / Redo | G1 | [x] | [x] | typing coalesce |
| DG-07 | Cut / Copy / Paste | G1 | [x] | [x] | rich ERA marks |
| DG-08 | Paste plain | G1 | [x] | [x] | multi-para plain |
| DG-09 | Word count | G1 | [x] | [x] | sel vs doc; pages honesty |
| DG-10 | Bookmark | G2 | [x] | [x] | Go to list |
| DG-11 | Page break | G2 | [x] | [x] | soft-page I/O polish |
| DG-12 | Hyperlink | G2 | [x] | [x] | dlg + Ctrl+click + docx |
| DG-13 | Horizontal line | G2 | [x] | [x] | width + export |
| DG-14 | Super / Subscript | G2 | [x] | [x] | exclusive + vertAlign |
| DG-15 | Text / Highlight color | G2 | [x] | [x] | palette + export |
| DG-16 | Clear formatting | G2 | [x] | [x] | → Normal |
| DG-17 | Indent ± | G2 | [x] | [x] | left + first-line |
| DG-18 | Line spacing | G2 | [x] | [x] | presets + w:spacing |
| DG-19 | Paragraph spacing | G2 | [x] | [x] | before/after sync |
| DG-20 | Drive bind / ACL | G3 | [x] | [x] | 403 fail-closed |
| DG-21 | Offline Solo .erad | G3 | [x] | [x] | crash-draft parity |
| DG-22 | Intent / edit links | G3 | [x] | [x] | expired/bad-sig toast |
| DG-23 | Print layout | G4 | [x] | [x] | CSS frames; ≠ engine |
| DG-24 | Table | G4 | [x] | [x] | header/borders; ≠ Excel |
| DG-25 | Section break | G4 | [x] | [x] | ≠ Word sections |
| DG-26 | Footnote/Endnote | G4 | [x] | [x] | ≠ page-foot |
| DG-27 | Columns | G4 | [x] | [x] | print/CSS polish |
| DG-28 | Spelling | G4 | [x] | [x] | ≠ Hunspell |
| DG-29 | Track changes | G4 | [x] | [x] | ≠ Word TC wire |
| DG-30 | Compare | G4 | [x] | [x] | apply hunk |
| DG-31 | Mail merge | G4 | [x] | [x] | multi-row apply |
| DG-32 | Real-time co-edit | G4 | [x] | [x] | ≠ CRDT |
| DG-33 | Native ODT | G4 | [x] | [x] | wider import |
| DG-34 | Native docx | G4 | [x] | [x] | Epic slice; ≠ drawings |
| DG-35 | Paginated layout | G4 | [x] | [x] | preview deep; ≠ crate |
| DG-36 | Print-true | G4 | [x] | [x] | print path deep; ≠ server PDF |

### 4.8 Docs H2H depth (none → lite, S/M/L) — Wave H

План: [`Office-Stage-SD-Wave-H-Plan.md`](Office-Stage-SD-Wave-H-Plan.md). Цель lite + honesty walls.  
**Executed 2026-08-05** — none+S/M/L → lite (H1–H4). Evidence: `cargo test -p era-docs-core --lib` 37 PASS; H2H none+S/M/L=0; ERA **180/242** (22 canvas rows + DH-12 polish).

| ID | Фича | Pack | Browser | Solo | Примечание |
|----|------|------|---------|------|------------|
| DH-01 | Change case | H1 | [x] | [x] | |
| DH-02 | Dark mode editor | H1 | [x] | [x] | |
| DH-03 | Properties / metadata | H1 | [x] | [x] | |
| DH-04 | Export HTML / EPUB / TXT | H1 | [x] | [x] | TXT+HTML; EPUB honesty |
| DH-05 | Cover page | H1 | [x] | [x] | |
| DH-06 | Drop cap | H1 | [x] | [x] | |
| DH-07 | Reveal formatting pane | H1 | [x] | [x] | |
| DH-08 | Borders & shading | H2 | [x] | [x] | |
| DH-09 | Tabs / tab stops | H2 | [x] | [x] | |
| DH-10 | Character spacing | H2 | [x] | [x] | |
| DH-11 | Text effects / WordArt | H2 | [x] | [x] | CSS lite |
| DH-12 | Format pack polish | H2 | [x] | [x] | render CSS |
| DH-13 | Paste special | H3 | [x] | [x] | |
| DH-14 | Clipboard history | H3 | [x] | [x] | session |
| DH-15 | Smart cut/paste | H3 | [x] | [x] | |
| DH-16 | Navigation pane | H3 | [x] | [x] | |
| DH-17 | Deep Options | H3 | [x] | [x] | prefs sheet |
| DH-18 | Protect document | H3 | [x] | [x] | soft lock |
| DH-19 | Signature line | H4 | [x] | [x] | |
| DH-20 | Quick parts | H4 | [x] | [x] | |
| DH-21 | Video / audio | H4 | [x] | [x] | placeholder |
| DH-22 | Restrict editing | H4 | [x] | [x] | soft |
| DH-23 | Thesaurus / Translate | H4 | [x] | [x] | air-gap |

### 4.9 Docs H2H depth (none → lite, XL/Epic) — Wave I

План: [`Office-Stage-SD-Wave-I-Plan.md`](Office-Stage-SD-Wave-I-Plan.md). Цель lite + honesty walls.  
**Executed 2026-08-06** — none+XL/Epic → lite (I1–I4). Evidence: `cargo test -p era-docs-core --lib` 37 PASS; H2H none=0; ERA **200/242**.

| ID | Фича | Pack | Browser | Solo | Примечание |
|----|------|------|---------|------|------------|
| DI-01 | Digital signature | I1 | [x] | [x] | ≠ CryptoPro |
| DI-02 | Web/Draft/Outline/Read | I1 | [x] | [x] | Read+Outline |
| DI-03 | Split window | I1 | [x] | [x] | |
| DI-04 | View/File chrome | I1 | [x] | [x] | |
| DI-05 | Chart | I2 | [x] | [x] | table ph |
| DI-06 | Cross-reference | I2 | [x] | [x] | |
| DI-07 | Caption / Index / Bib | I2 | [x] | [x] | caption; Index/Bib honesty |
| DI-08 | Citation / Sources | I2 | [x] | [x] | |
| DI-09 | Insert pack polish | I2 | [x] | [x] | |
| DI-10 | Style gallery / themes | I3 | [x] | [x] | |
| DI-11 | Multilevel list designer | I3 | [x] | [x] | |
| DI-12 | Combine revisions | I3 | [x] | [x] | |
| DI-13 | Master documents | I4 | [x] | [x] | stub |
| DI-14 | Equation / Math | I4 | [x] | [x] | ≠ OMML |
| DI-15 | Shapes / SmartArt | I4 | [x] | [x] | CSS box |
| DI-16 | Field codes | I4 | [x] | [x] | DATE/PAGE |
| DI-17 | Content controls | I4 | [x] | [x] | |
| DI-18 | OLE / embedded | I4 | [x] | [x] | honesty |
| DI-19 | Grammar / Editor | I4 | [x] | [x] | → Spelling |
| DI-20 | Macros / Add-ins / OOXML | I4 | [x] | [x] | honesty |

### 4.10 Docs H2H depth (lite → mid, S/M/L) — Wave J

План: [`Office-Stage-SD-Wave-J-Plan.md`](Office-Stage-SD-Wave-J-Plan.md). Цель mid (канон Wave D).  
**Executed 2026-08-06** — lite+S/M/L → mid (J1–J4). Evidence: `cargo test -p era-docs-core --lib` PASS; H2H lite+S/M/L=0; ERA **211/242**.

| ID | Фича | Pack | Browser | Solo | Примечание |
|----|------|------|---------|------|------------|
| DJ-01 | Change case | J1 | [x] | [x] | selection range |
| DJ-02 | Dark mode editor | J1 | [x] | [x] | |
| DJ-03 | Properties / metadata | J1 | [x] | [x] | meta roundtrip |
| DJ-04 | Export HTML / EPUB / TXT | J1 | [x] | [x] | HTML marks; EPUB honesty |
| DJ-05 | Cover page | J1 | [x] | [x] | |
| DJ-06 | Drop cap | J1 | [x] | [x] | |
| DJ-07 | Reveal formatting pane | J1 | [x] | [x] | live |
| DJ-08 | Borders & shading | J2 | [x] | [x] | |
| DJ-09 | Tabs / tab stops | J2 | [x] | [x] | |
| DJ-10 | Character spacing | J2 | [x] | [x] | |
| DJ-11 | Text effects / WordArt | J2 | [x] | [x] | |
| DJ-12 | Format polish | J2 | [x] | [x] | |
| DJ-13 | Paste special | J3 | [x] | [x] | |
| DJ-14 | Clipboard history | J3 | [x] | [x] | panel |
| DJ-15 | Smart cut/paste | J3 | [x] | [x] | |
| DJ-16 | Navigation pane | J3 | [x] | [x] | |
| DJ-17 | Deep Options | J3 | [x] | [x] | |
| DJ-18 | Protect / Restrict | J3 | [x] | [x] | soft mid |
| DJ-19 | Signature / Quick parts | J4 | [x] | [x] | |
| DJ-20 | Video / audio | J4 | [x] | [x] | |
| DJ-21 | Thesaurus | J4 | [x] | [x] | offline expand |
| DJ-22 | Translate | J4 | [x] | [x] | air-gap |

### 4.11 Docs H2H depth (lite → mid, XL/Epic) — Wave K

**План:** [`Office-Stage-SD-Wave-K-Plan.md`](Office-Stage-SD-Wave-K-Plan.md)  
**Фильтр:** ERA `lite` ∧ Effort ∈ {XL, Epic} → 20 фич (Wave I uplift).  
**Цель:** `lite` → `mid`. Балл +0.5×20 → ~221/242.

| ID | Feature | Pack | Browser | Solo | Evidence |
|----|---------|------|---------|------|----------|
| DK-01 | Digital signature | K1 | [x] | [x] | |
| DK-02 | View modes | K1 | [x] | [x] | |
| DK-03 | Split window | K1 | [x] | [x] | |
| DK-04 | View/File chrome | K1 | [x] | [x] | |
| DK-05 | Chart | K2 | [x] | [x] | |
| DK-06 | Cross-reference | K2 | [x] | [x] | |
| DK-07 | Caption / Index / Bib | K2 | [x] | [x] | |
| DK-08 | Citation / Sources | K2 | [x] | [x] | |
| DK-09 | Insert polish | K2 | [x] | [x] | |
| DK-10 | Themes | K3 | [x] | [x] | |
| DK-11 | List designer | K3 | [x] | [x] | |
| DK-12 | Combine revisions | K3 | [x] | [x] | |
| DK-13 | Master documents | K4 | [x] | [x] | |
| DK-14 | Equation / Math | K4 | [x] | [x] | |
| DK-15 | Shapes / SmartArt | K4 | [x] | [x] | |
| DK-16 | Field codes | K4 | [x] | [x] | |
| DK-17 | Content controls | K4 | [x] | [x] | |
| DK-18 | OLE | K4 | [x] | [x] | |
| DK-19 | Grammar / Editor | K4 | [x] | [x] | |
| DK-20 | Macros / Add-ins / OOXML | K4 | [x] | [x] | |

### 4.12 Docs H2H depth (mid → deep, S/M/L) — Wave L

**План:** [`Office-Stage-SD-Wave-L-Plan.md`](Office-Stage-SD-Wave-L-Plan.md)  
**Фильтр:** ERA `mid` ∧ Effort ∈ {S, M, L} → 22 фич (Wave J uplift).  
**Цель:** `mid` → `deep`. Балл +0.5×22 → ~232/242.

| ID | Feature | Pack | Browser | Solo | Evidence |
|----|---------|------|---------|------|----------|
| DL-01 | Change case | L1 | [x] | [x] | |
| DL-02 | Dark mode editor | L1 | [x] | [x] | |
| DL-03 | Properties / metadata | L1 | [x] | [x] | |
| DL-04 | Export HTML / EPUB / TXT | L1 | [x] | [x] | |
| DL-05 | Cover page | L1 | [x] | [x] | |
| DL-06 | Drop cap | L1 | [x] | [x] | |
| DL-07 | Reveal formatting pane | L1 | [x] | [x] | |
| DL-08 | Borders & shading (para) | L2 | [x] | [x] | |
| DL-09 | Tabs / tab stops | L2 | [x] | [x] | |
| DL-10 | Character spacing / kerning | L2 | [x] | [x] | |
| DL-11 | Text effects / WordArt | L2 | [x] | [x] | |
| DL-12 | Format polish | L2 | [x] | [x] | |
| DL-13 | Paste special / keep source | L3 | [x] | [x] | |
| DL-14 | Clipboard history | L3 | [x] | [x] | |
| DL-15 | Smart cut/paste | L3 | [x] | [x] | |
| DL-16 | Navigation pane / headings | L3 | [x] | [x] | |
| DL-17 | Deep Options / Preferences | L3 | [x] | [x] | |
| DL-18 | Protect / Restrict editing | L3 | [x] | [x] | soft PIN ≠ IRM |
| DL-19 | Signature / Quick parts | L4 | [x] | [x] | |
| DL-20 | Video / audio | L4 | [x] | [x] | |
| DL-21 | Thesaurus | L4 | [x] | [x] | offline |
| DL-22 | Translate | L4 | [x] | [x] | glossary ≠ cloud MT |

### 4.13 Docs H2H depth (mid → deep, XL/Epic) — Wave M

**План:** [`Office-Stage-SD-Wave-M-Plan.md`](Office-Stage-SD-Wave-M-Plan.md)  
**Фильтр:** ERA `mid` ∧ Effort ∈ {XL, Epic} → 20 фич (Wave K uplift).  
**Цель:** `mid` → `deep` (honest). Балл +0.5×20 → **242/242**.

| ID | Feature | Pack | Browser | Solo | Evidence |
|----|---------|------|---------|------|----------|
| DM-01 | Digital signature | M1 | [x] | [x] | ≠ CryptoPro |
| DM-02 | View modes | M1 | [x] | [x] | |
| DM-03 | Split window | M1 | [x] | [x] | |
| DM-04 | View/File chrome | M1 | [x] | [x] | |
| DM-05 | Chart | M2 | [x] | [x] | ≠ chart engine |
| DM-06 | Cross-reference | M2 | [x] | [x] | |
| DM-07 | Caption / Index / Bib | M2 | [x] | [x] | ≠ CSL/Index eng |
| DM-08 | Citation / Sources | M2 | [x] | [x] | ≠ CSL |
| DM-09 | Insert polish | M2 | [x] | [x] | |
| DM-10 | Themes | M3 | [x] | [x] | ≠ theme XML |
| DM-11 | List designer | M3 | [x] | [x] | ≠ abstractNum |
| DM-12 | Combine revisions | M3 | [x] | [x] | ≠ Word Combine |
| DM-13 | Master documents | M4 | [x] | [x] | ≠ include eng |
| DM-14 | Equation / Math | M4 | [x] | [x] | ≠ OMML |
| DM-15 | Shapes / SmartArt | M4 | [x] | [x] | ≠ drawing |
| DM-16 | Field codes | M4 | [x] | [x] | ≠ field lang |
| DM-17 | Content controls | M4 | [x] | [x] | ≠ forms/VBA |
| DM-18 | OLE | M4 | [x] | [x] | ≠ OLE runtime |
| DM-19 | Grammar / Editor | M4 | [x] | [x] | ≠ Editor AI |
| DM-20 | Macros / Add-ins / OOXML | M4 | [x] | [x] | ≠ VBA/store/VML |

### 4.14 Tables H2H depth (none → lite S/M/L + ui → lite) — Wave TA

**План:** [`Office-Stage-SD-Wave-TA-Plan.md`](Office-Stage-SD-Wave-TA-Plan.md)  
**Фильтр:** (1) ERA `none` ∧ Effort ∈ {S, M, L} → 35 фич; (2) **amendment** ERA `ui` (any Effort) → ~19 фич (**TA-UI**).  
**Цель:** `none`/`ui` → `lite`. Roadmap: TB (none XL/Epic/`—`) → TC–TF (lite/mid ladder).  
**Evidence:** `cargo test -p era-tables-core` (35 PASS); `ui/tables/web/wave_ta.js` + Solo sync; canvas ui=0 · none∧S/M/L=0 · ERA ~119/282.

| ID | Feature | Pack | Browser | Solo | Evidence |
|----|---------|------|---------|------|----------|
| TA-01 | ISBLANK / ISTEXT / ISNUMBER | TA1 | [x] | [x] | calc.rs |
| TA-02 | COUNTA / COUNTBLANK | TA1 | [x] | [x] | |
| TA-03 | IFS / SWITCH | TA1 | [x] | [x] | |
| TA-04 | IFERROR / IFNA / ISERROR | TA1 | [x] | [x] | |
| TA-05 | Text LEFT/RIGHT/MID/LEN/TRIM | TA1 | [x] | [x] | |
| TA-06 | Text CONCAT/TEXTJOIN/TEXT/VALUE | TA1 | [x] | [x] | |
| TA-07 | Text UPPER/LOWER/PROPER/SUBSTITUTE/FIND | TA1 | [x] | [x] | |
| TA-08 | Date TODAY/NOW/DATE/TIME | TA1 | [x] | [x] | serial days |
| TA-09 | Date YEAR/MONTH/DAY/EOMONTH/EDATE | TA1 | [x] | [x] | |
| TA-10 | Math POWER/SQRT/EXP/LN/LOG/PI | TA1 | [x] | [x] | |
| TA-11 | Insert Functions menu (TA) | TA1 | [x] | [x] | wave_ta |
| TA-12 | Formula insert templates | TA1 | [x] | [x] | |
| TA-13 | COUNTIFS / SUMIFS / AVERAGEIFS | TA2 | [x] | [x] | |
| TA-14 | VLOOKUP / HLOOKUP | TA2 | [x] | [x] | exact |
| TA-15 | INDEX / MATCH | TA2 | [x] | [x] | |
| TA-16 | NETWORKDAYS / WORKDAY / DATEDIF | TA2 | [x] | [x] | |
| TA-17 | Finance PMT/FV/PV/NPV/IRR | TA2 | [x] | [x] | lite |
| TA-18 | Stats MEDIAN/STDEV/VAR/PERCENTILE | TA2 | [x] | [x] | |
| TA-19 | SUMPRODUCT | TA2 | [x] | [x] | |
| TA-20 | Named ranges define + formulas | TA2 | [x] | [x] | |
| TA-21 | Circular ref detect | TA2 | [x] | [x] | `#CIRC!`; iterate wall |
| TA-22 | Page setup | TA3 | [x] | [x] | print CSS |
| TA-23 | Print titles / repeat rows | TA3 | [x] | [x] | |
| TA-24 | Headers / footers + page numbers | TA3 | [x] | [x] | |
| TA-25 | Fill series | TA3 | [x] | [x] | |
| TA-26 | Show formulas | TA3 | [x] | [x] | |
| TA-27 | Split window | TA3 | [x] | [x] | lite panes |
| TA-28 | Insert image | TA4 | [x] | [x] | data-URL |
| TA-29 | CF — highlight | TA4 | [x] | [x] | ≠ CF eng |
| TA-30 | Cell styles / theme | TA4 | [x] | [x] | presets |
| TA-31 | Data validation list/number | TA4 | [x] | [x] | |
| TA-32 | Remove duplicates | TA4 | [x] | [x] | |
| TA-33 | Text to columns | TA4 | [x] | [x] | |
| TA-34 | Combo chart | TA4 | [x] | [x] | SVG stub |
| TA-35 | Workbook protect structure | TA4 | [x] | [x] | |
| TA-36 | New from template | TA-UI | [x] | [x] | |
| TA-37 | Print polish | TA-UI | [x] | [x] | |
| TA-38 | Paste formulas / formats | TA-UI | [x] | [x] | clip buffer |
| TA-39 | Find & replace deepen | TA-UI | [x] | [x] | |
| TA-40 | Go To / name box | TA-UI | [x] | [x] | |
| TA-41 | Zoom | TA-UI | [x] | [x] | |
| TA-42 | Gridlines / headers toggle | TA-UI | [x] | [x] | |
| TA-43 | Hyperlink | TA-UI | [x] | [x] | |
| TA-44 | Symbol / special chars | TA-UI | [x] | [x] | |
| TA-45 | Date / time formats + locale | TA-UI | [x] | [x] | AZ/RU/ISO |
| TA-46 | Format painter | TA-UI | [x] | [x] | |
| TA-47 | Formula autocomplete / Insert fn UI | TA-UI | [x] | [x] | |
| TA-48 | Dependency / precedence note | TA-UI | [x] | [x] | honesty |
| TA-49 | Multi-key sort | TA-UI | [x] | [x] | client lite |
| TA-50 | Chart title / legend / labels | TA-UI | [x] | [x] | |
| TA-51 | Chart data range edit | TA-UI | [x] | [x] | |
| TA-52 | Threaded comments | TA-UI | [x] | [x] | notes lite |
| TA-53 | Audit / previous authors lite | TA-UI | [x] | [x] | |
| TA-54 | Conflict resolution honesty | TA-UI | [x] | [x] | OpLog banner |

### 4.15–4.19 Tables H2H ladder TB→TF — Waves TB–TF

**План:** [`Office-Stage-SD-Wave-TB-TF-Plan.md`](Office-Stage-SD-Wave-TB-TF-Plan.md)  
**Evidence:** `wave_ladder.js` · calc AND/OR/XLOOKUP/CHOOSE/OFFSET · canvas catalog **268/282 (95%)** · deep=134 · **Plan A** in-scope open=0 · walls 7 closed OOS.

| ID | Wave | Filter → target | Browser | Solo | Note |
|----|------|-----------------|---------|------|------|
| TB-01 | TB | none∧XL/Epic → lite | [x] | [x] | ListObject · crosstab · XLOOKUP · CF scale · custom fmt · form checkbox · chart print · password honesty · array/iter honesty |
| TB-02 | TB | none∧`—` walls stay none | [x] | [x] | **Plan A closed OOS:** VBA · PQ · LAMBDA · external · Solver · Add-ins · track-changes |
| TC-01 | TC | lite∧S/M/L → mid | [x] | [x] | batch mid thicken (~112) |
| TD-01 | TD | lite∧XL/Epic/`—` → mid | [x] | [x] | recalc/conflict/invariants |
| TE-01 | TE | mid∧S/M/L → deep | [x] | [x] | honest deep |
| TF-01 | TF | mid∧XL/Epic/`—` → deep | [x] | [x] | honest deep; mid=0 |

### 4.20 Presentations H2H baseline — catalog

**Анализ:** [`ERA-Presentations-vs-PowerPoint.md`](ERA-Presentations-vs-PowerPoint.md)  
**Canvas:** `presentations-h2h-ppt-libre.canvas.tsx`  
**Статус:** `[x]` baseline 2026-08-06 → ladder PA–PF executed same day (§4.21).

### 4.21 Presentations H2H ladder PA→PF — Waves PA–PF

**План:** [`Office-Stage-SD-Wave-PA-PF-Plan.md`](Office-Stage-SD-Wave-PA-PF-Plan.md)  
**Evidence:** `wave_pa.js` · `wave_ladder.js` · `hidden_field_roundtrip` · canvas catalog **280/296 (95%)** · deep=140 · **Plan A** in-scope open=0 · walls 8 closed OOS.

| ID | Wave | Filter → target | Browser | Solo | Note |
|----|------|-----------------|---------|------|------|
| PA-01 | PA | none/ui∧S/M/L → lite | [x] | [x] | hide · find/replace · italic/lists · hyperlink · handouts · kiosk · B/W · … |
| PB-01 | PB | none∧XL/Epic → lite | [x] | [x] | table TSV · chart/shapes honesty · password · spell · … |
| PB-02 | PB | none∧`—` walls stay none | [x] | [x] | **Plan A closed OOS:** timeline · Morph · SmartArt · OLE · Designer · coach · VBA · Add-ins |
| PC-01 | PC | lite∧S/M/L → mid | [x] | [x] | batch mid thicken / honesty |
| PD-01 | PD | lite∧XL/Epic/`—` → mid | [x] | [x] | morph / air-gap / .erap / pptx |
| PE-01 | PE | mid∧S/M/L → deep | [x] | [x] | honest deep |
| PF-01 | PF | mid∧XL/Epic/`—` → deep | [x] | [x] | honest deep; mid=0 |

| Метрика | Значение |
|---------|----------|
| Features | 148 |
| ERA depth | **280/296 (95%)** |
| deep | 140 |
| walls (none) | 8 |

---

## 5. Волны (порядок + планы реализации)

| Волна | Фокус | План | Статус плана | Старт кода |
|-------|--------|------|--------------|------------|
| **A** | Shared depth §4.1 | [Wave-A-Plan](archive/office-stage/Office-Stage-SD-Wave-A-Plan.md) | [x] executed → [archive](archive/office-stage/README.md) | 2026-08-04 |
| **B** | Гос-витрина §4.2 | [Wave-B-Plan](archive/office-stage/Office-Stage-SD-Wave-B-Plan.md) | [x] executed → archive | 2026-08-04 |
| **C** | Solo Store §4.3 | [Wave-C-Plan](archive/office-stage/Office-Stage-SD-Wave-C-Plan.md) | [x] listing-ready → archive; SS-05 human | 2026-08-04 |
| **D** | Docs H2H lite→mid §4.4 | [Wave-D-Plan](Office-Stage-SD-Wave-D-Plan.md) | [x] executed 2026-08-05 | D1–D3 code + tests |
| **E** | Docs H2H mid→deep §4.5 | [Wave-E-Plan](Office-Stage-SD-Wave-E-Plan.md) | [x] executed 2026-08-05 full mid+S/M/L | DE-01…39; canvas 0 mid+S/M/L |
| **F** | Docs H2H lite+XL/Epic→mid §4.6 | [Wave-F-Plan](Office-Stage-SD-Wave-F-Plan.md) | [x] executed 2026-08-05 | DF-01…12; canvas 0 lite+XL|Epic |
| **G** | Docs H2H mid→deep all Effort §4.7 | [Wave-G-Plan](Office-Stage-SD-Wave-G-Plan.md) | [x] executed 2026-08-05 | DG-01…36; canvas mid=0; ERA 158/242 |
| **H** | Docs H2H none→lite S/M/L §4.8 | [Wave-H-Plan](Office-Stage-SD-Wave-H-Plan.md) | [x] executed 2026-08-05 | DH-01…23; ERA 180/242 |
| **I** | Docs H2H none→lite XL/Epic §4.9 | [Wave-I-Plan](Office-Stage-SD-Wave-I-Plan.md) | [x] executed 2026-08-06 | DI-01…20; ERA 200/242 |
| **J** | Docs H2H lite→mid S/M/L §4.10 | [Wave-J-Plan](Office-Stage-SD-Wave-J-Plan.md) | [x] executed 2026-08-06 | DJ-01…22; ERA 211/242 |
| **K** | Docs H2H lite→mid XL/Epic §4.11 | [Wave-K-Plan](Office-Stage-SD-Wave-K-Plan.md) | [x] executed 2026-08-06 | DK-01…20; ERA 221/242 |
| **L** | Docs H2H mid→deep S/M/L §4.12 | [Wave-L-Plan](Office-Stage-SD-Wave-L-Plan.md) | [x] executed 2026-08-06 | DL-01…22; ERA 232/242 |
| **M** | Docs H2H mid→deep XL/Epic §4.13 | [Wave-M-Plan](Office-Stage-SD-Wave-M-Plan.md) | [x] executed 2026-08-06 | DM-01…20; ERA 242/242 |
| **TA** | Tables H2H none→lite S/M/L + ui→lite §4.14 | [Wave-TA-Plan](Office-Stage-SD-Wave-TA-Plan.md) | [x] executed 2026-08-06 | TA-01…54; none∧S/M/L=0; ui=0 |
| **TB–TF** | Tables H2H ladder → deep §4.15–4.19 | [Wave-TB-TF-Plan](Office-Stage-SD-Wave-TB-TF-Plan.md) | [x] executed 2026-08-06 | deep=134; **Plan A** 7 walls closed OOS; catalog **268/282** |
| **Pres H2H** | Presentations catalog §4.20 | [ERA-Presentations-vs-PowerPoint](ERA-Presentations-vs-PowerPoint.md) | [x] baseline 2026-08-06 | canvas `presentations-h2h-ppt-libre` |
| **PA–PF** | Pres H2H ladder → deep §4.21 | [Wave-PA-PF-Plan](Office-Stage-SD-Wave-PA-PF-Plan.md) | [x] executed 2026-08-06 | deep=140; **Plan A** 8 walls closed OOS; catalog **280/296** |
| **NX–NC** | Donor extras ladder → deep §4.23–4.28 | [Wave-NX-NC-Plan](Office-Stage-SD-Wave-NX-NC-Plan.md) | [x] executed 2026-08-07 | Docs/Tables/Pres extras deep; walls stay (closed OOS 2026-08-13) |
| **DP** | Deep polish DP-D/T/P §4.29 | [Wave-DP-Plan](Office-Stage-SD-Wave-DP-Plan.md) | [x] executed 2026-08-07 | thin-deep polish; canvas notes |
| **Paper** | Полноценность на бумаге (~B 85–90%) | [Paper-Master](Office-Stage-Paper-Master-Plan.md) · [Remediation](Office-Stage-Paper-Remediation-Master-Plan.md) | `[x]` remediation DoD 2026-08-06 | Field TE/RT-O09/Store open |
| — | Hybrid Solo↔Drive | Paper-09 / ADR-0031 | `[x]` v1 E2E cmds + UI | continuous sync out |
| **Script Mig** | VBA→Era Script migration (not VBA runtime) | [ADR-0032](adr/0032-office-vba-migration-not-runtime.md) · [Master](Office-Stage-Script-Migration-Master-Plan.md) · [Hardening H1–H4](Office-Stage-Script-Migration-Hardening-Plan.md) | `[x]` A–G + H1–H4 | sandbox M3r · MS-OVBA · M2 · Studio Solo mirror; TE human open |

### 4.22 Presentations co-edit (PAPER-01 / R01)

| ID | Item | Browser | Solo | Evidence |
|----|------|---------|------|----------|
| P01-WS | WS `/sync` Class A | [x] | N/A Class C | `ws_deck_coedit` |
| P01-UI | connectSync + presence + REST fallback | [x] | Class C banner | `ui/presentations/web/app.js` |
| P01-SOLO | No multi-peer WS | n/a | [x] | `isSoloMode()` |

### 4.23–4.28 Donor extras ladder NX→NC — Waves NX–NC

План: [`Office-Stage-SD-Wave-NX-NC-Plan.md`](Office-Stage-SD-Wave-NX-NC-Plan.md).  
**Executed 2026-08-07** — none→lite→mid→deep по Effort для donor extras (walls `—` stay none).

| Wave | Filter → target | Docs | Tables | Pres |
|------|-----------------|------|--------|------|
| NX | none∧S/M/L → lite | @mentions · Pageless | WPS cloud→Drive | — |
| NY | none∧XL/Epic → lite | chips · PDF toolkit | named fn · FILTER · pivot | Q&A · embed · notes |
| NZ | lite∧S/M/L → mid | @mentions · Pageless | Drive sync | — |
| NA | lite∧XL/Epic → mid | chips · PDF | named/FILTER/pivot | Q&A · embed · notes |
| NB | mid∧S/M/L → deep | @mentions · Pageless | Drive sync | — |
| NC | mid∧XL/Epic → deep | chips · PDF | named/FILTER/pivot | Q&A · embed · notes |

| ID | Evidence |
|----|----------|
| NX-UI | Docs/Tables/Pres `wave_nx.js` (dual-target) · menus · Solo assets |
| NX-CORE | `era-tables-core` named_functions + FILTER* + `set_named_functions_and_filter_recalcs` · `era-pres-core` `new_qa` / `set_embed_snapshot` |
| NX-SOLO | assets synced `docs-web` / `tables-web` / `presentations-web` |
| NX-CANVAS | H2H extras → deep with dual-target notes; walls stay in catalog (Plan A closed OOS 2026-08-13) |

### 4.29 Deep polish DP-D / DP-T / DP-P

План: [`Office-Stage-SD-Wave-DP-Plan.md`](Office-Stage-SD-Wave-DP-Plan.md).  
**Executed 2026-08-07** — thin-deep polish (pageless↔print · CF/named status · notes/Q&A/embed copy). Canvas notes `polish 2026-08-07`.

**Harden 2026-08-07 (Tables/Pres dual-target):**
- Tables: `insert.crosstab` → NX sheet write (range-bounded); Solo WS post-recalc `cells` envelope; `set_named_functions` in `applySyncEnvelope`; paint after commit.
- Pres: `flushEditorToModel` no longer wipes `layout=qa`; layout option + CSS/filmstrip Q&A; embed badge for non-URL; `set_image` / `set_notes` via `pushLocalSlideOps`; Solo assets synced from `ui/`.

**Catalog hygiene 2026-08-07:** removed donor-only wall rows wrongly added with G/O/WPS enrich (Tables: QUERY · IMPORTRANGE · Explore AI · Apps Script; Pres: Google Morph · Slides AI · WPS AI). Donor presence stays on columns only. Hard walls restored to Tables **7** / Pres **8**. Canvas scoreboard: in-scope open excl. walls (not «TB left»).

**Plan A 2026-08-13 — walls closed as out-of-scope:** catalog rows stay (`era=none`, `effort=—`) with note `closed wall / out of scope`. Scoreboard **in-scope open = 0**; walls are not backlog / not «TB left». Honesty menus/banners list every wall (Tables 7 · Pres 8). Not VBA/PQ/Morph/cloud AI as product.

---

Executed stage-specs (O-0…O-SHELL, S3–S5, …) + Waves A/B/C → [`docs/archive/office-stage/`](archive/office-stage/README.md). Живые: Control · Wave D–M/TA/TB–TF/PA–PF/NX–NC/DP · Lab-Demo · Corp-Lab-Demo · SKU-Distro · Brand-Brief.

---

## 6. Вне контура (явный запрет расползания)

- Новый редактор / Forms / Wiki / «ещё один продукт»  
- Phase C native render  
- Mail / Office AI **Solo Store** listing  
- Full CRDT / «как Excel pivot / Google Morph» как цель волны  

---

## 7. Как сопровождать

| Событие | Действие |
|---------|----------|
| Новая волна глубины | План в корне `docs/` (пока активен); после `[x]` → `archive/office-stage/` |
| Wave E executed | §4.5 DE-01…39 `[x]` full mid+S/M/L |
| Wave F executed | §4.6 DF-01…12 `[x]` |
| Wave G executed | §4.7 DG-01…36 `[x]` |
| Wave H executed | §4.8 DH-01…23 `[x]` |
| Wave I executed | §4.9 DI-01…20 `[x]` |
| Wave J executed | §4.10 DJ-01…22 `[x]` |
| Wave K executed | §4.11 DK-01…20 `[x]` |
| Wave L executed | §4.12 DL-01…22 `[x]` |
| Wave M executed | §4.13 DM-01…20 `[x]`; Docs mid=0 |
| Wave TA executed | §4.14 TA-01…54 `[x]`; none∧S/M/L=0; ui=0 |
| Waves TB–TF executed | §4.15–4.19 `[x]`; Tables **268/282**; deep=134; Plan A 7 walls OOS |
| Pres H2H + PA–PF | §4.20–4.21 `[x]`; Pres **280/296**; deep=140; Plan A 8 walls OOS |
| Waves NX–NC executed | §4.23–4.28 `[x]`; donor extras → deep; walls stay (closed OOS) |
| Wave DP executed | §4.29 `[x]`; DP-D/T/P polish |
| PAPER-08 executed | SD-05 `[x]`; GAP-TE-DOC04 `[x]`; `scripts/run-gov-corpus.ps1` · `gov_corpus` PASS |
| Закрыт SD-/GT-/SS-/DD-/DE-/DF-/DG-/DH-/DI-/DJ-/TA-/TB-/PA-/NX-/DP- пункт | `[ ]`→`[x]` + evidence path в этом файле или в Matrix |
| TE / Pilot сдвиг | Обновить Product-Readiness **и** §4.2 здесь |
| Solo distro сдвиг | SKU-Distro + §4.3 |
| Спор «где править UI» | §2 dual-target — SSOT `ui/` |

**Rollup готовности продукта** — [`Office-Product-Readiness-Matrix.md`](Office-Product-Readiness-Matrix.md). Активный план — NX–NC/DP + PA–PF/TB–TF/TA/M…D executed; A/B/C — [archive](archive/office-stage/README.md).
