<#
.SYNOPSIS
  Headless Lab-Demo rows 1–15 evidence (cargo tests lab_demo_*).

.EXAMPLE
  .\scripts\run-office-solo-lab-demo.ps1
#>
$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
$LogDir = Join-Path $Root "reports"
New-Item -ItemType Directory -Force -Path $LogDir | Out-Null
$stamp = Get-Date -Format "yyyyMMdd-HHmmss"
$Log = Join-Path $LogDir "office-solo-lab-demo-$stamp.log"

"=== Solo Lab-Demo 1-15 (headless) $stamp ===" | Set-Content -Encoding UTF8 $Log

Push-Location $Root
try {
  $prev = $ErrorActionPreference
  $ErrorActionPreference = "Continue"
  & cargo test -p era-office-desktop --lib lab_demo -- --test-threads=1 *>&1 |
    ForEach-Object { "$_" } | Tee-Object -FilePath $Log -Append | Out-Host
  $code = $LASTEXITCODE
  $ErrorActionPreference = $prev
  if ($code -ne 0) {
    throw "FAIL: cargo test lab_demo (exit $code). Log: $Log"
  }
}
finally {
  Pop-Location
}

Write-Host "PASS - Lab-Demo 1-15 headless. Log: $Log" -ForegroundColor Green
exit 0
