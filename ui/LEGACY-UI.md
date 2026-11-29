# Legacy Control UI pages (pre-shell)

**Status:** Closed SQ-4 (SEC-008).  
**Do not extend.** Control Plane redirects these paths to `ui/control/*` modules.

| Legacy path | Redirect target | On disk |
|-------------|-----------------|---------|
| `/ui/observe/` | `/ui/control/observe/` | stub only (edition FileServer) |
| `/ui/pam/` | `/ui/control/pam/` | **deleted** |
| `/ui/workbench/` | `/ui/control/workbench/` | **deleted** |
| `/ui/provision/` | `/ui/control/provision/` | stub only (edition FileServer) |
| `/ui/resolve/` | `/ui/control/resolve/` | stub only (edition FileServer) |
| `/ui/cases/` | `/ui/control/workbench/` | **deleted** |
| `/ui/enforcement/` | `/ui/control/manage/` | **deleted** |
| `/ui/service-desk/` | `/ui/control/service/` | stub only (edition FileServer) |
| `/ui/assets/` | `/ui/control/` | **deleted** |
| `/ui/events/` | `/ui/control/` | stub only (event-writer/ingest) |
| `/ui/portal/` | `/ui/control/` | **deleted** |

Canon UI: `ui/control/**` + `ui/control-shell`.  
Edition services that still `FileServer` a dir keep a one-page stub pointing operators to Control.

**Tokens / chrome:** `ui/shared-tokens` + `scripts/sync-era-tokens.ps1` / `scripts/sync-era-chrome.ps1` — do not hand-edit copies under shells.
