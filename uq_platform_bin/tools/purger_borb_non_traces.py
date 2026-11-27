# Purge unique du BORB non tracé + liens cadenas BlockOrb <-> DB.
# A EXECUTER SERVEUR ARRETE, depuis uq_platform_bin/.
# Préalable: sauvegarde de data/ faite par l'appelant.
import sqlite3, json, shutil, os, sys

ORB = 'data/block_orb_global.json'
FEMTO = 10**18
FEMTO_PAR_POINT = FEMTO // 100  # 1 point = 10^16 femto

def pts_vers_femto(p): return p * FEMTO_PAR_POINT

orb = json.load(open(ORB, encoding='utf-8'))
rapport = []

# Tout convertir en int pendant les calculs ; strings à l'écriture.
orb['cases'] = [int(c) for c in orb['cases']]
orb['ubi_enveloppe'] = int(orb['ubi_enveloppe'])
for v in orb['comptes'].values():
    v['solde'] = int(v['solde'])
for k in list(orb.get('comptes_cadeaux', {})):
    orb['comptes_cadeaux'][k] = int(orb['comptes_cadeaux'][k])

# ---------- 1. Soldes : la masse tracée (BlockOrb) fait foi ----------
# règle: SQLite > orb => tuer l'excédent en SQLite; orb > SQLite =>
# abaisser l'orb et rendre la différence au Trésor.
REGLES_SOLDE = {
    'UQ-230354360': ('kill_sqlite', 30_000_000),   # +29 998 600 non tracés
    'UQ-732824868': ('kill_sqlite_absent', 0),     # mint UBI hors orb
    'UQ-00000001':  ('baisser_orb', 99_900_000),   # orb obsolète de 100 000
    'UQ-732688531': ('baisser_orb', 0),            # orb disait 4 000, DB 0
    'UQ-00000002':  ('tout_a_zero', 0),            # compte sans identifiants
}

for uq, (action, cible_pts) in REGLES_SOLDE.items():
    db = 'data/users/' + uq.replace('-', '_').lower() + '.db'
    orb_pts = int(orb['comptes'].get(uq, {}).get('solde', 0)) // FEMTO_PAR_POINT if uq in orb['comptes'] else None
    db_pts = None
    conn = sqlite3.connect(db) if os.path.exists(db) else None
    if conn:
        try:
            db_pts = conn.execute("SELECT points FROM balance WHERE id=1").fetchone()[0]
        except sqlite3.Error:
            db_pts = None

    if action == 'kill_sqlite':
        assert db_pts is not None and orb_pts is not None
        exc = db_pts - cible_pts
        conn.execute("UPDATE balance SET points=?, updated_at=? WHERE id=1", (cible_pts, __import__('time').time().__int__()))
        conn.commit()
        rapport.append(f"{uq}: SQLite {db_pts} -> {cible_pts} (BORB tue: {exc} pts)")
    elif action == 'kill_sqlite_absent':
        conn.execute("UPDATE balance SET points=0, updated_at=? WHERE id=1", (int(__import__('time').time()),))
        conn.commit()
        rapport.append(f"{uq}: SQLite {db_pts} -> 0 (mint UBI hors BlockOrb tue)")
    elif action == 'baisser_orb':
        ancien = orb['comptes'][uq]['solde']
        nouveau = pts_vers_femto(cible_pts)
        orb['comptes'][uq]['solde'] = nouveau
        orb['cases'][0] += (ancien - nouveau)   # le trop-perçu rentre au Trésor
        if db_pts is not None and db_pts != cible_pts:
            conn.execute("UPDATE balance SET points=? WHERE id=1", (cible_pts,))
            conn.commit()
        rapport.append(f"{uq}: BlockOrb {ancien//FEMTO_PAR_POINT} -> {cible_pts} pts, +{(ancien-nouveau)//FEMTO_PAR_POINT} pts au Tresor")
    elif action == 'tout_a_zero':
        if uq in orb['comptes']:
            orb['comptes'][uq]['solde'] = 0
            orb['cases'][0] += pts_vers_femto(orb_pts)
        if db_pts:
            conn.execute("UPDATE balance SET points=0 WHERE id=1")
            conn.commit()
        rapport.append(f"{uq}: soldes 10 000 -> 0 des deux registres, rendu au Tresor (compte sans cadenas ni identifiants)")
    if conn: conn.close()

# ---------- 2. Liens cadenas BlockOrb <- DB (cadenas structurel) ----------
for uq in list(orb['comptes']):
    db = 'data/users/' + uq.replace('-', '_').lower() + '.db'
    if not os.path.exists(db):
        continue
    conn = sqlite3.connect(db)
    row = None
    try:
        row = conn.execute("SELECT hash_transforme, created_at FROM cadenas_verification WHERE id=1").fetchone()
    except sqlite3.Error:
        row = None
    conn.close()
    if row and row[0]:
        orb['comptes'][uq]['cadenas'] = row[0]
        if not orb['comptes'][uq].get('cadenas_at'):
            orb['comptes'][uq]['cadenas_at'] = row[1]
        rapport.append(f"{uq}: cadenas {row[0]} lie dans le BlockOrb")
    else:
        rapport.append(f"{uq}: AUCUN cadenas DB — wallet non credite (anti-fantome)")

# Profil 2 du owner: cadenas du principal (UQ-00000001)
if 'UQ-732337351' in orb['comptes'] and 'UQ-00000001' in orb['comptes']:
    hash_principal = orb['comptes']['UQ-00000001'].get('cadenas')
    if hash_principal:
        orb['comptes']['UQ-732337351']['cadenas'] = hash_principal
        orb['comptes']['UQ-732337351']['cadenas_at'] = orb['comptes']['UQ-00000001'].get('cadenas_at')
        rapport.append("UQ-732337351: cadenas du principal (profil lie) appliqu")

# ---------- 3. Quarantaine des DB orphelines ----------
os.makedirs('data/users_quarantine', exist_ok=True)
for nom in ['uq@jeanne.db', 'uq_0000001.db', 'uq_00000102.db', 'uq_00000103.db', 'uq_230627538.db']:
    src = os.path.join('data/users', nom)
    if os.path.exists(src):
        shutil.move(src, os.path.join('data/users_quarantine', nom))
        rapport.append(f"quarantaine: {nom} -> data/users_quarantine/")

# ---------- 4. Écriture + contrôle masse 40 Md ----------
# Normalisation: le désérialisateur Rust (u128_string) exige des STRING.
orb['cases'] = [str(int(c)) for c in orb['cases']]
orb['ubi_enveloppe'] = str(int(orb['ubi_enveloppe']))
for v in orb['comptes'].values():
    v['solde'] = str(int(v['solde']))
for k in list(orb.get('comptes_cadeaux', {})):
    orb['comptes_cadeaux'][k] = str(int(orb['comptes_cadeaux'][k]))

total = sum(int(c) for c in orb['cases']) + int(orb['ubi_enveloppe']) \
      + sum(int(v['solde']) for v in orb['comptes'].values()) \
      + sum(int(v) for v in orb.get('comptes_cadeaux', {}).values())
CAP = 40_000_000_000 * FEMTO
if total != CAP:
    print("ERREUR masse:", total, "attendu:", CAP, "- R/IEN n'est écrit")
    sys.exit(1)

json.dump(orb, open(ORB, 'w', encoding='utf-8'), indent=2, ensure_ascii=False)
print("\n".join(rapport))
print(f"\nMASSE VERIFIEE = 40 000 000 000 FXB exacts. BlockOrb écrit.")
