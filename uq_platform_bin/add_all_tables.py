import sqlite3
import time

USERS_DIR = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\data\users'

def add_missing_tables(db_path):
    conn = sqlite3.connect(db_path)
    cur = conn.cursor()

    # 1. freeze_contracts (vraiment nouveau)
    cur.execute('CREATE TABLE IF NOT EXISTS freeze_contracts (id TEXT PRIMARY KEY, amount INTEGER NOT NULL, start_date INTEGER NOT NULL, end_date INTEGER NOT NULL, annual_rate INTEGER DEFAULT 200, status TEXT DEFAULT ' + chr(39) + 'active' + chr(39) + ', reward_earned INTEGER DEFAULT 0)')

    # 2. loans (logique existe dans lending.rs)
    cur.execute('CREATE TABLE IF NOT EXISTS loans (id TEXT PRIMARY KEY, direction TEXT NOT NULL, counterparty TEXT NOT NULL, amount INTEGER NOT NULL, interest_rate INTEGER DEFAULT 0, due_date INTEGER, status TEXT DEFAULT ' + chr(39) + 'active' + chr(39) + ', created_at INTEGER NOT NULL)')

    # 3. insurance (logique existe dans insurance.rs)
    cur.execute('CREATE TABLE IF NOT EXISTS insurance (id TEXT PRIMARY KEY, insurance_type TEXT NOT NULL, monthly_premium INTEGER NOT NULL, coverage_amount INTEGER NOT NULL, status TEXT DEFAULT ' + chr(39) + 'active' + chr(39) + ', started_at INTEGER NOT NULL)')

    # 4. messages (logique existe dans mailbox.rs)
    cur.execute('CREATE TABLE IF NOT EXISTS messages (id TEXT PRIMARY KEY, conversation_id TEXT NOT NULL, sender TEXT NOT NULL, recipient TEXT NOT NULL, content TEXT NOT NULL, encrypted INTEGER DEFAULT 1, read_status INTEGER DEFAULT 0, created_at INTEGER NOT NULL)')

    # 5. notifications (logique existe dans database.rs)
    cur.execute('CREATE TABLE IF NOT EXISTS notifications (id INTEGER PRIMARY KEY AUTOINCREMENT, notification_type TEXT NOT NULL, title TEXT NOT NULL, content TEXT, read_status INTEGER DEFAULT 0, created_at INTEGER NOT NULL)')

    # 6. security_log (vraiment nouveau)
    cur.execute('CREATE TABLE IF NOT EXISTS security_log (id INTEGER PRIMARY KEY AUTOINCREMENT, event_type TEXT NOT NULL, ip_address TEXT, device_info TEXT, success INTEGER DEFAULT 1, created_at INTEGER NOT NULL)')

    # 7. reputation_history (vraiment nouveau)
    cur.execute('CREATE TABLE IF NOT EXISTS reputation_history (id INTEGER PRIMARY KEY AUTOINCREMENT, score_change INTEGER NOT NULL, reason TEXT, new_score INTEGER NOT NULL, created_at INTEGER NOT NULL)')

    # 8. referrals (logique existe dans onboarding.rs)
    cur.execute('CREATE TABLE IF NOT EXISTS referrals (id INTEGER PRIMARY KEY AUTOINCREMENT, referred_number TEXT NOT NULL, referred_email TEXT, commission_earned INTEGER DEFAULT 0, created_at INTEGER NOT NULL)')

    # 9. settings (vraiment nouveau)
    cur.execute('CREATE TABLE IF NOT EXISTS settings (setting_key TEXT PRIMARY KEY, value TEXT NOT NULL, updated_at INTEGER)')
    cur.execute('INSERT OR IGNORE INTO settings (setting_key, value, updated_at) VALUES (?, ?, ?)', ('language', 'fr', int(time.time())))

    conn.commit()
    conn.close()

for db_file in ['uq_00000001.db', 'uq_732688531.db']:
    path = USERS_DIR + chr(92) + db_file
    add_missing_tables(path)
    print('OK - ' + db_file)

print()
print('=== TABLES FINALES ===')
for db_file in ['uq_00000001.db', 'uq_732688531.db']:
    path = USERS_DIR + chr(92) + db_file
    conn = sqlite3.connect(path)
    cur = conn.cursor()
    cur.execute(\"SELECT name FROM sqlite_master WHERE type='table' ORDER BY name\")
    tables = [r[0] for r in cur.fetchall()]
    print()
    print(db_file + ' (' + str(len(tables)) + ' tables) :')
    for t in tables:
        print('  - ' + t)
    conn.close()
