# VBA migrate corpus gate (H1/H2) — ADR-0032 / Hardening Plan.
# Usage:
#   .\scripts\run-vba-migrate-corpus.ps1              # M1 lab + M3r sandbox
#   .\scripts\run-vba-migrate-corpus.ps1 -Customer    # + M2 customer-like
#   .\scripts\run-vba-migrate-corpus.ps1 -Quick       # extract only (legacy)
param(
    [switch]$Customer,
    [switch]$Quick
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

function Invoke-Cargo([string[]]$Args) {
    & cargo @Args
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

Write-Host "== Phase A extract lab =="
Invoke-Cargo @("test", "-p", "era-vba-extract", "--test", "phase_a", "--", "--nocapture")

if (-not $Quick) {
    Write-Host "== H1 sandbox M3r + UDF =="
    Invoke-Cargo @("test", "-p", "era-script-sandbox", "--test", "phase_h1", "--", "--nocapture")

    Write-Host "== H2 MS-OVBA =="
    Invoke-Cargo @("test", "-p", "era-vba-extract", "--test", "phase_h2_ovba", "--", "--nocapture")

    Write-Host "== M1 lab resolve (phase_c) =="
    Invoke-Cargo @("test", "-p", "era-om-map", "--test", "phase_c", "m1_lab_corpus", "--", "--nocapture")
}

if ($Customer) {
    Write-Host "== M2 customer-like corpus =="
    Invoke-Cargo @("test", "-p", "era-om-map", "--test", "phase_h2_m2", "--", "--nocapture")
}

Write-Host "== Extract bundle (lab) =="
Invoke-Cargo @(
    "run", "-q", "-p", "era-vba-migrate", "--",
    "extract", "$root/testdata/vba/corpus",
    "-o", "$root/target/vba-corpus-bundle.json"
)

if ($Customer) {
    Invoke-Cargo @(
        "run", "-q", "-p", "era-vba-migrate", "--",
        "extract", "$root/testdata/vba/corpus_customer",
        "-o", "$root/target/vba-corpus-customer-bundle.json"
    )
    Write-Host "OK — customer bundle: target/vba-corpus-customer-bundle.json"
}

Write-Host "OK — lab bundle: target/vba-corpus-bundle.json"
