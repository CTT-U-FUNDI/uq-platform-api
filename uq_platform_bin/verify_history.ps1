# ═══════════════════════════════════════════════════════════════
# 🧪 VERIFICATION — BLOCKORB TAILLE FIXE + HISTORIQUES LOCAUX
#                   + RECUPERATION PAR VOISINS + AUTO-CLEANUP
# ═══════════════════════════════════════════════════════════════
#
# Scénario (5 comptes neufs) :
#   A : expéditeur (finance par l'UBI)
#   B : perd son historique → le récupère grâce aux voisins
#   C : voisin (reçoit de A) + validateur
#   D : voisin validateur
#   E : compte sacrifié pour le test de falsification du scellé
#
# Vérifie :
#   1. BlockOrb à taille fixe : aucun historique, < 50 KB, invariant exact
#   2. Historique local : fxb_id + prev_hash + block_number + chaînage
#   3. Scellé par le cadenas : intact / falsification détectée
#   4. Récupération par voisins : demande → fragments → 3 validations → OK
#   5. Auto-suppression > 1 an
#
# Usage : .\verify_history.ps1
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

function New-Compte($nom, $pwd, $telIdx) {
    $r = Invoke-RestMethod "$Api/api/account/create" -Method POST -Headers $json -Body (@{
        prenom = "Hist$sfx"; nom = $nom; password = $pwd
        date_naissance = '1992-02-02'; lieu_naissance = 'Kinshasa'; pays = 'RDC'
        adresse = '1 Rue Test'; telephone = "+2439$telIdx$stamp"
    } | ConvertTo-Json) -TimeoutSec 60
    Invoke-RestMethod "$Api/api/account/verification/submit" -Method POST -Headers $json `
        -Body (@{ uq_number = $r.uq_number; identity_name = 'Test' } | ConvertTo-Json) -TimeoutSec 30 | Out-Null
    return $r.uq_number
}

function Get-Token($uq, $pwd) {
    $s1 = Invoke-RestMethod "$Api/api/secure/step1" -Method POST -Headers $json -Body (@{uq_number=$uq} | ConvertTo-Json) -TimeoutSec 30
    $s2 = Invoke-RestMethod "$Api/api/secure/step2" -Method POST -Headers $json -Body (@{session_id=$s1.session_id; tfa_token=$s1.tfa_token; password=$pwd} | ConvertTo-Json) -TimeoutSec 30
    $fin = Invoke-RestMethod "$Api/api/secure/finalize-user" -Method POST -Headers $json -Body (@{session_id=$s2.session_id; tfa_token=$s2.tfa_token} | ConvertTo-Json) -TimeoutSec 30
    return $fin.token
}

function Send-Tx($token, $from, $to, $amount, $fee) {
    $f = Join-Path $env:TEMP 'uq_hist_tx.json'
    (@{ sender=$from; recipient=$to; amount_points=$amount; fee_points=$fee; memo='test histo' } | ConvertTo-Json) | Out-File -Encoding ascii $f
    return (curl.exe -s -X POST "$Api/api/fixorb/send" -H "Content-Type: application/json" -H "Authorization: Bearer $token" --data-binary "@$f" | ConvertFrom-Json)
}

function Post-Json($url, $token, $obj) {
    $f = Join-Path $env:TEMP 'uq_hist_body.json'
    ($obj | ConvertTo-Json) | Out-File -Encoding ascii $f
    $args = @('-s', '-X', 'POST', $url, '-H', 'Content-Type: application/json')
    if ($token) { $args += @('-H', "Authorization: Bearer $token") }
    $args += @('--data-binary', "@$f")
    return (curl.exe @args | ConvertFrom-Json)
}

# ─── 0. Backend ───
Step "0. Backend"
try { $h = Invoke-RestMethod "$Api/api/health" -TimeoutSec 5; Pass "backend en ligne" }
catch { Fail "backend injoignable"; exit 1 }

# ─── 1. Comptes ───
Step "1. Création de 5 comptes (A expéditeur, B perd son historique, C/D voisins, E sacrifié)"
$pwdA = "Hist${stamp}Aa1"; $pwdB = "Hist${stamp}Bb1"; $pwdC = "Hist${stamp}Cc1"
$pwdD = "Hist${stamp}Dd1"; $pwdE = "Hist${stamp}Ee1"
$A = New-Compte 'Alpha' $pwdA '10'
$B = New-Compte 'Bravo' $pwdB '11'
$C = New-Compte 'Charlie' $pwdC '12'
$D = New-Compte 'Delta' $pwdD '13'
$E = New-Compte 'Echo' $pwdE '14'
Pass "A=$A  B=$B  C=$C  D=$D  E=$E"

$tA = Get-Token $A $pwdA
$tB = Get-Token $B $pwdB
$tC = Get-Token $C $pwdC
$tD = Get-Token $D $pwdD
$tE = Get-Token $E $pwdE
Pass "5 jetons obtenus"

# ─── 2. Activité : UBI puis deux transferts ───
Step "2. Activité économique (UBI + transferts A→B et A→C)"
$ubi = Post-Json "$Api/api/ubi/claim" $tA @{ account = $A }
if ($ubi.status -eq 'success') { Pass "UBI crédité : +$($ubi.amount_points) points" } else { Fail "UBI : $($ubi.message)" }

$txB = Send-Tx $tA $A $B 400 4
$txC = Send-Tx $tA $A $C 400 4
if ($txB.status -eq 'success' -and $txC.status -eq 'success') { Pass "2 transferts réussis" } else { Fail "transfert : $($txB.message) / $($txC.message)" }

# ─── 3. BlockOrb à taille fixe ───
Step "3. BlockOrb à taille fixe"
$size = Invoke-RestMethod "$Api/api/history/blockorb/size" -TimeoutSec 20
Info "octets=$($size.blockorb_octets) / max=$($size.maximum_octets) | comptes=$($size.comptes) | bloc=$($size.block_number)"
if ($size.taille_ok) { Pass "taille sous la limite (≤ 50 KB)" } else { Fail "BlockOrb trop gros : $($size.blockorb_octets) octets" }
if ($size.contient_historique -eq $false) { Pass "aucun historique dans le BlockOrb" } else { Fail "le BlockOrb contient encore un historique" }
if ($size.invariant_ok) { Pass "invariant 40 Md FXB exact" } else { Fail "invariant cassé" }

$orbRaw = Get-Content (Join-Path $Base 'data/block_orb_global.json') -Raw
if ($orbRaw -notmatch '"history"') { Pass "le fichier JSON ne contient plus de champ 'history'" } else { Fail "champ 'history' encore présent dans le fichier" }
if ($orbRaw -match '"last_block_hash"') { Pass "hash de bloc global présent (chaînage)" } else { Fail "last_block_hash absent" }

# ─── 4. Historique local + chaînage ───
Step "4. Historique local de A (fxb_id, prev_hash, block_number, chaînage)"
$chainA = Invoke-RestMethod "$Api/api/history/$A/chain" -Headers @{Authorization="Bearer $tA"} -TimeoutSec 30
Info "transactions=$($chainA.total) | chaine_valide=$($chainA.chaine_valide) | hash=$($chainA.chain_hash.Substring(0,16))..."
if ($chainA.total -ge 3) { Pass "A a bien 3 lignes (UBI + 2 envois)" } else { Fail "A n'a que $($chainA.total) ligne(s)" }
if ($chainA.chaine_valide) { Pass "chaînage prev_hash correct" } else { Fail "chaînage rompu" }

# L'API renvoie la chaine du plus recent au plus ancien : on la remet
# dans l'ordre chronologique pour verifier le chainage.
$txList = @($chainA.transactions)
[array]::Reverse($txList)
$chainOk = $true
for ($i = 1; $i -lt $txList.Count; $i++) {
    if ($txList[$i].prev_hash -ne $txList[$i-1].fxb_id) { $chainOk = $false }
}
if ($chainOk) { Pass "vérification ligne à ligne du chaînage" } else { Fail "rupture de chaîne détectée" }

$stA = Invoke-RestMethod "$Api/api/history/$A" -Headers @{Authorization="Bearer $tA"} -TimeoutSec 30
if ($stA.historique.integre) { Pass "scellé intact (verrouillé par le cadenas)" } else { Fail "scellé non intègre" }
if ($stA.historique.cadenas_present) { Pass "cadenas présent dans le scellé" } else { Fail "cadenas absent du scellé" }

# ─── 5. Falsification détectée (compte E sacrifié) ───
Step "5. Détection de falsification (compte E)"
Post-Json "$Api/api/ubi/claim" $tE @{ account = $E } | Out-Null
$verifAvant = Invoke-RestMethod "$Api/api/history/$E/verify" -Method POST -Headers @{Authorization="Bearer $tE"} -TimeoutSec 30
if ($verifAvant.integre) { Pass "E : scellé intègre avant falsification" } else { Fail "E : scellé déjà non intègre" }

$py = (Get-Command python -ErrorAction SilentlyContinue).Source
if (-not $py) { $py = 'C:\Users\destin\AppData\Local\Programs\Python\Python314\python.exe' }
$dbE = Join-Path $Base ("data/users/" + $E.Replace('-','_').ToLower() + ".db")
& $py -c "import sqlite3,sys;c=sqlite3.connect(sys.argv[1]);c.execute('UPDATE transactions SET amount=999999 WHERE id=(SELECT MIN(id) FROM transactions)');c.commit();print('   ligne modifiee manuellement (amount=999999)')" $dbE
$verifApres = Invoke-RestMethod "$Api/api/history/$E/verify" -Method POST -Headers @{Authorization="Bearer $tE"} -TimeoutSec 30
if (-not $verifApres.integre) { Pass "falsification DETECTEE (integre=false)" } else { Fail "falsification non détectée !" }

# ─── 6. Récupération par voisins ───
Step "6. Récupération par voisins (B perd tout son historique)"
$dbB = Join-Path $Base ("data/users/" + $B.Replace('-','_').ToLower() + ".db")
& $py -c "import sqlite3,sys;c=sqlite3.connect(sys.argv[1]);n=c.execute('DELETE FROM transactions').rowcount;c.commit();print('   %d ligne(s) supprimee(s) chez B (simulation de perte)' % n)" $dbB
$stB = Invoke-RestMethod "$Api/api/history/$B" -Headers @{Authorization="Bearer $tB"} -TimeoutSec 30
Info "B : tx_count=$($stB.historique.tx_count) après la perte"
if ($stB.historique.tx_count -eq 0) { Pass "historique de B vidé (perte simulée)" } else { Fail "l'historique de B n'est pas vide" }

# Étape 1 : B publie la demande
$dem = Post-Json "$Api/api/history/request-recovery" $tB @{ lost_uq = $B; date_range = "2020-01-01 to 2035-12-31"; reason = "telephone casse" }
if ($dem.request_id) { Pass "étape 1 : demande publiée ($($dem.request_id.Substring(0,12))...)" } else { Fail "étape 1 : $($dem.message)" }
$reqId = $dem.request_id

# Le voisin A voit la demande
$pending = Invoke-RestMethod "$Api/api/history/pending-requests" -Headers @{Authorization="Bearer $tA"} -TimeoutSec 30
if ($pending.demandes | Where-Object { $_.request_id -eq $reqId }) { Pass "la demande est visible par les voisins" } else { Fail "demande invisible" }

# Étape 2 : A fournit ses fragments
$frag = Post-Json "$Api/api/history/provide-fragment" $tA @{ request_id = $reqId }
if ($frag.fragments_envoyes -ge 1) { Pass "étape 2 : A fournit $($frag.fragments_envoyes) fragment(s)" } else { Fail "étape 2 : $($frag.message)" }

# Un tiers non concerné ne peut pas fournir de fragment
$fragTiers = Post-Json "$Api/api/history/provide-fragment" $tD @{ request_id = $reqId }
if ($fragTiers.fragments_envoyes -eq 0 -or $fragTiers.status -eq 'error') { Pass "un voisin non concerné (D) ne fournit rien" } else { Fail "D a fourni des fragments alors qu'il n'est pas concerné" }

# Étape 4 : validations (A compte via son fragment, puis C et D)
$vC = Post-Json "$Api/api/history/validate-recovery" $tC @{ request_id = $reqId; approved = $true; comment = "je confirme" }
$vD = Post-Json "$Api/api/history/validate-recovery" $tD @{ request_id = $reqId; approved = $true; comment = "je confirme" }
Info "confirmations=$($vD.recovery.confirmations)/$($vD.recovery.minimum_requis) | statut=$($vD.recovery.statut)"
if ($vD.recovery.valide) { Pass "étape 4 : historique validé par 3 voisins" } else { Fail "validation incomplète : $($vD.recovery.confirmations) confirmation(s)" }

# Étape 3 : reconstitution chez B
$recon = Post-Json "$Api/api/history/reconstruct" $tB @{ request_id = $reqId }
if ($recon.transactions_reconstruites -ge 1) { Pass "étape 3 : $($recon.transactions_reconstruites) transaction(s) reconstruite(s)" } else { Fail "étape 3 : $($recon.message)" }

$stB2 = Invoke-RestMethod "$Api/api/history/$B" -Headers @{Authorization="Bearer $tB"} -TimeoutSec 30
Info "B : tx_count=$($stB2.historique.tx_count) | integre=$($stB2.historique.integre)"
if ($stB2.historique.tx_count -ge 1) { Pass "B a retrouvé son historique" } else { Fail "historique de B toujours vide" }

# ─── 7. Les soldes n'ont pas bougé ───
Step "7. Invariant : la récupération ne touche PAS aux soldes"
# Le code Python passe par un fichier temporaire (quoting PowerShell 5.1 → python)
$pyChk = Join-Path $env:TEMP 'uq_hist_check.py'
@'
import sqlite3, sys
c = sqlite3.connect(sys.argv[1])
pts = c.execute("SELECT points FROM balance WHERE id=1").fetchone()[0]
rec = c.execute("SELECT COUNT(*) FROM transactions WHERE status='recovered'").fetchone()[0]
print("%d|%d" % (pts, rec))
'@ | Set-Content -Path $pyChk -Encoding UTF8
$chk = & $py $pyChk $dbB
$parts = $chk.Trim().Split('|')
Info "B : points=$($parts[0]) | lignes marquées 'recovered'=$($parts[1])"
if ([int]$parts[0] -eq 400) { Pass "solde de B intact (400 points = le transfert reçu)" } else { Fail "solde de B modifié : $($parts[0])" }
if ([int]$parts[1] -ge 1) { Pass "les lignes reconstruites sont marquées 'recovered'" } else { Fail "aucune ligne marquée 'recovered'" }

$size2 = Invoke-RestMethod "$Api/api/history/blockorb/size" -TimeoutSec 20
if ($size2.invariant_ok -and $size2.taille_ok) { Pass "invariant 40 Md + taille fixe toujours respectés" } else { Fail "invariant ou taille cassés après récupération" }

# ─── 8. Auto-suppression > 1 an ───
Step "8. Auto-suppression des historiques > 1 an"
$pyOld = Join-Path $env:TEMP 'uq_hist_old.py'
@'
import sqlite3, sys, time
c = sqlite3.connect(sys.argv[1])
uq = sys.argv[2]
vieux = int(time.time()) - 400 * 24 * 3600
c.execute(
    "INSERT INTO transactions (tx_type, amount, fee, counterparty, memo, created_at,"
    " sender_uq, recipient_uq, status, fxb_id, prev_hash, block_number)"
    " VALUES ('send', 50, 0, 'UQ-VIEUX', 'test 400 jours', ?, ?, 'UQ-VIEUX', 'old', 'veux', '', 0)",
    (vieux, uq),
)
c.commit()
print("   1 ligne vieille de 400 jours inseree")
'@ | Set-Content -Path $pyOld -Encoding UTF8
& $py $pyOld $dbB $B
# force = true : la purge au login a deja pose le marqueur 24 h de ce compte
$clean = Post-Json "$Api/api/history/cleanup-old" $tB @{ uq = $B; force = $true }
Info "lignes supprimées=$($clean.lignes_supprimees) | âge max=$($clean.age_max_jours) jours"
if ($clean.lignes_supprimees -ge 1) { Pass "purge > 1 an effectuée" } else { Fail "aucune ligne purgée" }
$pyCount = Join-Path $env:TEMP 'uq_hist_count.py'
@'
import sqlite3, sys
c = sqlite3.connect(sys.argv[1])
print(c.execute("SELECT COUNT(*) FROM transactions WHERE counterparty='UQ-VIEUX'").fetchone()[0])
'@ | Set-Content -Path $pyCount -Encoding UTF8
$apres = & $py $pyCount $dbB
if ([int]$apres -eq 0) { Pass "la ligne ancienne a bien disparu" } else { Fail "la ligne ancienne est toujours là" }

Step "RESULTAT"
Write-Host "  $ok réussite(s), $ko échec(s)" -ForegroundColor $(if ($ko -eq 0) { 'Green' } else { 'Red' })
Write-Host "  Comptes de test : $A $B $C $D $E" -ForegroundColor Gray
exit $ko
