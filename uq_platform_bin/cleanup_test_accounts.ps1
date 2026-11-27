# ═══════════════════════════════════════════════════════════════
# 🧹 SUPPRESSION DES COMPTES DE TEST
# ═══════════════════════════════════════════════════════════════
#
# Ces comptes ont été créés par les tests de vérification
# (verify_transactions.ps1 et tests manuels).
#
# Par défaut le script AFFICHE seulement ce qu'il ferait.
# Pour exécuter réellement :   .\cleanup_test_accounts.ps1 -Execute
#
# Il supprime, pour chaque UQ listé :
#   - data/users/<uq>.db
#   - l'entrée dans data/block_orb_global.json
#   - la ligne dans uq_index.db (table uq_index + patterns)
#   - les entrées de data/fixorb_registry.json qui les concernent
# ═══════════════════════════════════════════════════════════════

param(
    [switch]$Execute,
    [string[]]$UqNumbers = @(
        'UQ-732837813', 'UQ-732837714',   # tests manuels
        'UQ-732837815', 'UQ-732732816',   # run 1
        'UQ-732837817', 'UQ-732732818',   # run 2
        'UQ-732837819', 'UQ-732732820',   # run 3
        'UQ-732837821', 'UQ-732732822'    # run 4
    )
)

$Base = $PSScriptRoot
$mode = if ($Execute) { 'EXECUTION' } else { 'SIMULATION (ajoute -Execute pour appliquer)' }
Write-Host "Mode : $mode`n" -ForegroundColor Cyan

# ─── Arrêt du backend (les .db sont verrouillés sinon) ───
if ($Execute) {
    Get-Process uq_platform -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep -Seconds 2
    Write-Host "Backend arrêté.`n"
}

# ─── 1. Fichiers .db ───
foreach ($uq in $UqNumbers) {
    $db = Join-Path $Base ("data/users/" + $uq.Replace('-', '_').ToLower() + ".db")
    if (Test-Path $db) {
        if ($Execute) { Remove-Item $db -Force; Write-Host "  [supprimé] $db" } else { Write-Host "  [à supprimer] $db" }
    } else {
        Write-Host "  [absent]    $db"
    }
}

# ─── 2. uq_index.db + block_orb + registre (via Python) ───
$py = (Get-Command python -ErrorAction SilentlyContinue).Source
if (-not $py) { $py = 'C:\Users\destin\AppData\Local\Programs\Python\Python314\python.exe' }

$script = Join-Path $env:TEMP 'uq_cleanup_test_accounts.py'
$pyCode = @'
import json, os, sqlite3, sys

base = sys.argv[1]
execute = sys.argv[2] == '1'
uqs = sys.argv[3:]

# --- block_orb_global.json ---
# ⚠️ INVARIANT : un portefeuille ne peut pas disparaître sans que son solde
#    retourne au Trésor (cases[0]), sinon la masse totale n'est plus égale
#    à 40 Md FXB. C'est ce qui s'est produit lors du premier nettoyage.
orb_path = os.path.join(base, 'data', 'block_orb_global.json')
orb = json.load(open(orb_path, encoding='utf-8'))
FEMTO = 10 ** 18
CAPACITE = 40_000_000_000 * FEMTO

retires = [u for u in uqs if u in orb['comptes']]
rendu = sum(orb['comptes'][u].get('solde', 0) for u in retires)
for u in retires:
    del orb['comptes'][u]

print('  block_orb_global.json : %d portefeuille(s) %s' % (
    len(retires), 'retiré(s)' if execute else 'à retirer'))
if rendu:
    print('     -> %s femto rendus au Tresor (invariant preserve)' % rendu)

if execute and retires:
    orb['cases'][0] += rendu
    json.dump(orb, open(orb_path, 'w', encoding='utf-8'), indent=2, ensure_ascii=False)

# Contrôle de l'invariant (avant/après)
total = sum(orb['cases']) + orb['ubi_enveloppe'] + sum(p['solde'] for p in orb['comptes'].values())
print('  invariant 40 Md FXB   : %s' % ('EXACT' if total == CAPACITE else 'CASSE (%s)' % total))

# --- fixorb_registry.json ---
reg_path = os.path.join(base, 'data', 'fixorb_registry.json')
if os.path.exists(reg_path):
    reg = json.load(open(reg_path, encoding='utf-8'))
    avant = len(reg)
    reg = {k: v for k, v in reg.items()
           if v.get('owner_uq') not in uqs and v.get('from_uq') not in uqs}
    print('  fixorb_registry.json  : %d entrée(s) %s' % (avant - len(reg), 'retirée(s)' if execute else 'à retirer'))
    if execute:
        json.dump(reg, open(reg_path, 'w', encoding='utf-8'), indent=2, ensure_ascii=False)

# --- uq_index.db ---
idx_path = os.path.join(base, 'uq_index.db')
if os.path.exists(idx_path):
    c = sqlite3.connect(idx_path)
    tables = [r[0] for r in c.execute("SELECT name FROM sqlite_master WHERE type='table'")]
    for t in tables:
        cols = [r[1] for r in c.execute('PRAGMA table_info(%s)' % t)]
        col = next((x for x in ('uq_number', 'uq', 'owner_uq', 'value') if x in cols), None)
        if not col:
            continue
        n = 0
        for uq in uqs:
            n += c.execute('SELECT COUNT(*) FROM %s WHERE %s = ?' % (t, col), (uq,)).fetchone()[0]
            if execute:
                c.execute('DELETE FROM %s WHERE %s = ?' % (t, col), (uq,))
        if n:
            print('  uq_index.db / %-20s : %d ligne(s) %s' % (t, n, 'supprimée(s)' if execute else 'à supprimer'))
    if execute:
        c.commit()
    c.close()
'@
Set-Content -Path $script -Value $pyCode -Encoding UTF8

$execFlag = if ($Execute) { '1' } else { '0' }
& $py $script $Base $execFlag @UqNumbers

Write-Host ""
if (-not $Execute) {
    Write-Host "Simulation terminée. Relance avec -Execute pour appliquer." -ForegroundColor Yellow
} else {
    Write-Host "Terminé. Relance le backend : .\target\release\uq_platform.exe" -ForegroundColor Green
}
