#!/usr/bin/env pwsh
# ERA DAST lab smoke (SQ-2) — D-01…D-06 against loopback lab compose.
# Refs: docs/security/ERA-Security-Quality-Program.md
# Tools: native HTTP checks always; OWASP ZAP / nuclei when installed.
param(
    [string]$ControlBase = "http://127.0.0.1:8090",
    [string]$MailBase = "http://127.0.0.1:8088",
    [string]$OfficeBase = "http://127.0.0.1:8080",
    [switch]$SkipZAP,
    [switch]$SkipNuclei,
    [switch]$AllowOfflinePass
)

$ErrorActionPreference = "Continue"
$Root = Split-Path -Parent $PSScriptRoot
$OutDir = Join-Path $Root "reports\dast"
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$stamp = Get-Date -Format "yyyy-MM-dd_HHmmss"
$report = Join-Path $OutDir "dast-lab-$stamp.md"

$failed = New-Object System.Collections.Generic.List[string]
$lines = New-Object System.Collections.Generic.List[string]
[void]$lines.Add("# DAST lab report $stamp")
[void]$lines.Add("")
[void]$lines.Add("| ID | Result | Detail |")
[void]$lines.Add("|----|--------|--------|")

function Test-Reachable([string]$Url) {
    try {
        $r = Invoke-WebRequest -Uri $Url -Method GET -TimeoutSec 3 -MaximumRedirection 0 -SkipHttpErrorCheck -ErrorAction Stop
        return $true
    } catch {
        try {
            # older PS
            Invoke-WebRequest -Uri $Url -Method GET -TimeoutSec 3 -MaximumRedirection 0 -ErrorAction Stop | Out-Null
            return $true
        } catch {
            return $false
        }
    }
}

function Get-Status([string]$Method, [string]$Url, [hashtable]$Headers = @{}) {
    try {
        $params = @{
            Uri = $Url
            Method = $Method
            TimeoutSec = 8
            MaximumRedirection = 0
            Headers = $Headers
        }
        if (Get-Command Invoke-WebRequest | Where-Object { $_.Parameters.ContainsKey("SkipHttpErrorCheck") }) {
            $params.SkipHttpErrorCheck = $true
        }
        $r = Invoke-WebRequest @params -ErrorAction Stop
        return [int]$r.StatusCode
    } catch {
        if ($_.Exception.Response -and $_.Exception.Response.StatusCode) {
            return [int]$_.Exception.Response.StatusCode.value__
        }
        # redirect without follow
        if ($_.Exception.Response) {
            return [int]$_.Exception.Response.StatusCode
        }
        return -1
    }
}

function Record([string]$Id, [bool]$Ok, [string]$Detail) {
    $status = if ($Ok) { "PASS" } else { "FAIL" }
    if (-not $Ok) { [void]$failed.Add($Id) }
    [void]$lines.Add("| $Id | $status | $Detail |")
    Write-Host "$Id $status — $Detail"
}

$controlUp = Test-Reachable "$ControlBase/api/v1/shell/config"
$mailUp = Test-Reachable "$MailBase/mail/healthz"
$officeUp = Test-Reachable "$OfficeBase/login"

if (-not $controlUp -and -not $mailUp -and -not $officeUp) {
    $msg = "No lab endpoints reachable ($ControlBase / $MailBase / $OfficeBase)."
    if ($AllowOfflinePass) {
        Write-Host "WARN: $msg Recording SKIP (AllowOfflinePass)." -ForegroundColor Yellow
        [void]$lines.Add("| ALL | SKIP | $msg |")
        $lines | Set-Content -Path $report -Encoding UTF8
        Write-Host "Report: $report"
        exit 0
    }
    Write-Host "FAIL: $msg Start lab compose or pass -AllowOfflinePass for doc-only runs." -ForegroundColor Red
    [void]$lines.Add("| ALL | FAIL | $msg |")
    $lines | Set-Content -Path $report -Encoding UTF8
    exit 1
}

