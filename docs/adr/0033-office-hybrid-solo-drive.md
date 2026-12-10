# ADR-0033: Hybrid Solo ↔ ERA Drive

**Дата:** 2026-08-06  
**Перенумерован:** 7 декабря 2026 г. Номер 0031 оставлен за [Perimeter и Resolve](0031-era-resolve-and-perimeter-editions.md). Старые ссылки «ADR-0031» в офисном hybrid-контексте означают этот документ.  
**Статус:** Accepted  
**Связано:** ADR-0026 · ADR-0028 (Class C Solo) · PAPER-09

## Контекст

Platform = Drive-authoritative; Solo = local FS. Нужен v1 «один файл — два мира» без continuous sync/CRDT.

## Решения v1

| Question | Decision |
|----------|----------|
| Source of truth when both exist | **Ask on open** (timestamp banner) |
| Mapping store | `era-office-hybrid.json` in Solo app data dir |
| Auth | Existing shell JWT/token; fail-closed without token |
| Conflict | Last explicit Save wins + banner |
| Air-gap Solo without tenant | Remains pure Class C local — hybrid disabled |

## v1 happy path

Solo open local → optional login → «Save to ERA Drive…» → PutVersion + map path↔object_id → later Open from Drive with confirm overwrite.

## Out of v1

Background sync · auto-merge · Mail attach roundtrip · multi-device CRDT.

## Threat note

Hybrid requires tenant connectivity; air-gapped Solo without Drive stays local-only (Class C).
