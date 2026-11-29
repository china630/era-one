#!/usr/bin/env pwsh
# ERA SAST orchestrator (SQ-1): golangci scoped + Semgrep + gitleaks hook.
# Refs: docs/security/ERA-Security-Quality-Program.md
# Fail-on-new: after baseline-2026-08-04, Critical/High regressions block CI.
param(
    [switch]$SkipLint,
    [switch]$SkipSemgrep,
    [switch]$SkipSecrets
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
& pwsh -NoProfile -File (Join-Path $Root "scripts\run-quality-gates.ps1") `
    -SkipAcceptance `
    -SkipLint:$SkipLint `
    -SkipSecrets:$SkipSecrets `
    -SkipVuln `
    -WithSAST
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

if (-not $SkipSemgrep) {
    if (-not (Get-Command semgrep -ErrorAction SilentlyContinue)) {
        Write-Host "WARN: semgrep not installed locally; CI job sast-semgrep is required." -ForegroundColor Yellow
    }
}
exit 0
