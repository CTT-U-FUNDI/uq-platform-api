import sqlite3
import hashlib
import time
import os

BASE = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin'
INDEX_DB = os.path.join(BASE, 'uq_index.db')
USERS_DIR = os.path.join(BASE, 'data', 'users')

# Creer le dossier users
os.makedirs(USERS_DIR, exist_ok=True)
print(f'OK - Dossier cree : {USERS_DIR}')

def hash_password(password, salt, iterations=1000):
    result = (password + salt).encode('utf-8')
    for _ in range(iterations):
        result = hashlib.sha256(result).digest()
    return result.hex()

def hash_identity(nom, prenom, pays, position):
    data = f'{nom}|{prenom}|{pays}|{position}'.encode('utf-8')
    return hashlib.sha256(data).hexdigest()

def create_user_db(uq_number):
    '''Cree une base locale pour un utilisateur'''
    safe_name = uq_number.replace('-', '_').lower()
    db_path = os.path.join(USERS_DIR, f'{safe_name}.db')

    conn = sqlite3.connect(db_path)
    cur = conn.cursor()

    # Table : solde
    cur.execute('''
        CREATE TABLE IF NOT EXISTS balance (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            bubbles INTEGER DEFAULT 0,
            points INTEGER DEFAULT 0,
            updated_at INTEGER
        )
    ''')
    cur.execute('INSERT OR IGNORE INTO balance (id, bubbles, points, updated_at) VALUES (1, 0, 0, ?)', (int(time.time()),))

    # Table : transactions
    cur.execute('''
        CREATE TABLE IF NOT EXISTS transactions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            tx_type TEXT NOT NULL,
            amount INTEGER NOT NULL,
            fee INTEGER DEFAULT 0,
            counterparty TEXT,
            signature BLOB,
            created_at INTEGER NOT NULL
        )
    ''')

    # Table : items Zando
    cur.execute('''
        CREATE TABLE IF NOT EXISTS my_items (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            description TEXT,
            price_fxb INTEGER DEFAULT 0,
            category TEXT,
            media_urls TEXT,
            published INTEGER DEFAULT 0,
            created_at INTEGER NOT NULL
        )
    ''')

    # Table : UBI claims
    cur.execute('''
        CREATE TABLE IF NOT EXISTS ubi_claims (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            amount INTEGER NOT NULL,
            claimed_at INTEGER NOT NULL
        )
    ''')

    conn.commit()
    conn.close()
    return db_path

def migrate_to_index():
    '''Migre les comptes existants de uq_platform_db.db vers uq_index.db'''
    OLD_DB = os.path.join(BASE, 'uq_platform_db.db')
    if not os.path.exists(OLD_DB):
        print('ERREUR - uq_platform_db.db introuvable')
        return

    conn_old = sqlite3.connect(OLD_DB)
    cur_old = conn_old.cursor()
    cur_old.execute('SELECT uq_number, uq_email, password_hash, nom, prenom, pays FROM accounts WHERE uq_number IS NOT NULL')
    rows = cur_old.fetchall()
    conn_old.close()

    conn_idx = sqlite3.connect(INDEX_DB)
    cur_idx = conn_idx.cursor()

    for row in rows:
        uq_number, uq_email, password_hash, nom, prenom, pays = row
        print(f'  Migration : {uq_number}')

        # Extraire hash et salt (format hash|salt)
        parts = password_hash.split('|')
        hash_pwd = parts[0]
        salt = parts[1] if len(parts) > 1 else f'uq_{uq_number.lower()}_salt_v1'

        # Pseudo : uq@prenom
        pseudo = f'uq@{prenom.lower()}' if prenom else f'uq@{uq_number[-8:]}'

        # Identite hash
        h_identity = hash_identity(nom or '', prenom or '', pays or '', 1)

        # Position
        is_owner = 1 if uq_number == 'UQ-00000001' else 0

        # Creer la base locale de l'utilisateur
        db_path = create_user_db(uq_number)

        # Ajouter dans l'index
        cur_idx.execute('''
            INSERT OR REPLACE INTO uq_index
            (uq_number, uq_email, uq_pseudo, hash_identity, hash_password, salt, public_key, is_owner, created_at, db_path)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        ''', (
            uq_number,
            uq_email,
            pseudo,
            h_identity,
            hash_pwd,
            salt,
            b'',  # public_key (vide pour l'instant)
            is_owner,
            int(time.time()),
            db_path
        ))

    conn_idx.commit()
    print()
    print('=== VERIFICATION INDEX ===')
    cur_idx.execute('SELECT uq_number, uq_email, uq_pseudo, is_owner, db_path FROM uq_index')
    for r in cur_idx.fetchall():
        print(f'  {r[0]} | {r[1]} | {r[2]} | owner={r[3]}')
        print(f'     DB: {r[4]}')
    conn_idx.close()

migrate_to_index()
print()
print('OK - Migration terminee')
