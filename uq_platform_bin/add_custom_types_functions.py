path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Trouver la fin de impl Database
last_impl = content.rfind('impl Database')
if last_impl > 0:
    depth = 0
    i = content.find('{', last_impl)
    start = i
    while i < len(content):
        if content[i] == '{':
            depth += 1
        elif content[i] == '}':
            depth -= 1
            if depth == 0:
                break
        i += 1
    
    new_functions = '''

    // ═══════════════════════════════════════════════════════════════
    // ⭐ CUSTOM TYPES (types de lieux personnalisés)
    // ═══════════════════════════════════════════════════════════════

    /// Crée un nouveau type personnalisé
    pub fn create_custom_type(
        &self,
        owner_id: &str,
        name: &str,
        emoji: &str,
        color: &str,
        description: &str,
        fields: &str,
    ) -> String {
        let conn = match self.sqlite_pool.get() {
            Ok(c) => c,
            Err(_) => return String::new(),
        };
        
        let id = format!("ctype_{}", chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0));
        let now = chrono::Utc::now().timestamp();
        
        let result = conn.execute(
            "INSERT INTO custom_types (id, owner_id, name, emoji, color, description, fields, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            rusqlite::params![id, owner_id, name, emoji, color, description, fields, now],
        );
        
        if result.is_ok() { id } else { String::new() }
    }

    /// Récupère un type personnalisé par ID
    pub fn get_custom_type(&self, id: &str) -> Option<serde_json::Value> {
        let conn = self.sqlite_pool.get().ok()?;
        conn.query_row(
            "SELECT id, owner_id, name, emoji, color, description, fields, created_at FROM custom_types WHERE id = ?1",
            rusqlite::params![id],
            |row| {
                Ok(serde_json::json!({
                    "id": row.get::<_, String>(0)?,
                    "owner_id": row.get::<_, String>(1)?,
                    "name": row.get::<_, String>(2)?,
                    "emoji": row.get::<_, String>(3)?,
                    "color": row.get::<_, String>(4)?,
                    "description": row.get::<_, String>(5)?,
                    "fields": row.get::<_, String>(6)?,
                    "created_at": row.get::<_, i64>(7)?,
                }))
            },
        ).ok()
    }

    /// Liste les types personnalisés d'un utilisateur
    pub fn get_custom_types_by_owner(&self, owner_id: &str) -> Vec<serde_json::Value> {
        let conn = match self.sqlite_pool.get() {
            Ok(c) => c,
            Err(_) => return vec![],
        };
        
        let mut stmt = match conn.prepare(
            "SELECT id, owner_id, name, emoji, color, description, fields, created_at FROM custom_types WHERE owner_id = ?1 ORDER BY created_at DESC"
        ) {
            Ok(s) => s,
            Err(_) => return vec![],
        };
        
        let rows = stmt.query_map(rusqlite::params![owner_id], |row| {
            Ok(serde_json::json!({
                "id": row.get::<_, String>(0)?,
                "owner_id": row.get::<_, String>(1)?,
                "name": row.get::<_, String>(2)?,
                "emoji": row.get::<_, String>(3)?,
                "color": row.get::<_, String>(4)?,
                "description": row.get::<_, String>(5)?,
                "fields": row.get::<_, String>(6)?,
                "created_at": row.get::<_, i64>(7)?,
            }))
        });
        
        let mut result = Vec::new();
        if let Ok(iter) = rows {
            for row in iter {
                if let Ok(entry) = row {
                    result.push(entry);
                }
            }
        }
        result
    }

    /// Liste TOUS les types personnalisés (pour le feed)
    pub fn get_all_custom_types(&self) -> Vec<serde_json::Value> {
        let conn = match self.sqlite_pool.get() {
            Ok(c) => c,
            Err(_) => return vec![],
        };
        
        let mut stmt = match conn.prepare(
            "SELECT id, owner_id, name, emoji, color, description, fields, created_at FROM custom_types ORDER BY created_at DESC LIMIT 100"
        ) {
            Ok(s) => s,
            Err(_) => return vec![],
        };
        
        let rows = stmt.query_map([], |row| {
            Ok(serde_json::json!({
                "id": row.get::<_, String>(0)?,
                "owner_id": row.get::<_, String>(1)?,
                "name": row.get::<_, String>(2)?,
                "emoji": row.get::<_, String>(3)?,
                "color": row.get::<_, String>(4)?,
                "description": row.get::<_, String>(5)?,
                "fields": row.get::<_, String>(6)?,
                "created_at": row.get::<_, i64>(7)?,
            }))
        });
        
        let mut result = Vec::new();
        if let Ok(iter) = rows {
            for row in iter {
                if let Ok(entry) = row {
                    result.push(entry);
                }
            }
        }
        result
    }

    /// Supprime un type personnalisé
    pub fn delete_custom_type(&self, id: &str) -> Result<(), String> {
        let conn = self.sqlite_pool.get().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM custom_types WHERE id = ?1", rusqlite::params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }
'''
    
    content = content[:i] + new_functions + content[i:]
    
    with open(path, 'w', encoding='utf-8') as f:
        f.write(content)
    
    print('Fonctions custom_types ajoutees')
else:
    print('impl Database non trouve')
