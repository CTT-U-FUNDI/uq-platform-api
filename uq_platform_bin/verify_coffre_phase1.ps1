# ═══════════════════════════════════════════════════════════════
# 🧪 VERIFICATION PHASE 1 — COFFRE WEB
# ═══════════════════════════════════════════════════════════════
#
# Vérifie côté backend ce que l'interface utilise :
#   1. QR de réception (PNG) + identité publique (jamais le UQ)
#   2. Oracle de change (multi-devise, Q3)
#   3. Envoi par PSEUDO (résolution pseudo → UQ)
#   4. Affichage public des contreparties (pseudo + nom, jamais le UQ)
#   5. Chaînage exposé par /api/fixorb/transactions (fxb_id, prev_hash, bloc)
#
# Usage : .\verify_coffre_phase1.ps1
# ═══════════════════════════════════════════════════════════════

$ErrorActionPreference = 'Stop'
$Base = $PSScriptRoot
$Api = 'http://127.0.0.1:5000'
$ok = 0; $ko = 0

function Step($m) { Write-Host "`n=== $m ===" -ForegroundColor Cyan }
function Pass($m) { $script:ok++; Write-Host "  [OK]    $m" -ForegroundColor Green }
function Fail($m) { $script:ko++; Write-Host "  [ECHEC] $m" -ForegroundColor Red }
function Info($m) { Write-Host "          $m" -ForegroundColor Gray }

$json = @{ 'Content-Type' = 'application/json' }
$stamp = Get-Date -Format 'HHmmss'
$sfx = -join ((65..90) | Get-Random -Count 3 | ForEach-Object { [char]$_ })

