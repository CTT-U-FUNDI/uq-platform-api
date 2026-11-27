import re

path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Extraire le batch
start = content.find('conn.execute_batch("') + len('conn.execute_batch("')
end = content.find('")?;', start)
batch = content[start:end]

# Tester chaque CREATE TABLE individuellement
import sqlite3
conn = sqlite3.connect(':memory:')
cursor = conn.cursor()

# Diviser le batch en statements (séparer par ;)
statements = []
current = ''
for line in batch.split('\n'):
    current += line + '\n'
    if ';' in line:
        statements.append(current.strip())
        current = ''

print(f'Statements : {len(statements)}')
print()

errors_found = False
for i, stmt in enumerate(statements):
    if not stmt or stmt.startswith('--') or stmt.startswith('PRAGMA'):
        continue
    
    try:
        cursor.execute(stmt)
        match = re.search(r'CREATE TABLE IF NOT EXISTS (\w+)', stmt)
        if match:
            print(f'  ✅ {match.group(1)}')
    except Exception as e:
        errors_found = True
        match = re.search(r'CREATE TABLE IF NOT EXISTS (\w+)', stmt)
        name = match.group(1) if match else f'Statement {i+1}'
        print(f'  ❌ {name} : {e}')
        print(f'     {stmt[:150]}')
        print()

if not errors_found:
    print('✅ Tous les statements ont réussi')
    cursor.execute("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
    print(f'Tables créées : {len(cursor.fetchall())}')

conn.close()
