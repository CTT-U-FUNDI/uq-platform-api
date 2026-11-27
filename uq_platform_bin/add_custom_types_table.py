path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Chercher un point d'insertion (après la table zando_lieux si elle existe, sinon après journals)
if 'zando_lieux' in content:
    old = "CREATE INDEX IF NOT EXISTS idx_zando_lieux_type ON zando_lieux(type);"
else:
    old = "CREATE INDEX IF NOT EXISTS idx_journals_account ON journals(account_id);"

new = old + '''

        CREATE TABLE IF NOT EXISTS custom_types (
            id TEXT PRIMARY KEY,
            owner_id TEXT NOT NULL,
            name TEXT NOT NULL,
            emoji TEXT DEFAULT '⭐',
            color TEXT DEFAULT '#4A9EFF',
            description TEXT,
            fields TEXT DEFAULT '[]',
            created_at INTEGER NOT NULL,
            FOREIGN KEY (owner_id) REFERENCES accounts(id)
        );

        CREATE INDEX IF NOT EXISTS idx_custom_types_owner ON custom_types(owner_id);'''

count = content.count(old)
content = content.replace(old, new)

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)

print(f'Table custom_types ajoutee : {count} occurrence(s)')
