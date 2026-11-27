# ═══════════════════════════════════════════════════════════════
# 🔎 SONDE SECURITE — requetes SANS JWT sur des routes sensibles
# ═══════════════════════════════════════════════════════════════
#
# Objectif : confirmer (ou infirmer) l'audit statique en interrogeant
# le backend SANS aucun jeton. Une route qui repond 200 avec des
# donnees reelles est une fuite averee.
#
# Usage : .\probe_securite.ps1
# ═══════════════════════════════════════════════════════════════

$ErrorActionPreference = 'Continue'
$Api = 'http://127.0.0.1:5000'
$ok = 0; $fuite = 0; $protege = 0

function Test-SansAuth($methode, $chemin, $corps, $libelle) {
    $curlArgs = @('-s', '-o', "$env:TEMP\probe.txt", '-w', '%{http_code}', '-X', $methode, "$Api$chemin")
    if ($corps) { $curlArgs += @('-H', 'Content-Type: application/json', '--data-binary', $corps) }
    $code = & curl.exe @curlArgs
    $taille = (Get-Item "$env:TEMP\probe.txt" -ErrorAction SilentlyContinue).Length
    $extrait = ''
    if ($taille -gt 0) {
        $extrait = (Get-Content "$env:TEMP\probe.txt" -Raw)
        if ($extrait.Length -gt 90) { $extrait = $extrait.Substring(0, 90) + '…' }
        $extrait = $extrait -replace "`r|`n", ' '
    }

    $verdict = 'PROTEGE'
    if ($code -eq '200' -and $taille -gt 40) { $verdict = 'FUITE' }

    $script:total++
    if ($verdict -eq 'FUITE') { $script:fuite++ } else { $script:protege++ }

    $couleur = if ($verdict -eq 'FUITE') { 'Red' } else { 'Green' }
    Write-Host ("  [{0,-7}] {1,-4} {2,-46} {3}" -f $verdict, $code, $chemin, $libelle) -ForegroundColor $couleur
    if ($verdict -eq 'FUITE') { Write-Host "             -> $extrait" -ForegroundColor DarkGray }
}

$total = 0

Write-Host "`n=== 1. Donnees privees d'un compte (sans JWT) ===" -ForegroundColor Cyan
Test-SansAuth 'GET' '/api/account/infos/UQ-00000001' $null 'infos compte owner'
Test-SansAuth 'GET' '/api/core/balance/UQ-00000001' $null 'solde BlockOrb owner'
Test-SansAuth 'GET' '/api/core/cadeaux/UQ-00000001' $null 'comptes cadeaux owner'
Test-SansAuth 'GET' '/api/account/devices/UQ-00000001' $null 'appareils du owner'
Test-SansAuth 'GET' '/api/journal/export/UQ-00000001' $null 'journal comptable owner'
Test-SansAuth 'GET' '/api/journal/summary/UQ-00000001' $null 'resume journal owner'
Test-SansAuth 'GET' '/api/account/verification/UQ-00000001' $null 'statut KYC owner'
Test-SansAuth 'GET' '/api/fixorb/history/UQ-00000001' $null 'historique fixorb owner'
Test-SansAuth 'GET' '/api/invoices/by-user/UQ-00000001' $null 'factures owner'
Test-SansAuth 'GET' '/api/notifications/UQ-00000001' $null 'notifications owner'
Test-SansAuth 'GET' '/api/dashboard/UQ-00000001' $null 'tableau de bord owner'
Test-SansAuth 'GET' '/api/chat/inbox/UQ-00000001' $null 'boite de reception chat'
Test-SansAuth 'GET' '/api/contact/shared/UQ-00000001' $null 'contacts partages'
Test-SansAuth 'GET' '/api/mailbox/UQ-00000001' $null 'mailbox owner'
Test-SansAuth 'GET' '/api/reputation/UQ-00000001' $null 'reputation owner'
Test-SansAuth 'GET' '/api/core/cadeaux/UQ-732688531' $null 'cadeaux autre compte'

