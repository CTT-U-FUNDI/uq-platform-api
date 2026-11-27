# ═══════════════════════════════════════════════════════════════
# 🔧 MIGRATION + VERIFICATION DE L'HISTORIQUE
# ═══════════════════════════════════════════════════════════════
# 1. Connexion OWNER
# 2. POST /api/core/migrate-accounts  (colonnes + tables + resync + scellé)
# 3. Rejoue la séquence du CoffreScreen et affiche l'historique réel

$ErrorActionPreference = 'Continue'
$Api = 'http://127.0.0.1:5000'
$h = @{ 'Content-Type' = 'application/json' }

try { Invoke-RestMethod "$Api/api/health" -TimeoutSec 5 | Out-Null }
catch { Write-Host "Backend injoignable" -ForegroundColor Red; exit 1 }

# ─── 1. Jeton owner ───
$cfg = @{}
Get-Content "C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\.env" | Where-Object { $_ -match '^[A-Z_]+=' } | ForEach-Object { $k,$v = $_ -split '=',2; $cfg[$k] = $v.Trim() }
$uq = "UQ-00000001"
$token = $null
for ($e = 1; $e -le 4; $e++) {
    $s1 = Invoke-RestMethod "$Api/api/secure/step1" -Method POST -Headers $h -Body (@{uq_number=$uq} | ConvertTo-Json) -TimeoutSec 30
    $s2 = Invoke-RestMethod "$Api/api/secure/step2" -Method POST -Headers $h -Body (@{session_id=$s1.session_id; tfa_token=$s1.tfa_token; password=$cfg['OWNER_PASSWORD_INITIAL']} | ConvertTo-Json) -TimeoutSec 30
    if ($s2.status -eq 'step_required' -and $s2.step -eq 3) {
        $s3 = Invoke-RestMethod "$Api/api/secure/step-login-pin" -Method POST -Headers $h -Body (@{session_id=$s2.session_id; tfa_token=$s2.tfa_token; login_pin=$cfg['OWNER_UNLOCK_CODE']} | ConvertTo-Json) -TimeoutSec 30
        $fin = Invoke-RestMethod "$Api/api/secure/finalize-owner" -Method POST -Headers $h -Body (@{session_id=$s3.session_id; tfa_token=$s3.tfa_token} | ConvertTo-Json) -TimeoutSec 30
        $token = $fin.token; break
    }
}
if (-not $token) { Write-Host "ECHEC connexion owner" -ForegroundColor Red; exit 1 }
Write-Host "[1] Jeton owner OK" -ForegroundColor Green

# ─── 2. Migration des comptes existants ───
Write-Host "`n[2] POST /api/core/migrate-accounts" -ForegroundColor Cyan
$f = Join-Path $env:TEMP 'mig.json'; '{}' | Out-File -Encoding ascii $f
$mig = curl.exe -s -X POST "$Api/api/core/migrate-accounts" -H "Content-Type: application/json" -H "Authorization: Bearer $token" --data-binary "@$f" | ConvertFrom-Json
Write-Host "  comptes_traites=$($mig.comptes_traites) modifies=$($mig.comptes_modifies) erreurs=$($mig.total_erreurs) invariant=$($mig.invariant_ok)"
foreach ($d in $mig.details) {
    $drapeaux = @()
    if ($d.colonnes_ajoutees) { $drapeaux += 'colonnes' }
    if ($d.tables_creees) { $drapeaux += 'tables' }
    if ($d.wallet_resynchronise) { $drapeaux += 'wallet' }
    if ($d.unites_resynchronisees) { $drapeaux += 'unites' }
    if ($d.historique_scelle) { $drapeaux += 'scelle' }
    Write-Host ("  {0,-14} tx={1,-4} {2}" -f $d.uq_number, $d.transactions, ($drapeaux -join ', '))
    foreach ($err in $d.erreurs) { Write-Host "       !! $err" -ForegroundColor Red }
}

# ─── 3. L'historique s'affiche-t-il maintenant ? ───
Write-Host "`n[3] Historique APRÈS migration :" -ForegroundColor Cyan
foreach ($compte in @('UQ-00000001', 'UQ-732688531')) {
    $r = curl.exe -s "$Api/api/fixorb/transactions/$compte" -H "Authorization: Bearer $token"
    try {
        $j = $r | ConvertFrom-Json
        Write-Host ("  {0} : status={1} total={2}" -f $compte, $j.status, $j.total) -ForegroundColor $(if ($j.total -gt 0) { 'Green' } else { 'Yellow' })
        foreach ($t in ($j.transactions | Select-Object -First 4)) {
            Write-Host ("     {0,-9} {1,8} pts  contrepartie='{2}'  fxb_id={3}…  bloc={4}" -f $t.type, $t.amount, $t.counterparty, ($t.fxb_id).Substring(0,[Math]::Min(10,($t.fxb_id).Length)), $t.block_number)
        }
    } catch {
        Write-Host "  $compte : reponse invalide -> $($r.Substring(0,[Math]::Min(200,$r.Length)))" -ForegroundColor Red
    }
}
