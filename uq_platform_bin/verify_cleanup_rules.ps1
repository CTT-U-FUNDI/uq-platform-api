# ═══════════════════════════════════════════════════════════════
# 🧹 VERIFICATION DES 3 REGLES D'AUTO-SUPPRESSION
# ═══════════════════════════════════════════════════════════════
#
#   REGLE 1 — suppression PAR TRANSACTION (jamais en masse)
#   REGLE 2 — suppression PAR COMPTE (jamais globale)
#   REGLE 3 — LIMIT 1 + une passe maximum par 24 h
#
# Usage : .\verify_cleanup_rules.ps1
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
$py = (Get-Command python -ErrorAction SilentlyContinue).Source
if (-not $py) { $py = 'C:\Users\destin\AppData\Local\Programs\Python\Python314\python.exe' }

function New-Compte($nom, $pwd, $tel) {
    $r = Invoke-RestMethod "$Api/api/account/create" -Method POST -Headers $json -Body (@{
        prenom = "Clean$sfx"; nom = $nom; password = $pwd
        date_naissance = '1990-03-03'; lieu_naissance = 'Kinshasa'; pays = 'RDC'
        adresse = '1 Rue Purge'; telephone = $tel
    } | ConvertTo-Json) -TimeoutSec 60
    Invoke-RestMethod "$Api/api/account/verification/submit" -Method POST -Headers $json `
        -Body (@{ uq_number = $r.uq_number; identity_name = 'Test' } | ConvertTo-Json) -TimeoutSec 30 | Out-Null
    return $r.uq_number
}

function Get-Token($uq, $pwd) {
    $s1 = Invoke-RestMethod "$Api/api/secure/step1" -Method POST -Headers $json -Body (@{uq_number=$uq} | ConvertTo-Json) -TimeoutSec 30
    $s2 = Invoke-RestMethod "$Api/api/secure/step2" -Method POST -Headers $json -Body (@{session_id=$s1.session_id; tfa_token=$s1.tfa_token; password=$pwd} | ConvertTo-Json) -TimeoutSec 30
    (Invoke-RestMethod "$Api/api/secure/finalize-user" -Method POST -Headers $json -Body (@{session_id=$s2.session_id; tfa_token=$s2.tfa_token} | ConvertTo-Json) -TimeoutSec 30).token
}

function Post-Json($url, $token, $obj) {
    $f = Join-Path $env:TEMP 'uq_clean_body.json'
    ($obj | ConvertTo-Json) | Out-File -Encoding ascii $f
    $a = @('-s', '-X', 'POST', $url, '-H', 'Content-Type: application/json')
    if ($token) { $a += @('-H', "Authorization: Bearer $token") }
    $a += @('--data-binary', "@$f")
    return (curl.exe @a | ConvertFrom-Json)
}

function Etat-DB($db) {
    $pyFile = Join-Path $env:TEMP 'uq_clean_state.py'
    @'
import sqlite3, sys
c = sqlite3.connect(sys.argv[1])
total = c.execute("SELECT COUNT(*) FROM transactions").fetchone()[0]
exp = c.execute("SELECT COUNT(*) FROM transactions WHERE counterparty LIKE 'VIEUX-%'").fetchone()[0]
rec = c.execute("SELECT COUNT(*) FROM transactions WHERE counterparty LIKE 'RECENT-%'").fetchone()[0]
mk = c.execute("SELECT COALESCE(value,'0') FROM settings WHERE key='history_last_cleanup_at'").fetchone()
print("%d|%d|%d|%s" % (total, exp, rec, mk[0] if mk else 0))
'@ | Set-Content -Path $pyFile -Encoding UTF8
    return (& $py $pyFile $db).Trim()
}

function Inserer-Lignes($db, $uq) {
    $pyFile = Join-Path $env:TEMP 'uq_clean_insert.py'
    @'
import sqlite3, sys, time
c = sqlite3.connect(sys.argv[1]); uq = sys.argv[2]
now = int(time.time())
lignes = [
    (400, 'VIEUX-400'),   # expiree
    (366, 'VIEUX-366'),   # expiree
    (364, 'RECENT-364'),  # RESTE (364 jours)
    (10,  'RECENT-10'),   # reste
]
for age, tag in lignes:
    c.execute(
        "INSERT INTO transactions (tx_type, amount, fee, counterparty, memo, created_at,"
        " sender_uq, recipient_uq, status, fxb_id, prev_hash, block_number)"
        " VALUES ('send', 10, 0, ?, 'test purge', ?, ?, ?, 'test', ?, '', 0)",
        (tag, now - age * 86400, uq, tag, tag),
    )
c.commit()
print("   4 lignes inserees (400j, 366j, 364j, 10j)")
'@ | Set-Content -Path $pyFile -Encoding UTF8
    & $py $pyFile $db $uq
}

# ─── 0. Backend ───
Step "0. Backend"
try { Invoke-RestMethod "$Api/api/health" -TimeoutSec 5 | Out-Null; Pass "backend en ligne" }
catch { Fail "backend injoignable"; exit 1 }

# ─── 1. Deux comptes ───
Step "1. Deux comptes (A = purgé, B = témoin qui ne doit JAMAIS être touché)"
$A = New-Compte 'Purge' "Clean${stamp}Aa1" "+24371$stamp"
$B = New-Compte 'Temoin' "Clean${stamp}Bb1" "+24372$stamp"
Pass "A=$A  B=$B"
$tA = Get-Token $A "Clean${stamp}Aa1"
$tB = Get-Token $B "Clean${stamp}Bb1"
Pass "jetons obtenus"

$dbA = Join-Path $Base ("data/users/" + $A.Replace('-','_').ToLower() + ".db")
$dbB = Join-Path $Base ("data/users/" + $B.Replace('-','_').ToLower() + ".db")

# ─── 2. RÈGLE 1 : par transaction ───
Step "2. REGLE 1 — suppression PAR TRANSACTION (pas en masse)"
Inserer-Lignes $dbA $A
$av = Etat-DB $dbA
Info "A avant purge : total=$($av.Split('|')[0]) | expirées=$($av.Split('|')[1]) | récentes=$($av.Split('|')[2])"
if ([int]$av.Split('|')[1] -eq 2) { Pass "2 lignes expirées présentes" } else { Fail "jeu de test incorrect" }

$r1 = Post-Json "$Api/api/history/cleanup-old" $tA @{ force = $true }
$mid = Etat-DB $dbA
Info "après 1re passe : expirées=$($mid.Split('|')[1]) | supprimées=$($r1.lignes_supprimees)"
if ($r1.lignes_supprimees -eq 1) { Pass "1re passe : UNE SEULE transaction supprimée (MAX=1)" } else { Fail "1re passe : $($r1.lignes_supprimees) suppression(s) au lieu de 1" }
if ([int]$mid.Split('|')[1] -eq 1) { Pass "il reste 1 expirée : elle partira à la passe suivante (1/jour)" } else { Fail "reste inattendu : $($mid.Split('|')[1])" }

# 2e passe forcée = simulation du lendemain
$r1b = Post-Json "$Api/api/history/cleanup-old" $tA @{ force = $true }
$ap = Etat-DB $dbA
Info "A après 2 passes : total=$($ap.Split('|')[0]) | expirées=$($ap.Split('|')[1]) | récentes=$($ap.Split('|')[2])"
if ([int]$ap.Split('|')[1] -eq 0) { Pass "les 2 lignes expirées ont été supprimées, une par une" } else { Fail "lignes expirées restantes : $($ap.Split('|')[1])" }
if ([int]$ap.Split('|')[2] -eq 2) { Pass "les lignes de 364 j et 10 j sont INTACTES" } else { Fail "des lignes récentes ont été supprimées !" }
if ($r1.mode -match 'par transaction') { Pass "mode annoncé : $($r1.mode)" } else { Fail "mode inattendu : $($r1.mode)" }

# ─── 3. RÈGLE 3 : une passe par 24 h ───
Step "3. REGLE 3 — une seule passe par 24 h + LIMIT 1"
Inserer-Lignes $dbA $A
$r2 = Post-Json "$Api/api/history/cleanup-old" $tA @{}
Info "2e appel immédiat : supprimées=$($r2.lignes_supprimees) | déjà purgé=$($r2.deja_purge_recemment) | reste=$($r2.reste_a_purger)"
if ($r2.deja_purge_recemment -and $r2.lignes_supprimees -eq 0) { Pass "2e passe refusée dans les 24 h (marqueur)" } else { Fail "la 2e passe a purgé sans attendre 24 h" }
$ap2 = Etat-DB $dbA
if ([int]$ap2.Split('|')[1] -eq 2) { Pass "les 2 lignes expirées sont toujours là (purge reportée)" } else { Fail "purge effectuée malgré le marqueur" }

$r3 = Post-Json "$Api/api/history/cleanup-old" $tA @{ force = $true }
Info "appel forcé : supprimées=$($r3.lignes_supprimees) | reste=$($r3.reste_a_purger)"
if ($r3.lignes_supprimees -ge 1) { Pass "purge forcée effectuée (utile pour les tests)" } else { Fail "purge forcée sans effet" }

# ─── 4. RÈGLE 2 : par compte ───
Step "4. REGLE 2 — purge PAR COMPTE (jamais globale)"
Inserer-Lignes $dbA $A
Inserer-Lignes $dbB $B
$etatB1 = Etat-DB $dbB
Info "B (témoin) avant : expirées=$($etatB1.Split('|')[1])"

$interdit = Post-Json "$Api/api/history/cleanup-old" $tA @{ uq = $B }
Info "A tente de purger B : $($interdit.message)"
if ($interdit.status -eq 'error') { Pass "purge du compte d'autrui REFUSÉE" } else { Fail "A a pu purger le compte de B !" }

$etatB2 = Etat-DB $dbB
if ([int]$etatB2.Split('|')[1] -eq [int]$etatB1.Split('|')[1]) { Pass "B est intact (aucune purge globale)" } else { Fail "des lignes de B ont disparu" }

# ─── 5. Purge au login du compte ───
Step "5. Purge déclenchée au login DU COMPTE (cycle indépendant)"
# On remet le marqueur de A à zéro pour simuler un nouveau cycle
$pyFile = Join-Path $env:TEMP 'uq_clean_reset.py'
@'
import sqlite3, sys
c = sqlite3.connect(sys.argv[1])
c.execute("UPDATE settings SET value='0' WHERE key='history_last_cleanup_at'")
c.commit()
'@ | Set-Content -Path $pyFile -Encoding UTF8
& $py $pyFile $dbA
$avantLogin = Etat-DB $dbA
$null = Get-Token $A "Clean${stamp}Aa1"
$apresLogin = Etat-DB $dbA
Info "A avant login : expirées=$($avantLogin.Split('|')[1]) → après login : expirées=$($apresLogin.Split('|')[1])"
if ([int]$apresLogin.Split('|')[1] -lt [int]$avantLogin.Split('|')[1]) { Pass "la purge s'est déclenchée au login du compte" } else { Fail "aucune purge au login" }

$etatB3 = Etat-DB $dbB
if ([int]$etatB3.Split('|')[1] -eq [int]$etatB1.Split('|')[1]) { Pass "B toujours intact après le login de A" } else { Fail "B a été purgé lors du login de A" }

Step "RESULTAT"
Write-Host "  $ok réussite(s), $ko échec(s)" -ForegroundColor $(if ($ko -eq 0) { 'Green' } else { 'Red' })
Write-Host "  Comptes de test : $A (purgé) et $B (témoin)" -ForegroundColor Gray
exit $ko