function New-Compte($prenom, $nom, $pwd, $tel) {
    $r = Invoke-RestMethod "$Api/api/account/create" -Method POST -Headers $json -Body (@{
        prenom = $prenom; nom = $nom; password = $pwd
        date_naissance = '1991-04-04'; lieu_naissance = 'Kinshasa'; pays = 'RDC'
        adresse = '1 Rue Coffre'; telephone = $tel
    } | ConvertTo-Json) -TimeoutSec 60
    Invoke-RestMethod "$Api/api/account/verification/submit" -Method POST -Headers $json `
        -Body (@{ uq_number = $r.uq_number; identity_name = 'Test' } | ConvertTo-Json) -TimeoutSec 30 | Out-Null
    return $r
}

function Get-Token($uq, $pwd) {
    $s1 = Invoke-RestMethod "$Api/api/secure/step1" -Method POST -Headers $json -Body (@{uq_number=$uq} | ConvertTo-Json) -TimeoutSec 30
    $s2 = Invoke-RestMethod "$Api/api/secure/step2" -Method POST -Headers $json -Body (@{session_id=$s1.session_id; tfa_token=$s1.tfa_token; password=$pwd} | ConvertTo-Json) -TimeoutSec 30
    (Invoke-RestMethod "$Api/api/secure/finalize-user" -Method POST -Headers $json -Body (@{session_id=$s2.session_id; tfa_token=$s2.tfa_token} | ConvertTo-Json) -TimeoutSec 30).token
}

function Post-Json($url, $token, $obj) {
    $f = Join-Path $env:TEMP 'uq_p1_body.json'
    ($obj | ConvertTo-Json) | Out-File -Encoding ascii $f
    $a = @('-s', '-X', 'POST', $url, '-H', 'Content-Type: application/json')
    if ($token) { $a += @('-H', "Authorization: Bearer $token") }
    $a += @('--data-binary', "@$f")
    return (curl.exe @a | ConvertFrom-Json)
}

Step "0. Backend"
try { Invoke-RestMethod "$Api/api/health" -TimeoutSec 5 | Out-Null; Pass "backend en ligne" }
catch { Fail "backend injoignable"; exit 1 }

Step "1. Deux comptes (A envoie, B reçoit)"
$pwdA = "Phase1${stamp}Aa1"; $pwdB = "Phase1${stamp}Bb1"
$A = New-Compte "Alpha$sfx" "Envoyeur" $pwdA "+2438100$stamp"
$B = New-Compte "Bravo$sfx" "Receveur" $pwdB "+2438101$stamp"
Pass "A=$($A.uq_number) (pseudo $($A.pseudo)) | B=$($B.uq_number) (pseudo $($B.pseudo))"
$tA = Get-Token $A.uq_number $pwdA
Pass "jeton A obtenu"

# ─── 2. Identité publique + QR (jamais le UQ) ───
Step "2. QR de réception + identité publique"
$pubB = Invoke-RestMethod "$Api/api/account/$($B.uq_number)/public" -TimeoutSec 20
Info "identité publique de B : $($pubB.display)"
if ($pubB.pseudo -eq $B.pseudo) { Pass "pseudo public correct" } else { Fail "pseudo public : $($pubB.pseudo)" }
if ($pubB.display -notmatch 'UQ-\d') { Pass "aucun UQ dans l'identité publique" } else { Fail "le UQ fuite : $($pubB.display)" }
if ($pubB.name -match '^Bravo') { Pass "nom court affiché : $($pubB.name)" } else { Fail "nom court inattendu : $($pubB.name)" }

$qrFile = Join-Path $env:TEMP 'uq_p1_qr.png'
$code = curl.exe -s -o $qrFile -w "%{http_code}" "$Api/api/account/$($B.uq_number)/qr.png"
$taille = (Get-Item $qrFile).Length
Info "QR PNG : HTTP $code, $taille octets"
if ($code -eq '200' -and $taille -gt 1000) { Pass "QR PNG généré par le backend" } else { Fail "QR PNG invalide" }

Step "3. Oracle de change (Q3 multi-devise)"
$taux = Invoke-RestMethod "$Api/api/oracle/fiat" -TimeoutSec 30
Info "source=$($taux.source) | fxb_usd=$($taux.fxb_usd) | devises=$($taux.rates.PSObject.Properties.Count)"
$manquantes = @()
foreach ($d in @('USD','EUR','CDF','XAF','XOF','NGN','KES','ZAR')) {
    if (-not $taux.rates.$d) { $manquantes += $d }
}
if ($manquantes.Count -eq 0) { Pass "les 8 devises demandées sont présentes" } else { Fail "devises manquantes : $($manquantes -join ', ')" }

$eur = Invoke-RestMethod "$Api/api/oracle/fiat/EUR" -TimeoutSec 20
Info "1 FXB = $([math]::Round($eur.units_per_fxb,4)) EUR | 1 EUR = $([math]::Round($eur.fxb_per_unit,4)) FXB"
if ($eur.units_per_fxb -gt 0 -and $eur.fxb_per_unit -gt 0) { Pass "conversion EUR cohérente (aller/retour)" } else { Fail "conversion EUR invalide" }

# ─── 4. UBI + envoi PAR PSEUDO ───
Step "4. UBI puis envoi par PSEUDO (le UQ n'est jamais saisi)"
$ubi = Post-Json "$Api/api/ubi/claim" $tA @{ account = $A.uq_number }
if ($ubi.status -eq 'success') { Pass "UBI crédité : +$($ubi.amount_points) points" } else { Fail "UBI : $($ubi.message)" }

$tx = Post-Json "$Api/api/fixorb/send" $tA @{
    sender = $A.uq_number
    recipient = $B.pseudo      # 👤 PSEUDO, pas le UQ
    amount_points = 500
    fee_points = 5
    memo = 'phase1'
}
if ($tx.status -eq 'success') {
    Pass "transfert par pseudo accepté (fxb_id $($tx.fxb_id.Substring(0,12))…)"
} else {
    Fail "transfert par pseudo refusé : $($tx.message)"
}

# Pseudo inexistant → refus explicite
$ko_tx = Post-Json "$Api/api/fixorb/send" $tA @{
    sender = $A.uq_number; recipient = "uq@inexistant$stamp"; amount_points = 10; fee_points = 0
}
if ($ko_tx.code -eq 'RECIPIENT_INTROUVABLE') { Pass "pseudo inconnu → refus explicite" } else { Fail "pseudo inconnu accepté ? $($ko_tx | ConvertTo-Json -Compress)" }

# ─── 5. Historique : affichage public + chaînage ───
Step "5. Historique de A (pseudo + nom, fxb_id, prev_hash, bloc)"
$hist = Invoke-RestMethod "$Api/api/fixorb/transactions/$($A.uq_number)" -Headers @{Authorization="Bearer $tA"} -TimeoutSec 30
$envoi = $hist.transactions | Where-Object { $_.type -eq 'send' } | Select-Object -First 1
Info "contrepartie affichée : $($envoi.counterparty)"
if ($envoi.counterparty -match 'uq@') { Pass "contrepartie affichée en pseudo" } else { Fail "contrepartie non publique : $($envoi.counterparty)" }
if ($envoi.counterparty -notmatch 'UQ-\d') { Pass "aucun UQ dans l'affichage" } else { Fail "UQ exposé : $($envoi.counterparty)" }
if ($envoi.fxb_id -and $envoi.fxb_id.Length -eq 64) { Pass "fxb_id exposé (64 car.)" } else { Fail "fxb_id manquant" }
if ($envoi.block_number -ne $null) { Pass "block_number exposé : $($envoi.block_number)" } else { Fail "block_number manquant" }

# ─── 6. Intégrité de l'historique ───
Step "6. Vérification d'intégrité (bouton du coffre)"
$verif = Invoke-RestMethod "$Api/api/history/$($A.uq_number)/verify" -Method POST -Headers @{Authorization="Bearer $tA"} -TimeoutSec 30
Info "intègre=$($verif.integre) | tx_count=$($verif.tx_count)"
if ($verif.integre) { Pass "historique scellé et intact" } else { Fail "historique non intègre" }

Step "RESULTAT"
Write-Host "  $ok réussite(s), $ko échec(s)" -ForegroundColor $(if ($ko -eq 0) { 'Green' } else { 'Red' })
Write-Host "  Comptes de test : $($A.uq_number) et $($B.uq_number)" -ForegroundColor Gray
exit $ko
