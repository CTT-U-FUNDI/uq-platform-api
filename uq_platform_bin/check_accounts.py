import sqlite3

conn = sqlite3.connect(r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\uq_platform_db.db')
cur = conn.cursor()

print('=== SCHEMA accounts ===')
cur.execute("PRAGMA table_info(accounts)")
for row in cur.fetchall():
    print(f'  {row[1]} ({row[2]})')

print()
print('=== CONTENU accounts ===')
cur.execute('SELECT * FROM accounts')
cols = [d[0] for d in cur.description]
print('  Colonnes:', cols)
print()
for row in cur.fetchall():
    for k, v in zip(cols, row):
        if 'password' in k.lower():
            print(f'  {k}: {str(v)[:40]}...')
        else:
            print(f'  {k}: {v}')
    print()

conn.close()
