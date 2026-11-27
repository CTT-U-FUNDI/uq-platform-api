import sqlite3

# Nouvelle base : uq_index.db
INDEX_DB = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\uq_index.db'

conn = sqlite3.connect(INDEX_DB)
cur = conn.cursor()

cur.execute('''
    CREATE TABLE IF NOT EXISTS uq_index (
        uq_number       TEXT PRIMARY KEY,
        uq_email        TEXT UNIQUE NOT NULL,
        uq_pseudo       TEXT UNIQUE NOT NULL,
        hash_identity   TEXT NOT NULL,
        hash_password   TEXT NOT NULL,
        salt            TEXT NOT NULL,
        public_key      BLOB NOT NULL,
        is_owner        INTEGER DEFAULT 0,
        created_at      INTEGER NOT NULL,
        db_path         TEXT NOT NULL
    )
''')

conn.commit()
print('OK - uq_index.db cree avec table uq_index')
conn.close()
