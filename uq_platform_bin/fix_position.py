path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8') as f:
    lines = f.readlines()

# Trouver les lignes à corriger
# Ligne 1185 (index 1184) : rusqlite::params![...],
# Ligne 1186-1187 : vides
# Ligne 1188 : // Journal du destinataire
# Ligne 1189-1192 : le INSERT journals
# Ligne 1193 : vide
# Ligne 1194 : );  ← le vrai point-virgule du INSERT transactions

# CORRECTION : déplacer le ); AVANT le journal
# 1. Supprimer le ); à la ligne 1194
# 2. Ajouter ); après la ligne 1185

# Construire le nouveau contenu
new_lines = []
skip_journal = False

for i, line in enumerate(lines):
    line_num = i + 1
    
    # Après la ligne 1185 (rusqlite::params), ajouter );
    if line_num == 1185:
        new_lines.append(line)
        new_lines.append('                        );\n')
        continue
    
    # Sauter les lignes 1186-1194 (les vides + journal + ;)
    if line_num >= 1186 and line_num <= 1194:
        continue
    
    new_lines.append(line)

with open(path, 'w', encoding='utf-8') as f:
    f.writelines(new_lines)

print('Corrigé : ); déplacé avant le journal')
