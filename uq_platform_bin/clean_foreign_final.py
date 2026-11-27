path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Supprimer TOUTES les lignes qui contiennent "-- FOREIGN KEY desactivee"
lines = content.split('\n')
cleaned = []
removed = 0

for line in lines:
    if '-- FOREIGN KEY desactivee' in line:
        removed += 1
        continue
    if '-- TABLE journals' in line:
        removed += 1
        continue
    cleaned.append(line)

content = '\n'.join(cleaned)

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)

print(f'Lignes -- FOREIGN KEY supprimees : {removed}')

# Vérifier
remaining = content.count('-- FOREIGN KEY')
print(f'Restantes : {remaining}')