Write-Host "`n=== 2. Actions sensibles (sans JWT) ===" -ForegroundColor Cyan
Test-SansAuth 'POST' '/api/account/pin/status' '{"uq_number":"UQ-00000001"}' 'statut PIN owner'
Test-SansAuth 'POST' '/api/account/pin/verify-password' '{"uq_number":"UQ-00000001","password":"test"}' 'verif mot de passe'
Test-SansAuth 'POST' '/api/account/devices/revoke' '{"uq_number":"UQ-00000001"}' 'revocation appareils'
Test-SansAuth 'POST' '/api/account/avatar/get' '{"uq_number":"UQ-00000001"}' 'avatar owner'
Test-SansAuth 'POST' '/api/account/password/change' '{"uq_number":"UQ-00000001","new_password":"Xx123456"}' 'CHANGEMENT MOT DE PASSE'
Test-SansAuth 'POST' '/api/account/verify' '{"account_id":"UQ-00000001"}' 'verification compte'
Test-SansAuth 'POST' '/api/2fa/enroll' '{"uq_number":"UQ-00000001"}' 'enrolement 2FA'
Test-SansAuth 'POST' '/api/blackkey/sign' '{"data":"test"}' 'signature blackkey'
Test-SansAuth 'POST' '/api/core/init' '{}' 'init BlockOrb'
Test-SansAuth 'POST' '/api/core/send' '{"from":"UQ-00000001","to":"UQ-732688531","amount":1}' 'ENVOI BlockOrb'
Test-SansAuth 'POST' '/api/core/ubi/claim' '{"user":"UQ-00000001"}' 'claim UBI BlockOrb'

Write-Host "`n=== 3. Routes PUBLIQUES attendues (doivent repondre 200) ===" -ForegroundColor Cyan
Test-SansAuth 'GET' '/api/health' $null 'sante (public assume)'
Test-SansAuth 'GET' '/api/price/all' $null 'prix (public assume)'
Test-SansAuth 'GET' '/api/oracle/fiat' $null 'oracle fiat (public assume)'
Test-SansAuth 'GET' '/api/account/UQ-00000001/public' $null 'identite publique (assume)'
Test-SansAuth 'GET' '/api/account/UQ-00000001/qr.png' $null 'QR reception (assume)'
Test-SansAuth 'GET' '/api/cases/stats' $null 'stats 6 cases (assume)'
Test-SansAuth 'GET' '/api/blockchain/supply' $null 'masse totale (assume)'
Test-SansAuth 'GET' '/api/uq/pseudos?search=uq' $null 'annuaire pseudos (assume)'

Write-Host "`n=== 4. Routes OWNER (doivent etre refusees sans JWT) ===" -ForegroundColor Cyan
Test-SansAuth 'GET' '/api/treasury/status' $null 'tresorerie'
Test-SansAuth 'GET' '/api/treasury/wallets' $null 'portefeuilles tresorerie'
Test-SansAuth 'GET' '/api/distribution/stats' $null 'distribution'
Test-SansAuth 'GET' '/api/kyc/queue' $null 'file KYC'
Test-SansAuth 'POST' '/api/core/reconcile' '{}' 'reconciliation BlockOrb'
Test-SansAuth 'GET' '/api/validator/list' $null 'validateurs'
Test-SansAuth 'GET' '/api/counter/transactions' $null 'compteur transactions'

Write-Host "`n=== RESULTAT ===" -ForegroundColor Cyan
Write-Host "  $total route(s) testee(s) sans JWT : $fuite FUITE(S), $protege protegee(s)" -ForegroundColor $(if ($fuite -eq 0) { 'Green' } else { 'Red' })
Remove-Item "$env:TEMP\probe.txt" -Force -ErrorAction SilentlyContinue
