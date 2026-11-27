import sqlite3

USERS_DIR = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\data\users'

# 1. Ajouter des donnees dans la base OWNER
owner_db = USERS_DIR + chr(92) + 'uq_00000001.db'
conn = sqlite3.connect(owner_db)
cur = conn.cursor()
cur.execute('INSERT INTO my_items (id, title, description, price_fxb, category, published, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)',
            ('test_owner_1', 'Item OWNER', 'Cree par delis', 5000, 'commerce', 1, 1789954923))
cur.execute('INSERT INTO transactions (tx_type, amount, counterparty, created_at) VALUES (?, ?, ?, ?)',
            ('test', 1000, 'UQ-732688531', 1789954923))
conn.commit()
print('OWNER - 1 item + 1 tx inseres')
conn.close()

# 2. Verifier que JEAN ne voit PAS ces donnees
jean_db = USERS_DIR + chr(92) + 'uq_732688531.db'
conn = sqlite3.connect(jean_db)
cur = conn.cursor()
cur.execute('SELECT COUNT(*) FROM my_items')
items_count = cur.fetchone()[0]
cur.execute('SELECT COUNT(*) FROM transactions')
tx_count = cur.fetchone()[0]
print()
print('JEAN - items :', items_count, '(doit etre 0)')
print('JEAN - transactions :', tx_count, '(doit etre 0)')
conn.close()

# 3. Verifier que OWNER les voit
conn = sqlite3.connect(owner_db)
cur = conn.cursor()
cur.execute('SELECT COUNT(*) FROM my_items')
items_count = cur.fetchone()[0]
cur.execute('SELECT COUNT(*) FROM transactions')
tx_count = cur.fetchone()[0]
print()
print('OWNER - items :', items_count, '(doit etre 1)')
print('OWNER - transactions :', tx_count, '(doit etre 1)')
conn.close()

print()
print('=== ISOLATION ===')
print('Si OWNER a 1 item et JEAN a 0 items : ISOLATION PARFAITE')
