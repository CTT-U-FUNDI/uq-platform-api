# ═══════════════════════════════════════════════════════════════
# 🧪 VERIFICATION BOUT-EN-BOUT — CREATION DE COMPTE + TRANSACTIONS
# ═══════════════════════════════════════════════════════════════
#
# Parcours vérifié, SANS aucune manipulation manuelle des données :
#   1. Création de 2 comptes (POST /api/account/create)
#   2. Connexion de l'expéditeur (step1 → step2 → finalize-user)
#   3. Déverrouillage KYC sans mot de passe (comme le frontend)
#   4. Réclamation UBI (finance réellement le compte neuf)
#   5. Transfert (POST /api/fixorb/send)
#   6. Contrôles : soldes, tables transactions, sous-unités FXB,
#      registre fixorb_registry.json, historique + miroir BlockOrb,
#      invariant des 40 Md FXB
#
# Usage :  .\verify_transactions.ps1
# Le backend doit tourner sur http://127.0.0.1:5000.
# ═══════════════════════════════════════════════════════════════
#
# UBI : le montant journalier est réglable via UBI_DAILY_POINTS
#       (défaut 1000 points = 10 FXB/jour).

$ErrorActionPreference = 'Stop'
$Base = $PSScriptRoot
$Api = 'http://127.0.0.1:5000'
$ok = 0; $ko = 0

function Step($msg) { Write-Host "`n=== $msg ===" -ForegroundColor Cyan }
function Pass($msg) { $script:ok++; Write-Host "  [OK]   $msg" -ForegroundColor Green }
function Fail($msg) { $script:ko++; Write-Host "  [ECHEC] $msg" -ForegroundColor Red }
function Info($msg) { Write-Host "         $msg" -ForegroundColor Gray }

function Read-ErrorBody($err) {
    try {
        $sr = New-Object System.IO.StreamReader($err.Exception.Response.GetResponseStream())
        return $sr.ReadToEnd()
    } catch { return '' }
}

# ─── 0. Backend joignable ? ───
Step "0. Backend"
try {
    $h = Invoke-RestMethod "$Api/api/health" -TimeoutSec 5
    Pass "backend en ligne ($($h.service))"
} catch {
    Fail "backend injoignable sur $Api — lance d'abord .\target\release\uq_platform.exe"
    exit 1
}

# ─── 1. Création de deux comptes ───
Step "1. Création de comptes (POST /api/account/create)"
$stamp = Get-Date -Format 'HHmmss'
$suffix = -join ((65..90) | Get-Random -Count 4 | ForEach-Object { [char]$_ })
$json = @{ 'Content-Type' = 'application/json' }

function New-TestAccount($prenom, $nom, $pwd, $tel) {
    $body = @{
        prenom = $prenom; nom = $nom; password = $pwd
        date_naissance = '1990-05-14'; lieu_naissance = 'Kinshasa'; pays = 'RDC'
        adresse = '12 Avenue Test'; telephone = $tel
    } | ConvertTo-Json
    Invoke-RestMethod "$Api/api/account/create" -Method POST -Headers $json -Body $body -TimeoutSec 60
}

$senderPwd = "TestUq${stamp}X"
$a = New-TestAccount "Verif$suffix" "Testeur" $senderPwd "+2438100$stamp"
$b = New-TestAccount "Verif$suffix" "Receveur" "TestUq${stamp}Y" "+2438101$stamp"

if ($a.uq_number -and $a.uq_number -match '^UQ-\d+$') { Pass "compte A créé : $($a.uq_number)" } else { Fail "compte A non créé" }
if ($b.uq_number -and $b.uq_number -match '^UQ-\d+$') { Pass "compte B créé : $($b.uq_number)" } else { Fail "compte B non créé" }
Info "cadenas A = $($a.cadenas) | code_promo = $($a.code_promo)"

$dbA = Join-Path $Base ("data/users/" + $a.uq_number.Replace('-','_').ToLower() + ".db")
$dbB = Join-Path $Base ("data/users/" + $b.uq_number.Replace('-','_').ToLower() + ".db")
if (Test-Path $dbA) { Pass "DB SQLite du compte A créée" } else { Fail "DB SQLite A absente" }
if (Test-Path $dbB) { Pass "DB SQLite du compte B créée" } else { Fail "DB SQLite B absente" }

$orbPath = Join-Path $Base 'data/block_orb_global.json'
$orb = Get-Content $orbPath -Raw | ConvertFrom-Json
if ($orb.comptes.PSObject.Properties.Name -contains $a.uq_number) { Pass "portefeuille A présent dans le BlockOrb" } else { Fail "portefeuille A absent du BlockOrb" }

