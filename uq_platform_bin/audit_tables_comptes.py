#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
AUDIT DES TABLES PAR COMPTE — les 12 comptes reels.

Verifie pour chaque compte :
  - tables critiques presentes (balance, wallet, cadenas_verification, transactions,
    my_fixorb_units, identities, settings, history_lock, ubi_claims)
  - colonnes de chainage dans transactions (fxb_id, prev_hash, block_number)
  - coherence des 3 sources de solde : balance.points, my_fixorb_units.FXB, wallet.balance_points
  - etat du cadenas (verrouille) et du scelle d'historique
"""
import os
import sqlite3

BASE = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin'
USERS = os.path.join(BASE, 'data', 'users')

CRITIQUES = [
    'balance', 'wallet', 'cadenas_verification', 'transactions',
    'my_fixorb_units', 'identities', 'settings', 'user_login_config',
    'privileges', 'my_profile', 'vaults', 'pin_status',
]
RECENTES = ['history_lock', 'ubi_claims', 'history_fragments', 'recovery_requests', 'recovery_validations']


def tables(conn):
    return [r[0] for r in conn.execute("SELECT name FROM sqlite_master WHERE type='table'")]


def colonnes(conn, t):
    try:
        return [r[1] for r in conn.execute('PRAGMA table_info(%s)' % t)]
    except Exception:
        return []


lignes = []
alertes = []

comptes = sorted(
    f for f in os.listdir(USERS)
    if f.startswith('uq_') and f.endswith('.db') and f[3:-3].isdigit()
)

print('Comptes analyses : %d\n' % len(comptes))

entete = '%-14s %-6s %-6s %-6s %-6s %-6s %-5s %s'
print(entete % ('COMPTE', 'pts', 'FXB', 'wallet', 'tx', 'cadenas', 'scelle', 'ALERTES'))
print('-' * 100)

for f in comptes:
    uq = 'UQ-' + f[3:-3]
    chemin = os.path.join(USERS, f)
    conn = sqlite3.connect(chemin)
    tabs = tables(conn)

    # Valeurs
    try:
        pts = conn.execute('SELECT points FROM balance WHERE id=1').fetchone()[0]
    except Exception:
        pts = None
    try:
        fxb = conn.execute("SELECT balance FROM my_fixorb_units WHERE unit='FXB'").fetchone()[0]
    except Exception:
        fxb = None
    try:
        wal = conn.execute('SELECT balance_points FROM wallet WHERE id=1').fetchone()[0]
    except Exception:
        wal = None
    try:
        ntx = conn.execute('SELECT COUNT(*) FROM transactions').fetchone()[0]
    except Exception:
        ntx = None
    try:
        verr = conn.execute('SELECT verrouille FROM cadenas_verification WHERE id=1').fetchone()[0]
        cadenas = 'verrouille' if verr else 'ouvert'
    except Exception:
        cadenas = 'ABSENT'
    try:
        scelle = conn.execute('SELECT tx_count FROM history_lock WHERE id=1').fetchone()[0]
        scelle = 'oui(%s)' % scelle
    except Exception:
        scelle = 'non'

    mes_alertes = []

    # Tables critiques manquantes
    manquantes = [t for t in CRITIQUES if t not in tabs]
    if manquantes:
        mes_alertes.append('tables manquantes: ' + ','.join(manquantes))

    # Tables recentes (migrations v5)
    recentes_absentes = [t for t in RECENTES if t not in tabs]
    if recentes_absentes:
        mes_alertes.append('migrations v5 non appliquees: ' + ','.join(recentes_absentes))

    # Colonnes de chainage
    cols_tx = colonnes(conn, 'transactions')
    chainage = [c for c in ('fxb_id', 'prev_hash', 'block_number') if c not in cols_tx]
    if chainage:
        mes_alertes.append('transactions sans: ' + ','.join(chainage))

    # Coherence des soldes
    if pts is not None and fxb is not None and pts // 100 != fxb:
        mes_alertes.append('my_fixorb_units desync (FXB=%s vs pts/100=%s)' % (fxb, pts // 100))
    if pts is not None and wal is not None and pts != wal:
        mes_alertes.append('wallet.balance_points desync (%s vs %s)' % (wal, pts))

    print(entete % (
        uq,
        pts if pts is not None else 'ERR',
        fxb if fxb is not None else 'ERR',
        wal if wal is not None else 'ERR',
        ntx if ntx is not None else 'ERR',
        cadenas,
        scelle,
        ('%d alerte(s)' % len(mes_alertes)) if mes_alertes else 'OK',
    ))
    for a in mes_alertes:
        print('%18s - %s' % ('', a))
        alertes.append('%s : %s' % (uq, a))

    lignes.append({
        'uq': uq, 'points': pts, 'fxb': fxb, 'wallet': wal, 'tx': ntx,
        'cadenas': cadenas, 'scelle': scelle, 'alertes': mes_alertes,
    })
    conn.close()

print('\n' + '=' * 100)
print('TOTAL : %d compte(s), %d alerte(s)' % (len(comptes), len(alertes)))
print('=' * 100)
for a in alertes:
    print('  -', a)
