import re

path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Vérifier si la table existe déjà
if 'CREATE TABLE IF NOT EXISTS custom_types' in content:
    print('Table custom_types existe deja')
else:
    # Chercher la DERNIÈRE CREATE TABLE pour insérer après
    all_creates = list(re.finditer(r'CREATE TABLE IF NOT EXISTS (\w+)', content))
    
    if all_creates:
        # Prendre la dernière
        last_create = all_creates[-1]
        table_name = last_create.group(1)
        print(f'Derniere table trouvee : {table_name}')
        
        # Trouver la fin de ce CREATE TABLE (le prochain ;)
        start_pos = last_create.start()
        end_pos = content.find(';', start_pos) + 1
        
        # Insérer après
        new_table = '''

        CREATE TABLE IF NOT EXISTS custom_types (
            id TEXT PRIMARY KEY,
            owner_id TEXT NOT NULL,
            name TEXT NOT NULL,
            emoji TEXT DEFAULT '',
            color TEXT DEFAULT '#4A9EFF',
            description TEXT DEFAULT '',
            fields TEXT DEFAULT '[]',
            created_at INTEGER NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_custom_types_owner ON custom_types(owner_id);'''
        
        content = content[:end_pos] + new_table + content[end_pos:]
        
        with open(path, 'w', encoding='utf-8') as f:
            f.write(content)
        
        print('Table custom_types ajoutee apres ' + table_name)
    else:
        print('Aucune CREATE TABLE trouvee')