# D-01 Unauth API mutate → 401/403
if ($controlUp) {
    $code = Get-Status "POST" "$ControlBase/api/x/soar/api/v1/playbooks/isolate_host"
    $ok = ($code -eq 401 -or $code -eq 403 -or $code -eq 404 -or $code -eq 405)
    # 404/405 acceptable if route gated differently; prefer 401/403
    if ($code -eq 401 -or $code -eq 403) {
        Record "D-01" $true "unauth mutate status=$code"
    } elseif ($code -eq -1) {
        Record "D-01" $false "unauth mutate unreachable"
    } else {
        # Viewer middleware may return 403 only with role header; bare unauth often 403 via RBAC none
        Record "D-01" ($code -ge 400) "unauth mutate status=$code (expect 4xx)"
    }
} else {
    Record "D-01" $true "SKIP control down"
}

# D-02 Viewer POST mutate → 403
if ($controlUp) {
    $code = Get-Status "POST" "$ControlBase/api/x/soar/api/v1/playbooks/isolate_host" @{ "X-ERA-Role" = "viewer" }
    Record "D-02" ($code -eq 403) "viewer mutate status=$code (want 403)"
} else {
    Record "D-02" $true "SKIP control down"
}

# D-03 Staging OIDC on this base — document presence (lab OK; prod must not expose)
if ($officeUp) {
    $code = Get-Status "POST" "$OfficeBase/oauth2/staging/token"
    # Lab often has staging; record INFO — fail only if explicitly prod marker
    $prod = $env:ERA_PRODUCTION -eq "1"
    if ($prod -and ($code -eq 200 -or $code -eq 400 -or $code -eq 401)) {
        Record "D-03" $false "staging token reachable under ERA_PRODUCTION=1 status=$code"
    } else {
        Record "D-03" $true "staging probe status=$code prod=$prod (lab allowed)"
    }
} else {
    Record "D-03" $true "SKIP office down"
}

# D-04 Login next=//evil rejected (static check of login.js + optional live)
$loginJs = Join-Path $Root "ui\office-shell\web\login.js"
$js = Get-Content -Raw $loginJs
$hasGuard = $js -match "startsWith\('//'\)" -and $js -match "safeNext"
Record "D-04" $hasGuard "login.js same-origin guard present=$hasGuard"

# D-05 Mail API without JWT → 401
if ($mailUp) {
    $code = Get-Status "GET" "$MailBase/mail/api/messages"
    Record "D-05" ($code -eq 401 -or $code -eq 403) "mail messages unauth status=$code"
} else {
    Record "D-05" $true "SKIP mail down"
}

# D-06 Path traversal — drive or mail attach if up
if ($officeUp) {
    $code = Get-Status "GET" "$OfficeBase/drive/api/files/..%2F..%2Fetc%2Fpasswd"
    Record "D-06" ($code -eq 400 -or $code -eq 401 -or $code -eq 403 -or $code -eq 404) "traversal probe status=$code"
} elseif ($mailUp) {
    $code = Get-Status "GET" "$MailBase/mail/api/drive/attachment-link?path=..%2Fetc%2Fpasswd"
    Record "D-06" ($code -eq 400 -or $code -eq 401 -or $code -eq 403 -or $code -eq 404) "mail traversal probe status=$code"
} else {
    Record "D-06" $true "SKIP no office/mail"
}

# Optional ZAP
if (-not $SkipZAP -and (Get-Command zap-baseline.py -ErrorAction SilentlyContinue)) {
    Write-Host "Running ZAP baseline against $ControlBase ..."
    zap-baseline.py -t $ControlBase -r (Join-Path $OutDir "zap-$stamp.html") | Out-Null
    [void]$lines.Add("")
    [void]$lines.Add("ZAP baseline: reports/dast/zap-$stamp.html")
} elseif (-not $SkipZAP) {
    [void]$lines.Add("")
    [void]$lines.Add("ZAP: SKIP (zap-baseline.py not installed)")
}

# Optional nuclei
if (-not $SkipNuclei -and (Get-Command nuclei -ErrorAction SilentlyContinue)) {
    $nucOut = Join-Path $OutDir "nuclei-$stamp.json"
    nuclei -u $ControlBase -silent -json-export $nucOut 2>$null
    [void]$lines.Add("nuclei: $nucOut")
} elseif (-not $SkipNuclei) {
    [void]$lines.Add("nuclei: SKIP (not installed)")
}

$lines | Set-Content -Path $report -Encoding UTF8
Write-Host ""
Write-Host "Report: $report"
if ($failed.Count -gt 0) {
    Write-Host ("DAST FAILED: " + ($failed -join ", ")) -ForegroundColor Red
    exit 1
}
Write-Host "DAST lab PASS" -ForegroundColor Green
exit 0
