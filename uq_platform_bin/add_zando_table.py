path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Trouver init_sqlite et ajouter la table zando_lieux
old = '''        CREATE INDEX IF NOT EXISTS idx_journals_account ON journals(account_id);'''
new = '''        CREATE INDEX IF NOT EXISTS idx_journals_account ON journals(account_id);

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

count = content.count(old)
content = content.replace(old, new)

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)

print(f'Table zando_lieux ajoutee : {count} occurrence(s)')
