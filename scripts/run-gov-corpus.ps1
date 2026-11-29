# PAPER-08 — run gov corpus import smokes
$ErrorActionPreference = "Stop"
Set-Location (Split-Path $PSScriptRoot -Parent)
python scripts/gen_gov_corpus.py | Out-Host
cargo test -p era-docs-core --test gov_corpus
cargo test -p era-tables-core --test gov_corpus
cargo test -p era-pres-core --test gov_corpus
Write-Host "gov corpus OK"
