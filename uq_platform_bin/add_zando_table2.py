path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Vérifier si la table existe déjà
if 'zando_lieux' in content:
    print('Table zando_lieux existe deja')
else:
    # Chercher la première CREATE TABLE pour insérer après
    import re
    pattern = r"(CREATE TABLE IF NOT EXISTS journals \([^)]+\);)"
    match = re.search(pattern, content, re.DOTALL)
    
    if match:
        old_block = match.group(1)
        new_block = old_block + '''

        CREATE TABLE IF NOT EXISTS zando_lieux (
            id TEXT PRIMARY KEY,
            owner_id TEXT NOT NULL,
            type TEXT NOT NULL,
            name TEXT NOT NULL,
            description TEXT,
            photo_url TEXT,
            video_url TEXT,
            latitude REAL,
            longitude REAL,
            address TEXT,
            phone TEXT,
            email TEXT,
            hours TEXT,
            services TEXT,
            social_links TEXT,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL,
            published INTEGER DEFAULT 0,
            FOREIGN KEY (owner_id) REFERENCES accounts(id)
        );

        CREATE INDEX IF NOT EXISTS idx_zando_lieux_owner ON zando_lieux(owner_id);
        CREATE INDEX IF NOT EXISTS idx_zando_lieux_type ON zando_lieux(type);'''
        
        content = content.replace(old_block, new_block)
        
        with open(path, 'w', encoding='utf-8') as f:
            f.write(content)
        
        print('Table zando_lieux ajoutee')
    else:
        # Fallback : chercher la dernière CREATE INDEX
        last_index = content.rfind('CREATE INDEX IF NOT EXISTS')
        if last_index > 0:
            end_of_line = content.find(';', last_index) + 1
            
            new_table = '''

        CREATE TABLE IF NOT EXISTS zando_lieux (
            id TEXT PRIMARY KEY,
            owner_id TEXT NOT NULL,
            type TEXT NOT NULL,
            name TEXT NOT NULL,
            description TEXT,
            photo_url TEXT,
            video_url TEXT,
            latitude REAL,
            longitude REAL,
            address TEXT,
            phone TEXT,
            email TEXT,
            hours TEXT,
            services TEXT,
            social_links TEXT,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL,
            published INTEGER DEFAULT 0
        );

        CREATE INDEX IF NOT EXISTS idx_zando_lieux_owner ON zando_lieux(owner_id);'''
            
            content = content[:end_of_line] + new_table + content[end_of_line:]
            
            with open(path, 'w', encoding='utf-8') as f:
                f.write(content)
            
            print('Table zando_lieux ajoutee (fallback)')
        else:
            print('Aucun point d\'insertion trouve')
