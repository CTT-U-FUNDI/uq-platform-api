import sqlite3

conn = sqlite3.connect(r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\uq_platform_db.db')
cur = conn.cursor()

print('=== AJOUT DE TOUTES LES COLONNES ET TABLES UQ ===')
print()

# ─────────────────────────────────────────────────────────────
# 1. ENRICHIR TABLE accounts AVEC TOUS LES CHAMPS
# ─────────────────────────────────────────────────────────────
print('1. Enrichissement table accounts...')

columns_to_add = [
    ('black_key_public', 'BLOB'),
    ('black_key_secret_hash', 'TEXT'),
    ('nom', 'TEXT'),
    ('prenom', 'TEXT'),
    ('date_naissance', 'TEXT'),
    ('pays', 'TEXT'),
    ('telephone', 'TEXT'),
    ('derivation_path', 'TEXT'),
    ('reputation_score', 'INTEGER DEFAULT 50'),
    ('trades_count', 'INTEGER DEFAULT 0'),
    ('referrer_id', 'TEXT'),
    ('twofa_enabled', 'INTEGER DEFAULT 0'),
    ('biometric_enabled', 'INTEGER DEFAULT 0'),
    ('last_login', 'INTEGER'),
    ('failed_login_attempts', 'INTEGER DEFAULT 0'),
    ('locked_until', 'INTEGER'),
]

for col_name, col_type in columns_to_add:
    try:
        cur.execute(f'ALTER TABLE accounts ADD COLUMN {col_name} {col_type}')
        print(f'   OK - Colonne {col_name}')
    except sqlite3.OperationalError as e:
        if 'duplicate column' in str(e):
            print(f'   DEJA - Colonne {col_name}')
        else:
            print(f'   ERREUR - {col_name} : {e}')

# ─────────────────────────────────────────────────────────────
# 2. TABLE twofa (Double Authentification)
# ─────────────────────────────────────────────────────────────
print()
print('2. Table twofa...')
cur.execute('''
CREATE TABLE IF NOT EXISTS twofa (
    account_id TEXT PRIMARY KEY,
    secret TEXT NOT NULL,
    backup_codes TEXT,
    enrolled_at INTEGER NOT NULL,
    last_used INTEGER,
    FOREIGN KEY (account_id) REFERENCES accounts(id)
)
''')
print('   OK - Table twofa')

# ─────────────────────────────────────────────────────────────
# 3. TABLE biometric (Biométrie)
# ─────────────────────────────────────────────────────────────
print()
print('3. Table biometric...')
cur.execute('''
CREATE TABLE IF NOT EXISTS biometric (
    account_id TEXT PRIMARY KEY,
    template_hash TEXT NOT NULL,
    device_id TEXT,
    enrolled_at INTEGER NOT NULL,
    FOREIGN KEY (account_id) REFERENCES accounts(id)
)
''')
print('   OK - Table biometric')

# ─────────────────────────────────────────────────────────────
# 4. TABLE devices (Appareils connectes)
# ─────────────────────────────────────────────────────────────
print()
print('4. Table devices...')
cur.execute('''
CREATE TABLE IF NOT EXISTS devices (
    id TEXT PRIMARY KEY,
    account_id TEXT NOT NULL,
    device_name TEXT,
    device_fingerprint TEXT,
    ip_address TEXT,
    user_agent TEXT,
    created_at INTEGER NOT NULL,
    last_seen INTEGER,
    trusted INTEGER DEFAULT 0,
    FOREIGN KEY (account_id) REFERENCES accounts(id)
)
''')
print('   OK - Table devices')

# ─────────────────────────────────────────────────────────────
# 5. TABLE referrals (Parrainage)
# ─────────────────────────────────────────────────────────────
print()
print('5. Table referrals...')
cur.execute('''
CREATE TABLE IF NOT EXISTS referrals (
    id TEXT PRIMARY KEY,
    referrer_id TEXT NOT NULL,
    referred_id TEXT NOT NULL,
    commission_points INTEGER DEFAULT 0,
    created_at INTEGER NOT NULL,
    FOREIGN KEY (referrer_id) REFERENCES accounts(id),
    FOREIGN KEY (referred_id) REFERENCES accounts(id)
)
''')
print('   OK - Table referrals')

# ─────────────────────────────────────────────────────────────
# 6. TABLE vault_shamir (Fragments Shamir 3/5)
# ─────────────────────────────────────────────────────────────
print()
print('6. Table vault_shamir...')
cur.execute('''
CREATE TABLE IF NOT EXISTS vault_shamir (
    id TEXT PRIMARY KEY,
    account_id TEXT NOT NULL,
    fragment_index INTEGER NOT NULL,
    fragment_hash TEXT NOT NULL,
    guardian_id TEXT,
    distributed INTEGER DEFAULT 0,
    created_at INTEGER NOT NULL,
    FOREIGN KEY (account_id) REFERENCES accounts(id)
)
''')
print('   OK - Table vault_shamir')

# ─────────────────────────────────────────────────────────────
# 7. TABLE reputation_history
# ─────────────────────────────────────────────────────────────
print()
print('7. Table reputation_history...')
cur.execute('''
CREATE TABLE IF NOT EXISTS reputation_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id TEXT NOT NULL,
    event_type TEXT NOT NULL,
    score_delta INTEGER NOT NULL,
    reason TEXT,
    created_at INTEGER NOT NULL,
    FOREIGN KEY (account_id) REFERENCES accounts(id)
)
''')
print('   OK - Table reputation_history')

# ─────────────────────────────────────────────────────────────
# 8. TABLE stakes (Enjeux pour reputation)
# ─────────────────────────────────────────────────────────────
print()
print('8. Table stakes...')
cur.execute('''
CREATE TABLE IF NOT EXISTS stakes (
    account_id TEXT PRIMARY KEY,
    amount_points INTEGER DEFAULT 0,
    locked_until INTEGER,
    created_at INTEGER NOT NULL,
    FOREIGN KEY (account_id) REFERENCES accounts(id)
)
''')
print('   OK - Table stakes')

# ─────────────────────────────────────────────────────────────
# 9. AMELIORER TABLE sessions (session unique)
# ─────────────────────────────────────────────────────────────
print()
print('9. Amelioration table sessions...')
session_cols = [
    ('device_id', 'TEXT'),
    ('ip_address', 'TEXT'),
    ('user_agent', 'TEXT'),
    ('revoked', 'INTEGER DEFAULT 0'),
]
for col_name, col_type in session_cols:
    try:
        cur.execute(f'ALTER TABLE sessions ADD COLUMN {col_name} {col_type}')
        print(f'   OK - Colonne {col_name}')
    except sqlite3.OperationalError as e:
        if 'duplicate column' in str(e):
            print(f'   DEJA - Colonne {col_name}')

# ─────────────────────────────────────────────────────────────
# 10. INDEX POUR PERF
# ─────────────────────────────────────────────────────────────
print()
print('10. Index...')
indexes = [
    'CREATE INDEX IF NOT EXISTS idx_accounts_email ON accounts(uq_email)',
    'CREATE INDEX IF NOT EXISTS idx_accounts_number ON accounts(uq_number)',
    'CREATE INDEX IF NOT EXISTS idx_sessions_token ON sessions(token)',
    'CREATE INDEX IF NOT EXISTS idx_sessions_account ON sessions(account_id)',
    'CREATE INDEX IF NOT EXISTS idx_devices_account ON devices(account_id)',
    'CREATE INDEX IF NOT EXISTS idx_referrals_referrer ON referrals(referrer_id)',
    'CREATE INDEX IF NOT EXISTS idx_vault_account ON vault_shamir(account_id)',
]
for idx in indexes:
    cur.execute(idx)
print('   OK - 7 index crees')

conn.commit()

# ─────────────────────────────────────────────────────────────
# 11. VERIFICATION FINALE
# ─────────────────────────────────────────────────────────────
print()
print('=== VERIFICATION FINALE ===')
cur.execute(\"SELECT name FROM sqlite_master WHERE type='table' ORDER BY name\")
print()
print('Toutes les tables :')
for t in cur.fetchall():
    print(f'  - {t[0]}')

cur.execute('PRAGMA table_info(accounts)')
print()
print('Colonnes accounts :')
for col in cur.fetchall():
    print(f'  {col[1]} : {col[2]}')

conn.close()
print()
print('OK - Base de donnees UQ complete !')
