import sqlite3
import hashlib
import time
import os

BASE = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin'
INDEX_DB = os.path.join(BASE, 'uq_index.db')
USERS_DIR = os.path.join(BASE, 'data', 'users')
os.makedirs(USERS_DIR, exist_ok=True)

def hash_password(password, salt, iterations=1000):
    result = (password + salt).encode('utf-8')
    for _ in range(iterations):
        result = hashlib.sha256(result).digest()
    return result.hex()

def hash_identity(nom, prenom, pays, position):
    data = f'{nom}|{prenom}|{pays}|{position}'.encode('utf-8')
    return hashlib.sha256(data).hexdigest()

def create_user_db(uq_number):
    safe_name = uq_number.replace('-', '_').lower()
    db_path = os.path.join(USERS_DIR, f'{safe_name}.db')
    conn = sqlite3.connect(db_path)
    cur = conn.cursor()
    cur.execute('CREATE TABLE IF NOT EXISTS balance (id INTEGER PRIMARY KEY CHECK (id=1), bubbles INTEGER DEFAULT 0, points INTEGER DEFAULT 0, updated_at INTEGER)')
    cur.execute('INSERT OR IGNORE INTO balance (id, bubbles, points, updated_at) VALUES (1, 0, 0, ?)', (int(time.time()),))
    cur.execute('CREATE TABLE IF NOT EXISTS transactions (id INTEGER PRIMARY KEY AUTOINCREMENT, tx_type TEXT, amount INTEGER, fee INTEGER, counterparty TEXT, created_at INTEGER)')
    cur.execute('CREATE TABLE IF NOT EXISTS my_items (id TEXT PRIMARY KEY, title TEXT, description TEXT, price_fxb INTEGER, category TEXT, media_urls TEXT, published INTEGER DEFAULT 0, created_at INTEGER)')
    cur.execute('CREATE TABLE IF NOT EXISTS ubi_claims (id INTEGER PRIMARY KEY AUTOINCREMENT, amount INTEGER, claimed_at INTEGER)')
    conn.commit()
    conn.close()
    return db_path

accounts = [
    ('UQ-00000001', 'delis@ufundi.uq', 'Ganesh3543', 'delis', 'dev', 'RDC', 1),
    ('UQ-732688531', 'jean@zando.uq', 'Test1234', 'Mutombo', 'Jean', 'RDC', 0),
]

conn_idx = sqlite3.connect(INDEX_DB)
cur_idx = conn_idx.cursor()

for (uq_number, uq_email, password, nom, prenom, pays, is_owner) in accounts:
    salt = 'uq_' + uq_number.lower() + '_salt_v1'
    h_pwd = hash_password(password, salt)
    h_ident = hash_identity(nom, prenom, pays, 1)
    pseudo = 'uq@' + prenom.lower()

    db_path = create_user_db(uq_number)

    cur_idx.execute(
        'INSERT OR REPLACE INTO uq_index (uq_number, uq_email, uq_pseudo, hash_identity, hash_password, salt, public_key, is_owner, created_at, db_path) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)',
        (uq_number, uq_email, pseudo, h_ident, h_pwd, salt, b'', is_owner, int(time.time()), db_path)
    )
    print('OK - ' + uq_number + ' insere')

conn_idx.commit()

print()
print('=== INDEX ===')
cur_idx.execute('SELECT uq_number, uq_email, uq_pseudo, is_owner FROM uq_index')
for r in cur_idx.fetchall():
    print('  ' + str(r))

print()
print('=== FICHIERS USERS ===')
for f in os.listdir(USERS_DIR):
    size = os.path.getsize(os.path.join(USERS_DIR, f))
    print('  ' + f + ' (' + str(size) + ' bytes)')

conn_idx.close()
