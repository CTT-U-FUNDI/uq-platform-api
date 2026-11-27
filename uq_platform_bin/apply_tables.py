import sqlite3
import os

USERS_DIR = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\data\users'

SQL = '''
    CREATE TABLE IF NOT EXISTS freeze_contracts (
        id TEXT PRIMARY KEY,
        amount INTEGER NOT NULL,
        rate_percent REAL DEFAULT 2.0,
        locked_until INTEGER NOT NULL,
        status TEXT DEFAULT 'active',
        reward_earned INTEGER DEFAULT 0,
        created_at INTEGER NOT NULL
    );

    CREATE TABLE IF NOT EXISTS loans (
        id TEXT PRIMARY KEY,
        direction TEXT NOT NULL,
        amount INTEGER NOT NULL,
        counterparty TEXT,
        rate_bps INTEGER DEFAULT 0,
        due_at INTEGER,
        status TEXT DEFAULT 'pending',
        repaid INTEGER DEFAULT 0,
        created_at INTEGER NOT NULL
    );

    CREATE TABLE IF NOT EXISTS insurance (
        id TEXT PRIMARY KEY,
        contribution INTEGER NOT NULL,
        claim_amount INTEGER DEFAULT 0,
        claim_reason TEXT,
        status TEXT DEFAULT 'contributed',
        created_at INTEGER NOT NULL
    );

    CREATE TABLE IF NOT EXISTS messages (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        conversation_id TEXT NOT NULL,
        sender TEXT NOT NULL,
        recipient TEXT NOT NULL,
        content TEXT NOT NULL,
        encrypted INTEGER DEFAULT 1,
        read INTEGER DEFAULT 0,
        created_at INTEGER NOT NULL
    );

    CREATE TABLE IF NOT EXISTS notifications (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        title TEXT NOT NULL,
        content TEXT,
        notif_type TEXT,
        read INTEGER DEFAULT 0,
        created_at INTEGER NOT NULL
    );

    CREATE TABLE IF NOT EXISTS security_log (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        event_type TEXT NOT NULL,
        ip TEXT,
        device TEXT,
        success INTEGER DEFAULT 1,
        details TEXT,
        created_at INTEGER NOT NULL
    );

    CREATE TABLE IF NOT EXISTS reputation_history (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        old_score INTEGER NOT NULL,
        new_score INTEGER NOT NULL,
        reason TEXT,
        created_at INTEGER NOT NULL
    );

    CREATE TABLE IF NOT EXISTS referrals (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        referrer_id TEXT NOT NULL,
        referred_id TEXT NOT NULL,
        commission_earned INTEGER DEFAULT 0,
        created_at INTEGER NOT NULL
    );

    CREATE TABLE IF NOT EXISTS settings (
        key TEXT PRIMARY KEY,
        value TEXT,
        updated_at INTEGER NOT NULL
    );
'''

for db_file in ['uq_00000001.db', 'uq_732688531.db']:
    path = os.path.join(USERS_DIR, db_file)
    if not os.path.exists(path):
        print(db_file + ' : MANQUANT')
        continue

    conn = sqlite3.connect(path)
    cur = conn.cursor()
    cur.executescript(SQL)
    cur.execute('INSERT OR IGNORE INTO settings (key, value, updated_at) VALUES (?, ?, ?)', ('language', 'fr', 0))
    conn.commit()

    cur.execute('SELECT name FROM sqlite_master WHERE type=?', ('table',))
    tables = sorted([r[0] for r in cur.fetchall()])
    conn.close()

    print(db_file + ' : ' + str(len(tables)) + ' tables')
    for t in tables:
        print('  OK ' + t)
    print()
