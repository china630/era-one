#!/usr/bin/env pwsh
# ERA One — local quality gates orchestrator
# Refs: docs/security/ERA-Security-Quality-Program.md · Acceptance Standard §8.1
param(
    [switch]$SkipAcceptance,
    [switch]$SkipLint,
    [switch]$SkipSecrets,
    [switch]$SkipVuln,
    [switch]$WithE2E,
    [switch]$WithDepGraph,
    [switch]$WithSAST
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root
$GolangCIConfig = Join-Path $Root ".golangci.yml"

$failed = New-Object System.Collections.Generic.List[string]

function Invoke-Step {
    param([string]$Name, [scriptblock]$Block)
    Write-Host ""
    Write-Host "==> $Name" -ForegroundColor Cyan
    try {
        & $Block
        if ($LASTEXITCODE -ne 0 -and $null -ne $LASTEXITCODE) {
            [void]$failed.Add($Name)
            Write-Host "FAIL: $Name (exit $LASTEXITCODE)" -ForegroundColor Red
        } else {
            Write-Host "PASS: $Name" -ForegroundColor Green
        }
    } catch {
        [void]$failed.Add($Name)
        Write-Host "FAIL: $Name — $_" -ForegroundColor Red
    }
}

function Invoke-GolangCI {
    param([string]$WorkDir, [string]$Packages)
    Push-Location $WorkDir
    try {
        if (Get-Command golangci-lint -ErrorAction SilentlyContinue) {
            golangci-lint run --config $GolangCIConfig $Packages.Split(" ")
        } else {
            Write-Host "SKIP golangci-lint; go vet $Packages"
            go vet ($Packages.Split(" "))
        }
        if ($LASTEXITCODE -ne 0 -and $null -ne $LASTEXITCODE) { exit $LASTEXITCODE }
    } finally {
        Pop-Location
    }
}

if (-not $SkipAcceptance) {
    Invoke-Step "acceptance-consistency" {
        & pwsh -NoProfile -File (Join-Path $Root "scripts\check-acceptance-consistency.ps1")
    }
}

if (-not $SkipLint) {
    Invoke-Step "go-lint platform" {
        Invoke-GolangCI (Join-Path $Root "services\platform") "./licensegate/... ./httpserver/..."
    }
    Invoke-Step "go-lint httpauth" {
        Invoke-GolangCI (Join-Path $Root "services\comms\internal\httpauth") "./..."
    }
    Invoke-Step "go-lint ingest" {
        Invoke-GolangCI (Join-Path $Root "services\ingest-gateway") "./internal/server/... ./internal/pipeline/..."
    }
    Invoke-Step "go-lint control-plane" {
        Invoke-GolangCI (Join-Path $Root "services\control-plane") "./internal/api/... ./internal/rbac/..."
    }
    Invoke-Step "go-lint ui-mail" {
        Invoke-GolangCI (Join-Path $Root "ui\mail") "./..."
    }
    Invoke-Step "rust-clippy (era-agent-core + era-license)" {
        cargo clippy -p era-agent-core -p era-license --all-targets -- -A warnings 2>&1 | Out-Host
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }
}

if (-not $SkipSecrets) {
    Invoke-Step "secrets (gitleaks)" {
        if (Get-Command gitleaks -ErrorAction SilentlyContinue) {
            gitleaks detect --source "$Root" --config (Join-Path $Root ".gitleaks.toml") --no-git -v
        } else {
            Write-Host "SKIP gitleaks (not installed locally; CI runs secrets job)"
        }
    }
}

if (-not $SkipVuln) {
    Invoke-Step "govulncheck (scoped modules)" {
        if (Get-Command govulncheck -ErrorAction SilentlyContinue) {
            Push-Location (Join-Path $Root "services\platform"); govulncheck ./licensegate/...; if ($LASTEXITCODE -ne 0) { Pop-Location; exit $LASTEXITCODE }; Pop-Location
            Push-Location (Join-Path $Root "services\comms\internal\httpauth"); govulncheck ./...; if ($LASTEXITCODE -ne 0) { Pop-Location; exit $LASTEXITCODE }; Pop-Location
            Push-Location (Join-Path $Root "services\ingest-gateway"); govulncheck ./internal/server/... ./internal/pipeline/...; if ($LASTEXITCODE -ne 0) { Pop-Location; exit $LASTEXITCODE }; Pop-Location
            Push-Location (Join-Path $Root "services\control-plane"); govulncheck ./internal/api/... ./internal/rbac/...; if ($LASTEXITCODE -ne 0) { Pop-Location; exit $LASTEXITCODE }; Pop-Location
            Push-Location (Join-Path $Root "ui\mail"); govulncheck ./...; if ($LASTEXITCODE -ne 0) { Pop-Location; exit $LASTEXITCODE }; Pop-Location
        } else {
            Write-Host "SKIP govulncheck (not installed; CI installs it)"
        }
    }
    Invoke-Step "cargo-deny advisories" {
        if (Get-Command cargo-deny -ErrorAction SilentlyContinue) {
            cargo deny --config (Join-Path $Root "deny.toml") check advisories
        } else {
            Write-Host "SKIP cargo-deny (not installed; CI installs it)"
        }
    }
}

if ($WithSAST) {
    Invoke-Step "semgrep ERA rules" {
        if (Get-Command semgrep -ErrorAction SilentlyContinue) {
            semgrep --config (Join-Path $Root ".semgrep") --error --quiet
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        } else {
            Write-Host "SKIP semgrep (not installed); CI job sast-semgrep required"
        }
    }
}

if ($WithDepGraph) {
    Invoke-Step "dep-graph" {
        & pwsh -NoProfile -File (Join-Path $Root "scripts\export-dep-graph.ps1")
    }
}

if ($WithE2E) {
    Invoke-Step "office-e2e-smoke" {
        & pwsh -NoProfile -File (Join-Path $Root "scripts\run-office-e2e.ps1") -SkipPlaywright:$false
    }
}

Write-Host ""
if ($failed.Count -gt 0) {
    Write-Host ("Quality gates FAILED: " + ($failed -join ", ")) -ForegroundColor Red
    exit 1
}
Write-Host "Quality gates PASS" -ForegroundColor Green
exit 0
