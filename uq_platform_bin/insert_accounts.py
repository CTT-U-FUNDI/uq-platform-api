import sqlite3
import hashlib
import time

DB = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\uq_platform_db.db'

def hash_password(password, salt, iterations=1000):
    result = (password + salt).encode('utf-8')
    for _ in range(iterations):
        result = hashlib.sha256(result).digest()
    return result.hex()

conn = sqlite3.connect(DB)
cur = conn.cursor()

# 1. OWNER
owner_number = 'UQ-00000001'
owner_email = 'delis@ufundi.uq'
owner_salt = f'uq_{owner_number.lower()}_salt_v1'
owner_hash = hash_password('Ganesh3543', owner_salt)

cur.execute('''
    INSERT OR REPLACE INTO accounts 
    (id, uq_number, uq_email, password_hash, nom, prenom, pays, status, reputation_score, kyc_verified, created_at)
    VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
''', (
    'owner_delis',
    owner_number,
    owner_email,
    owner_hash + '|' + owner_salt,  # hash|salt combined
    'delis',
    'dev',
    'RDC',
    'active',
    100,
    1,
    int(time.time())
))
print(f'✅ OWNER insere : {owner_number}')

# 2. JEAN MUTOMBO
jean_number = 'UQ-732688531'
jean_email = 'jean@zando.uq'
jean_salt = f'uq_{jean_number.lower()}_salt_v1'
jean_hash = hash_password('Test1234', jean_salt)

cur.execute('''
    INSERT OR REPLACE INTO accounts 
    (id, uq_number, uq_email, password_hash, nom, prenom, pays, status, reputation_score, kyc_verified, created_at)
    VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
''', (
    'user_jean',
    jean_number,
    jean_email,
    jean_hash + '|' + jean_salt,
    'Mutombo',
    'Jean',
    'RDC',
    'active',
    50,
    0,
    int(time.time())
))
print(f'✅ JEAN insere : {jean_number}')

conn.commit()

# Verification
print()
print('=== VERIFICATION ===')
cur.execute('SELECT uq_number, uq_email, substr(password_hash, 1, 20) FROM accounts WHERE uq_number IS NOT NULL')
for row in cur.fetchall():
    print(f'  {row[0]} | {row[1]} | {row[2]}...')

conn.close()
