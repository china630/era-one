# NSIS install smoke for Solo SKU (Wave C / SS-03)
# Builds one SKU with full bundle (unless -SkipBuild), then records checklist.
#
# Usage:
#   .\scripts\smoke-office-sku-nsis.ps1 -Sku docs
#   .\scripts\smoke-office-sku-nsis.ps1 -Sku suite -SkipBuild   # log residual only

param(
    [ValidateSet("docs", "tables", "presentations", "projects", "suite")]
    [string]$Sku = "docs",
    [switch]$SkipBuild
)

$ErrorActionPreference = "Continue"
$Root = Split-Path -Parent $PSScriptRoot
$stamp = Get-Date -Format "yyyyMMdd-HHmmss"
$logDir = Join-Path $Root "reports"
New-Item -ItemType Directory -Force -Path $logDir | Out-Null
$log = Join-Path $logDir "office-sku-nsis-$Sku-$stamp.log"

function Log([string]$m) {
    $line = "$(Get-Date -Format o) $m"
    Add-Content -Path $log -Value $line
    Write-Host $line
}

Log "NSIS smoke start sku=$Sku skipBuild=$SkipBuild"

if (-not $SkipBuild) {
    $build = Join-Path $Root "scripts\build-office-sku.ps1"
    Log "Running build-office-sku.ps1 -Sku $Sku"
    & $build -Sku $Sku 2>&1 | Tee-Object -FilePath $log -Append
    if ($LASTEXITCODE -ne 0) {
        Log "BUILD FAILED exit=$LASTEXITCODE"
        exit $LASTEXITCODE
    }
}

$bundle = Join-Path $Root "target\release\bundle\nsis"
$nsis = @()
if (Test-Path $bundle) {
    $nsis = Get-ChildItem $bundle -Filter "*.exe" -ErrorAction SilentlyContinue
}
if ($nsis.Count -gt 0) {
    Log "NSIS artifact(s):"
    $nsis | ForEach-Object { Log "  $($_.FullName) ($([int]($_.Length/1MB)) MB)" }
    Log "CHECKLIST (manual on clean VM):"
    Log "  [ ] Install NSIS as current user"
    Log "  [ ] File assoc opens SKU (.erad/.erat/.erap/.eraj as applicable)"
    Log "  [ ] era-office://open?path=/docs/solo launches app"
    Log "  [ ] Uninstall removes Start Menu entry"
} else {
    Log "RESIDUAL: no NSIS artifact under target/release/bundle/nsis"
    Log "  Cause may be missing tauri-cli / NSIS on PATH, or -SkipBundle prior builds."
    Log "  Control SS-03: document residual; deep-link plugin only if assoc/protocol fail after real install."
}

Log "Done. Log=$log"
Write-Host "Log: $log"