# ─── 2. Connexion ───
Step "2. Connexion du compte A (step1 → step2 → finalize-user)"
$s1 = Invoke-RestMethod "$Api/api/secure/step1" -Method POST -Headers $json -Body (@{uq_number=$a.uq_number} | ConvertTo-Json) -TimeoutSec 30
$s2 = Invoke-RestMethod "$Api/api/secure/step2" -Method POST -Headers $json -Body (@{session_id=$s1.session_id; tfa_token=$s1.tfa_token; password=$senderPwd} | ConvertTo-Json) -TimeoutSec 30
$fin = Invoke-RestMethod "$Api/api/secure/finalize-user" -Method POST -Headers $json -Body (@{session_id=$s2.session_id; tfa_token=$s2.tfa_token} | ConvertTo-Json) -TimeoutSec 30
if ($fin.token) { Pass "token JWT obtenu" } else { Fail "pas de token" }
$auth = @{ 'Authorization' = "Bearer $($fin.token)"; 'Content-Type' = 'application/json' }

# ─── 3. Déverrouillage KYC sans mot de passe (ce que fait le frontend) ───
Step "3. Déverrouillage KYC (POST /api/account/verification/submit sans password)"
foreach ($acct in @($a, $b)) {
    try {
        $r = Invoke-RestMethod "$Api/api/account/verification/submit" -Method POST -Headers $json -Body (@{
            uq_number = $acct.uq_number; identity_name = 'Test Verif'; mobile_number = '+243810000000'
        } | ConvertTo-Json) -TimeoutSec 30
        if ($r.deverrouille -or $r.verified) { Pass "$($acct.uq_number) déverrouillé" } else { Fail "$($acct.uq_number) non déverrouillé : $($r | ConvertTo-Json -Compress)" }
    } catch {
        Fail "$($acct.uq_number) : HTTP $($_.Exception.Response.StatusCode.value__) au déverrouillage KYC"
    }
}

# ─── 4. UBI : le compte neuf se finance lui-même ───
Step "4. Réclamation UBI (finance le compte sans manipulation SQLite)"
try {
    $ubi = Invoke-RestMethod "$Api/api/ubi/claim" -Method POST -Headers $auth -Body (@{account=$a.uq_number} | ConvertTo-Json) -TimeoutSec 30
    if ($ubi.status -eq 'success' -and $ubi.amount_points -gt 0) {
        Pass "UBI crédité : +$($ubi.amount_points) points ($($ubi.amount_fxb) FXB)"
    } else {
        Fail "UBI non crédité : $($ubi | ConvertTo-Json -Compress)"
    }
} catch {
    Fail "UBI refusé (HTTP $($_.Exception.Response.StatusCode.value__)) : $(Read-ErrorBody $_)"
}

# Le 2e claim doit être refusé (cooldown 24 h)
# (curl plutôt qu'Invoke-RestMethod : sous PowerShell 5.1 le corps JSON des
#  réponses 4xx n'est pas lisible de façon fiable via l'exception)
$ubiFile = Join-Path $env:TEMP 'uq_verif_ubi.json'
(@{ account = $a.uq_number } | ConvertTo-Json) | Out-File -Encoding ascii $ubiFile
$corpsTxt = curl.exe -s -X POST "$Api/api/ubi/claim" -H "Content-Type: application/json" -H "Authorization: Bearer $($fin.token)" --data-binary "@$ubiFile"
try { $corps = $corpsTxt | ConvertFrom-Json } catch { $corps = $null }
if ($corps -and $corps.code -eq 'COOLDOWN') {
    Pass "cooldown UBI respecté ($($corps.message))"
} else {
    Fail "2e réclamation UBI non bloquée : $corpsTxt"
}

# ─── 5. Transfert ───
Step "5. Transfert A → B (500 points + 5 de frais, financés par l'UBI)"
$payload = @{ sender = $a.uq_number; recipient = $b.uq_number; amount_points = 500; fee_points = 5; memo = 'verif e2e' } | ConvertTo-Json
$payFile = Join-Path $env:TEMP 'uq_verif_payload.json'
$payload | Out-File -Encoding ascii $payFile
$resp = curl.exe -s -X POST "$Api/api/fixorb/send" -H "Content-Type: application/json" -H "Authorization: Bearer $($fin.token)" --data-binary "@$payFile" | ConvertFrom-Json
if ($resp.status -eq 'success') {
    Pass "transfert accepté — tx_hash = $($resp.tx_hash.Substring(0,16))..."
} else {
    Fail "transfert refusé : $($resp.message)"
}

