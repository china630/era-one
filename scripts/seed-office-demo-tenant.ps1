# Seed demo tenant data for Wave B (GT-01)
#
# Prerequisites: Workspace stack up (Drive + Docs/Tables/Pres), lab JWT available.
# Usage:
#   $env:ERA_OFFICE_BASE = "http://127.0.0.1:8080"
#   $env:ERA_TOKEN = "<lab jwt>"
#   .\scripts\seed-office-demo-tenant.ps1
#
# Seeds Drive objects from testdata/office-templates (Wave A templates).

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
$Base = if ($env:ERA_OFFICE_BASE) { $env:ERA_OFFICE_BASE.TrimEnd('/') } else { "http://127.0.0.1:8080" }
$Token = $env:ERA_TOKEN
if (-not $Token) {
    Write-Error "Set ERA_TOKEN to a lab JWT with tenant_id/user_id claims."
}

$Headers = @{
    Authorization = "Bearer $Token"
    "Content-Type" = "application/json"
}

function Get-Claims {
    $part = ($Token -split '\.')[1]
    $pad = 4 - ($part.Length % 4)
    if ($pad -lt 4) { $part += ('=' * $pad) }
    $json = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String(($part -replace '-', '+') -replace '_', '/'))
    return $json | ConvertFrom-Json
}

$claims = Get-Claims
$tenant = if ($claims.tenant_id) { $claims.tenant_id } else { "t-demo" }
$user = if ($claims.sub) { $claims.sub } else { "u-alice" }

$TplDir = Join-Path $Root "testdata\office-templates"
$Manifest = Get-Content (Join-Path $TplDir "manifest.json") -Raw | ConvertFrom-Json

$created = @()
foreach ($t in $Manifest.templates) {
    $path = Join-Path $TplDir $t.file
    $data = Get-Content $path -Raw | ConvertFrom-Json
    $stamp = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds()
    if ($t.kind -eq "docs") {
        $name = "$($t.title)-$stamp.erad"
        $body = @{ tenant_id = $tenant; user_id = $user; name = $name; document = $data } | ConvertTo-Json -Depth 40
        $resp = Invoke-RestMethod -Method Post -Uri "$Base/api/v1/docs" -Headers $Headers -Body $body
        $created += [pscustomobject]@{ kind = "docs"; id = $resp.drive_object_id; name = $name }
    }
    elseif ($t.kind -eq "tables") {
        $name = "$($t.title)-$stamp.erat"
        $body = @{ tenant_id = $tenant; user_id = $user; name = $name; sheet = $data } | ConvertTo-Json -Depth 40
        $resp = Invoke-RestMethod -Method Post -Uri "$Base/api/v1/tables" -Headers $Headers -Body $body
        $created += [pscustomobject]@{ kind = "tables"; id = $resp.drive_object_id; name = $name }
    }
    elseif ($t.kind -eq "presentations") {
        $name = "$($t.title)-$stamp.erap"
        $body = @{ tenant_id = $tenant; user_id = $user; name = $name; deck = $data } | ConvertTo-Json -Depth 40
        $resp = Invoke-RestMethod -Method Post -Uri "$Base/api/v1/presentations" -Headers $Headers -Body $body
        $created += [pscustomobject]@{ kind = "presentations"; id = $resp.drive_object_id; name = $name }
    }
}

$outDir = Join-Path $Root "reports"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null
$stamp = Get-Date -Format "yyyyMMdd-HHmmss"
$log = Join-Path $outDir "office-demo-seed-$stamp.log"
@(
    "ERA Office demo seed $stamp"
    "Base=$Base tenant=$tenant user=$user"
    ($created | Format-Table -AutoSize | Out-String)
) | Set-Content -Path $log -Encoding UTF8
Write-Host "Seeded $($created.Count) objects. Log: $log"
$created | Format-Table -AutoSize
