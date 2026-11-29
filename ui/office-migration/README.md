# ERA Migration Studio (Phase F)

**SSOT:** `ui/office-migration/web/`  
**Honesty:** migrate Excel macros → Era Script. **No VBA runtime.** ADR-0032.

## Surfaces

| Path | Role |
|------|------|
| Studio web | Paste `.bas` / call Corporate `POST /api/v1/migrate/vba` |
| CLI Solo | `era-vba-migrate migrate-xlsm …` → `studio-report.json` (parity) |
| API | `services/platform/migration-engine` |

Solo desktop mirror: `apps/era-office-desktop/src-tauri/build.rs` copies this folder → `assets/office-migration-web/` (H3 dual-target).

## Local demo

```powershell
# API (Bearer from ERA_MIGRATE_BEARER or any token if unset)
cargo run -p era-migration-engine

# Static Studio — open web/index.html or any static server on web/
```
