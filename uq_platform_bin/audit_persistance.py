import sqlite3
import os

USERS_DIR = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\data\users'

REQUIRED_TABLES = [
    'balance',
    'transactions',
    'my_items',
    'ubi_claims',
    'freeze_contracts',
    'loans',
    'insurance',
    'messages',
    'notifications',
    'security_log',
    'reputation_history',
    'referrals',
    'settings',
]

print('=== AUDIT PERSISTANCE PAR COMPTE ===')
print()

sql = 'SELECT name FROM sqlite_master WHERE type=?'

for db_file in ['uq_00000001.db', 'uq_732688531.db']:
    path = os.path.join(USERS_DIR, db_file)
    if not os.path.exists(path):
        print(db_file + ' : FICHIER MANQUANT')
        continue

    conn = sqlite3.connect(path)
    cur = conn.cursor()
    cur.execute(sql, ('table',))
    existing = [r[0] for r in cur.fetchall()]
    conn.close()

    print(db_file + ' :')
    manquantes = []
    for t in REQUIRED_TABLES:
        if t in existing:
            print('  OK     ' + t)
        else:
            print('  MANQUE ' + t)
            manquantes.append(t)

    print('  --> ' + str(len(REQUIRED_TABLES) - len(manquantes)) + '/' + str(len(REQUIRED_TABLES)) + ' tables presentes')
    if manquantes:
        print('  --> MANQUANTES : ' + ', '.join(manquantes))
    print()
