import re

path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Supprimer les virgules suivies d'une parenthèse fermante sur la ligne suivante
# Pattern : "," suivi de "\n" suivi de ")"
# On remplace par "\n)")

# Attention : on veut UNIQUEMENT corriger dans les CREATE TABLE
# Supprimer les virgules orphelines : ,\n    )  → \n    )

count = 0
lines = content.split('\n')
cleaned = []

for i, line in enumerate(lines):
    # Vérifier si la ligne actuelle se termine par une virgule
    if line.rstrip().endswith(','):
        # Vérifier si la ligne suivante (après lignes vides) est juste ")"
        next_line = None
        for j in range(i+1, min(i+3, len(lines))):
            if lines[j].strip():
                next_line = lines[j].strip()
                break
        
        if next_line == ');':
            # Supprimer la virgule
            cleaned.append(line.rstrip()[:-1])
            count += 1
            continue
    
    cleaned.append(line)

content = '\n'.join(cleaned)

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)

print(f'Virgules orphelines supprimees : {count}')
