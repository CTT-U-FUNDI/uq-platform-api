import re

path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Extraire le batch SQL
start_marker = 'conn.execute_batch("'
start = content.find(start_marker)
start += len(start_marker)
end = content.find('")?;', start)
batch = content[start:end]

# Écrire le batch dans un fichier pour analyse
with open('batch_analysis.sql', 'w', encoding='utf-8') as f:
    f.write(batch)

print(f'Batch SQL : {len(batch)} caractères')
print()

# Chercher TOUS les problèmes potentiels
print('=== LIGNES AVEC PROBLEMES ===')
lines = batch.split('\n')
for i, line in enumerate(lines):
    problems = []
    if line.strip().startswith('--'):
        problems.append('commentaire SQL --')
    if '//' in line:
        problems.append('commentaire Rust //')
    if 'FOREIGN' in line.upper():
        problems.append('FOREIGN KEY')
    if 'shops(' in line:
        problems.append('ref shops()')
    
    if problems:
        print(f'  Ligne {i+1} [{", ".join(problems)}]')
        print(f'    {line.strip()[:100]}')
print()

# Compter les CREATE TABLE
tables = re.findall(r'CREATE TABLE IF NOT EXISTS (\w+)', batch)
print(f'=== CREATE TABLE ({len(tables)}) ===')
for t in tables:
    print(f'  {t}')
print()

# Vérifier l'équilibre des parenthèses
open_count = batch.count('(')
close_count = batch.count(')')
print(f'=== PARENTHESES ===')
print(f'  ( : {open_count}')
print(f'  ) : {close_count}')
print(f'  Difference : {open_count - close_count}')
