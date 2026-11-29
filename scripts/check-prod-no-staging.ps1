#!/usr/bin/env pwsh
# SQ-3.5 — prod compose must not wire oauth2/staging lab endpoints.
# Refs: docs/security/ERA-Security-Backlog.md SEC-004
$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
$files = @(
    "deploy/docker-compose.prod.yml",
    "deploy/docker-compose.office.prod.yml",
    "deploy/docker-compose.comms.prod.yml",
    "deploy/docker-compose.prod-ha.yml"
)
$banned = @("oauth2/staging", "ERA_ENABLE_STAGING=1", "ERA_STAGING_OIDC=1")
$failed = $false
foreach ($rel in $files) {
    $path = Join-Path $Root $rel
    if (-not (Test-Path $path)) {
        Write-Host "SKIP missing $rel"
        continue
    }
    $text = Get-Content -Raw $path
    foreach ($b in $banned) {
        if ($text -match [regex]::Escape($b)) {
            Write-Host "FAIL: $rel contains banned lab marker: $b" -ForegroundColor Red
            $failed = $true
        }
    }
}
if ($failed) { exit 1 }
Write-Host "PASS: prod compose has no oauth2/staging lab markers"
exit 0
