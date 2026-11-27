# ═══════════════════════════════════════════════════════════════
# 🔎 DIAGNOSTIC — Pourquoi l'historique ne s'affiche pas ?
# ═══════════════════════════════════════════════════════════════
# Rejoue EXACTEMENT les appels de CoffreScreen.loadAllData(), dans
# l'ordre, avec un vrai jeton, et affiche le resultat de chacun.

$ErrorActionPreference = 'Continue'
$Api = 'http://127.0.0.1:5000'
$h = @{ 'Content-Type' = 'application/json' }
$backendDir = Join-Path (Split-Path -Parent $PSScriptRoot) 'deploy-api\uq_platform_bin'
$backendExe = Join-Path $backendDir 'target\release\uq_platform.exe'
$backendReady = $false

try {
    Invoke-RestMethod "$Api/api/health" -TimeoutSec 5 | Out-Null
    $backendReady = $true
} catch {
    $backendReady = $false
}

if ($backendReady) {
    $listener = Get-NetTCPConnection -LocalPort 5000 -State Listen -ErrorAction SilentlyContinue |
        Select-Object -First 1
    $runningExe = if ($listener) {
        (Get-Process -Id $listener.OwningProcess -ErrorAction SilentlyContinue).Path
    }
    if (-not $runningExe -or
        [System.IO.Path]::GetFullPath($runningExe) -ne [System.IO.Path]::GetFullPath($backendExe)) {
        throw 'Port 5000 is healthy but is not served by the canonical deploy-api executable.'
    }
    Write-Host "[0] Backend deploy-api OK" -ForegroundColor Green
} else {
    $listener = Get-NetTCPConnection -LocalPort 5000 -State Listen -ErrorAction SilentlyContinue
    if ($listener) {
        throw 'Port 5000 is occupied by another process; no process was started.'
    }
    Write-Host "[0] Backend INJOIGNABLE — demarrage deploy-api..." -ForegroundColor Yellow
    Start-Process -FilePath $backendExe -WorkingDirectory $backendDir -WindowStyle Hidden
    Start-Sleep -Seconds 6
}

# ─── 1. Connexion OWNER (mot de passe depuis .env) ───
$cfg = @{}
Get-Content "C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\.env" | Where-Object { $_ -match '^[A-Z_]+=' } | ForEach-Object { $k,$v = $_ -split '=',2; $cfg[$k] = $v.Trim() }
$uq = "UQ-00000001"
$token = $null
for ($essai = 1; $essai -le 4; $essai++) {
    $s1 = Invoke-RestMethod "$Api/api/secure/step1" -Method POST -Headers $h -Body (@{uq_number=$uq} | ConvertTo-Json) -TimeoutSec 30
    $s2 = Invoke-RestMethod "$Api/api/secure/step2" -Method POST -Headers $h -Body (@{session_id=$s1.session_id; tfa_token=$s1.tfa_token; password=$cfg['OWNER_PASSWORD_INITIAL']} | ConvertTo-Json) -TimeoutSec 30
    if ($s2.status -eq 'step_required' -and $s2.step -eq 3) {
        $s3 = Invoke-RestMethod "$Api/api/secure/step-login-pin" -Method POST -Headers $h -Body (@{session_id=$s2.session_id; tfa_token=$s2.tfa_token; login_pin=$cfg['OWNER_UNLOCK_CODE']} | ConvertTo-Json) -TimeoutSec 30
        $fin = Invoke-RestMethod "$Api/api/secure/finalize-owner" -Method POST -Headers $h -Body (@{session_id=$s3.session_id; tfa_token=$s3.tfa_token} | ConvertTo-Json) -TimeoutSec 30
        $token = $fin.token
        break
    }
}
if (-not $token) { Write-Host "[1] ECHEC connexion owner" -ForegroundColor Red; exit 1 }
$auth = @{ 'Authorization' = "Bearer $token" }
Write-Host "[1] Jeton owner obtenu (uq_number localStorage = $($fin.uq_number))" -ForegroundColor Green

# ─── 2. Les 4 appels de loadAllData(), dans l'ordre ───
function Appel($etape, $url, $avecAuth) {
    try {
        if ($avecAuth) { $r = Invoke-WebRequest "$Api$url" -Headers $auth -TimeoutSec 20 }
        else { $r = Invoke-WebRequest "$Api$url" -TimeoutSec 20 }
        $corps = $r.Content
        if ($corps.Length -gt 160) { $corps = $corps.Substring(0,160) + '…' }
        Write-Host ("  [OK  ] {0,-46} {1}" -f $url, $corps) -ForegroundColor Green
        return $corps
    } catch {
        $code = $_.Exception.Response.StatusCode.value__
        Write-Host ("  [ECHEC] {0,-46} HTTP {1}" -f $url, $code) -ForegroundColor Red
        return $null
    }
}

Write-Host "`n[2] Sequence loadAllData() du CoffreScreen :" -ForegroundColor Cyan
Appel 1 "/api/fixorb/balance/$uq" $true
Appel 2 "/api/account/preferences/$uq" $true
Appel 3 "/api/cases/stats" $false
Appel 4 "/api/fixorb/transactions/$uq" $true
Appel 4b "/api/fixorb/transactions" $true
Write-Host ""

# ─── 3. Ce que renvoie vraiment l'historique ───
Write-Host "[3] Contenu de /api/fixorb/transactions/$uq :" -ForegroundColor Cyan
$r = curl.exe -s "$Api/api/fixorb/transactions/$uq" -H "Authorization: Bearer $token"
try {
    $j = $r | ConvertFrom-Json
    Write-Host "  status=$($j.status) total=$($j.total) transactions=$($j.transactions.Count)"
    if ($j.transactions.Count -gt 0) {
        $t = $j.transactions[0]
        Write-Host "  1re entree : type=$($t.type) amount=$($t.amount) counterparty=$($t.counterparty) fxb_id=$($t.fxb_id) bloc=$($t.block_number)"
    }
} catch {
    Write-Host "  Reponse brute : $($r.Substring(0, [Math]::Min(300, $r.Length)))" -ForegroundColor Yellow
}

# ─── 4. Comparaison avec la base SQLite ───
Write-Host "`n[4] Verite terrain (SQLite du owner) :" -ForegroundColor Cyan
$py = (Get-Command python -ErrorAction SilentlyContinue).Source
if (-not $py) { $py = 'C:\Users\destin\AppData\Local\Programs\Python\Python314\python.exe' }
$chk = Join-Path $env:TEMP 'diag_hist.py'
@'
import sqlite3, sys
c = sqlite3.connect(sys.argv[1])
n = c.execute("SELECT COUNT(*) FROM transactions").fetchone()[0]
print("  lignes dans transactions :", n)
for r in c.execute("SELECT id, tx_type, amount, counterparty, created_at FROM transactions ORDER BY id DESC LIMIT 5"):
    print("   ", r)
'@ | Set-Content -Path $chk -Encoding UTF8
& $py $chk "C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\data\users\uq_00000001.db"
