content = '''// ═══════════════════════════════════════════════════════════════
// UQ INDEX — Base de verification P2P
// Contient SEULEMENT les preuves (pas de donnees privees)
// ═══════════════════════════════════════════════════════════════

use rusqlite::{Connection, params};
use std::sync::{Arc, Mutex, OnceLock};
use serde_json::{json, Value};
use sha2::{Sha256, Digest};

static INDEX_INSTANCE: OnceLock<Arc<UqIndex>> = OnceLock::new();

pub struct UqIndex {
    conn: Arc<Mutex<Connection>>,
    db_path: String,
}

impl UqIndex {
    /// Singleton pour l'index
    pub fn shared(db_path: &str) -> Arc<UqIndex> {
        INDEX_INSTANCE.get_or_init(|| {
            Arc::new(UqIndex::new(db_path))
        }).clone()
    }

    /// Cree ou ouvre l'index
    pub fn new(db_path: &str) -> Self {
        let conn = Connection::open(db_path).expect("Failed to open uq_index.db");
        let idx = Self {
            conn: Arc::new(Mutex::new(conn)),
            db_path: db_path.to_string(),
        };
        idx.init_tables().expect("Failed to init tables");
        idx
    }

    /// Cree les tables si elles n'existent pas
    fn init_tables(&self) -> Result<(), rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(r#"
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
            );
            CREATE INDEX IF NOT EXISTS idx_email ON uq_index(uq_email);
            CREATE INDEX IF NOT EXISTS idx_pseudo ON uq_index(uq_pseudo);
        "#)?;
        Ok(())
    }

    /// Hash SHA-256 avec iterations (1000)
    pub fn hash_password(password: &str, salt: &str) -> String {
        let mut result = format!("{}{}", password, salt).into_bytes();
        for _ in 0..1000 {
            let mut hasher = Sha256::new();
            hasher.update(&result);
            result = hasher.finalize().to_vec();
        }
        hex::encode(result)
    }

    /// Hash identite (nom+prenom+pays+position)
    pub fn hash_identity(nom: &str, prenom: &str, pays: &str, position: u64) -> String {
        let data = format!("{}|{}|{}|{}", nom, prenom, pays, position);
        let mut hasher = Sha256::new();
        hasher.update(data.as_bytes());
        hex::encode(hasher.finalize())
    }

    /// Ajoute un compte dans l'index
    pub fn insert_account(
        &self,
        uq_number: &str,
        uq_email: &str,
        uq_pseudo: &str,
        hash_identity: &str,
        hash_password: &str,
        salt: &str,
        public_key: &[u8],
        is_owner: bool,
        db_path: &str,
    ) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO uq_index
             (uq_number, uq_email, uq_pseudo, hash_identity, hash_password, salt, public_key, is_owner, created_at, db_path)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                uq_number,
                uq_email,
                uq_pseudo,
                hash_identity,
                hash_password,
                salt,
                public_key,
                if is_owner { 1 } else { 0 },
                chrono::Utc::now().timestamp(),
                db_path,
            ],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Verifie les credentials d'un compte
    /// Retourne Some(json) si OK, None sinon
    pub fn verify_credentials(
        &self,
        uq_number: &str,
        uq_email: &str,
        password: &str,
    ) -> Option<Value> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT uq_number, uq_email, uq_pseudo, hash_password, salt, is_owner, db_path
             FROM uq_index WHERE uq_number = ?1 AND uq_email = ?2"
        ).ok()?;

        let row = stmt.query_row(params![uq_number, uq_email], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, i64>(5)?,
                row.get::<_, String>(6)?,
            ))
        }).ok()?;

        let (number, email, pseudo, stored_hash, salt, is_owner, db_path) = row;

        // Recalculer le hash du mot de passe fourni
        let computed = Self::hash_password(password, &salt);

        if computed != stored_hash {
            return None;
        }

        Some(json!({
            "uq_number": number,
            "uq_email": email,
            "uq_pseudo": pseudo,
            "is_owner": is_owner == 1,
            "db_path": db_path,
            "next_step": if is_owner == 1 { "unlock" } else { "2fa" }
        }))
    }

    /// Recupere un compte par uq_number
    pub fn get_account(&self, uq_number: &str) -> Option<Value> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT uq_number, uq_email, uq_pseudo, is_owner, db_path FROM uq_index WHERE uq_number = ?1"
        ).ok()?;

        stmt.query_row(params![uq_number], |row| {
            Ok(json!({
                "uq_number": row.get::<_, String>(0)?,
                "uq_email": row.get::<_, String>(1)?,
                "uq_pseudo": row.get::<_, String>(2)?,
                "is_owner": row.get::<_, i64>(3)? == 1,
                "db_path": row.get::<_, String>(4)?
            }))
        }).ok()
    }

    /// Compte total d'utilisateurs
    pub fn count(&self) -> u64 {
        let conn = self.conn.lock().unwrap();
        conn.query_row("SELECT COUNT(*) FROM uq_index", [], |r| r.get(0)).unwrap_or(0)
    }

    /// Stats de l'index
    pub fn stats(&self) -> Value {
        json!({
            "total_users": self.count(),
            "db_path": self.db_path,
            "storage": "uq_index.db"
        })
    }
}
'''

with open(r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\uq_index.rs', 'w', encoding='utf-8') as f:
    f.write(content)

print('OK - uq_index.rs cree')

# Ajouter au main.rs
main_path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\main.rs'
with open(main_path, 'r', encoding='utf-8') as f:
    main = f.read()

if 'mod uq_index;' not in main:
    main = main.replace('mod database;', 'mod database;\nmod uq_index;')
    with open(main_path, 'w', encoding='utf-8') as f:
        f.write(main)
    print('OK - uq_index ajoute a main.rs')
