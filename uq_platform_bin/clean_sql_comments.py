path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8', errors='ignore') as f:
    content = f.read()

# Compter les commentaires SQL problématiques
import re

# Supprimer les lignes de commentaires SQL avec caractères spéciaux
# Pattern : -- suivi de caractères non-ASCII
lines = content.split('\n')
cleaned_lines = []
removed = 0

for line in lines:
    stripped = line.strip()
    # Supprimer les commentaires SQL (-- ...) qui contiennent des caractères non-ASCII
    if stripped.startswith('--'):
        # Vérifier si contient des caractères non-ASCII
        has_non_ascii = any(ord(c) > 127 for c in stripped)
        if has_non_ascii:
            removed += 1
            continue  # Supprimer cette ligne
    cleaned_lines.append(line)

content = '\n'.join(cleaned_lines)

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)

print(f'Commentaires SQL non-ASCII supprimes : {removed}')
