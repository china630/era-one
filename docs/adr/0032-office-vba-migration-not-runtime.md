# ADR-0032: Office automation — migration pipeline, not VBA runtime

**Дата:** 2026-08-06  
**Статус:** Accepted  
**Связано:** ADR-0026 (sovereign engine) · ADR-0009 (air-gap) · [`Office-UI-Baseline.md`](../Office-UI-Baseline.md) · Inventory `DOC-VBA` / `TBL-VBA` = never  
**План реализации:** [`Office-Stage-Script-Migration-Master-Plan.md`](../Office-Stage-Script-Migration-Master-Plan.md)

## Контекст

Корп/гос закупки и legacy-шаблоны (`.xlsm` / `.docm`) требуют ответа на «макросы». Исполнение VBA/ActiveX/COM в контуре ERA:

- дыра безопасности (главный malware vector Office);
- несовместимо с air-gap / sandbox;
- годы на неполный twin Excel OM;
- прямо запрещено baseline (`VBA = never`).

При этом полная тишина по автоматизации блокирует Enterprise/Gov сделки. Нужен путь **миграции и современной автоматизации**, не клон VBA.

## Решение

1. **Never:** VBA / VBScript / ActiveX / `CreateObject` / Win32 `Declare` **runtime** в Solo и Platform.  
2. **Yes — Migration Pipeline (in → ERA):** гибридный транслятор  
   `Extract → AST → EraIr → OM Mapper → (optional LLM) → Emit TS + Diagnostics`  
   с целевой точностью **80–90% LOC** на классе *office-shaped* макросов (см. план §0).  
3. **Yes — Era Object Model (EOM) + sandboxed Era Script (JS/TS subset)** как целевой рантайм автоматизации (отдельные волны после mapper v1).  
4. **Yes — UDF registry** в calc (`era-tables-core`) для перенесённых функций.  
5. **Optional — Shadow VBA:** при roundtrip в `.xlsm`, если скрипт не редактировали в ERA, возвращать исходный VBA blob без transpile (не исполнение).  
6. **LLM:** только on-prem / opt-in; Corporate — код не покидает периметр; Solo default = AST+Mapper only.  
7. **Обратный transpile JS→VBA:** out of scope (кроме shadow).  

## Последствия

- Inventory: `*-VBA` остаётся 🚫; появляются planned `*-MIGRATE-*` / `*-SCRIPT-*`.  
- RFQ language: «миграция макросов + Era Script», не «поддержка VBA».  
- Новый пакет работ: Script Migration Master Plan (Excel-first).  
- Не смешивать с Paper Program DoD — отдельная программа.