# ─── 6. Contrôles de cohérence ───
Step "6. Contrôles (soldes, tables, traces, miroir BlockOrb, invariant)"
$py = (Get-Command python -ErrorAction SilentlyContinue).Source
if (-not $py) { $py = 'C:\Users\destin\AppData\Local\Programs\Python\Python314\python.exe' }

if (Test-Path $py) {
    # Le code Python est écrit dans un fichier temporaire
    # (évite les soucis de quoting PowerShell 5.1 → python)
    $checkFile = Join-Path $env:TEMP 'uq_verif_check.py'
    $pyCode = @'
import sqlite3, json, os, sys
base, uqA, uqB = sys.argv[1], sys.argv[2], sys.argv[3]
FEMTO = 10**18
def db(uq): return os.path.join(base, 'data', 'users', uq.replace('-', '_').lower() + '.db')
fails = 0

# UBI 1000 - (500 + 5) = 495 pour A ; 500 recus pour B
for uq, label, attendu, tx_min in [(uqA, 'A (expediteur)', 495, 2), (uqB, 'B (destinataire)', 500, 1)]:
    c = sqlite3.connect(db(uq))
    pts = c.execute('SELECT points FROM balance WHERE id=1').fetchone()[0]
    fxb = c.execute("SELECT balance FROM my_fixorb_units WHERE unit='FXB'").fetchone()[0]
    ntx = c.execute('SELECT COUNT(*) FROM transactions').fetchone()[0]
    print('   %-16s points=%-6s FXB=%-5s transactions=%s' % (label, pts, fxb, ntx))
    if pts != attendu:
        print('      !! points attendus', attendu); fails += 1
    if pts // 100 != fxb:
        print('      !! my_fixorb_units desynchronise'); fails += 1
    if ntx < tx_min:
        print('      !! transactions insuffisantes (min %d)' % tx_min); fails += 1

reg = os.path.join(base, 'data', 'fixorb_registry.json')
print('   registre FXB   :', 'present' if os.path.exists(reg) else 'ABSENT')
if not os.path.exists(reg):
    fails += 1

orb = json.load(open(os.path.join(base, 'data', 'block_orb_global.json'), encoding='utf-8'))
for uq in (uqA, uqB):
    p = orb['comptes'][uq]
    pts = sqlite3.connect(db(uq)).execute('SELECT points FROM balance WHERE id=1').fetchone()[0]
    attendu_femto = pts * FEMTO // 100
    miroir_ok = p['solde'] == attendu_femto
    print('   BlockOrb %-14s last_tx_hash=%s history=%d miroir=%s' % (
        uq, (p['last_tx_hash'] or 'None')[:12], len(p['history']), 'OK' if miroir_ok else 'DIVERGENT'))
    if not p['last_tx_hash'] or len(p['history']) < 1:
        fails += 1
    if not miroir_ok:
        print('      !! BlockOrb %s != %s (points x 10^16)' % (p['solde'], attendu_femto)); fails += 1

total = sum(orb['cases']) + orb['ubi_enveloppe'] + sum(p['solde'] for p in orb['comptes'].values())
invariant = total == 40_000_000_000 * FEMTO
print('   invariant 40 Md:', 'EXACT' if invariant else 'CASSE (%s)' % total)
if not invariant:
    fails += 1
print('   block_number   :', orb['block_number'])
sys.exit(1 if fails else 0)
'@
    Set-Content -Path $checkFile -Value $pyCode -Encoding UTF8
    & $py $checkFile $Base $a.uq_number $b.uq_number
    if ($LASTEXITCODE -eq 0) { Pass "toutes les vérifications de données sont bonnes" } else { Fail "incohérences détectées (voir ci-dessus)" }
} else {
    Fail "python introuvable — contrôles de données ignorés"
}

Step "RESULTAT"
Write-Host "  $ok réussite(s), $ko échec(s)" -ForegroundColor $(if ($ko -eq 0) { 'Green' } else { 'Red' })
Write-Host ""
Write-Host "  Comptes de test créés : $($a.uq_number) et $($b.uq_number)" -ForegroundColor Gray
Write-Host "  Pour les supprimer    : .\cleanup_test_accounts.ps1 -UqNumbers $($a.uq_number),$($b.uq_number) -Execute" -ForegroundColor Gray
exit $ko
