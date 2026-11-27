import sqlite3

USERS_DIR = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\data\users'

for db_file in ['uq_00000001.db', 'uq_732688531.db']:
    path = USERS_DIR + chr(92) + db_file
    print('=== ' + db_file + ' ===')
    conn = sqlite3.connect(path)
    cur = conn.cursor()
    cur.execute("SELECT name FROM sqlite_master WHERE type='table'")
    for r in cur.fetchall():
        print('  - ' + r[0])
    print()
    conn.close()

# Verifier les JWT et les donnees
INDEX_DB = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\uq_index.db'
print('=== uq_index.db (comptes) ===')
conn = sqlite3.connect(INDEX_DB)
cur = conn.cursor()
cur.execute('SELECT uq_number, uq_email, uq_pseudo, is_owner, db_path FROM uq_index')
for r in cur.fetchall():
    print(f'  {r[0]} | {r[1]} | {r[2]} | owner={r[3]}')
    print(f'     DB: {r[4]}')
conn.close()
