path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Ajouter les fonctions AVANT la dernière accolade de impl Database
# Trouver la fin de impl Database (dernier })
last_impl = content.rfind('impl Database')
if last_impl > 0:
    # Trouver la fin de ce bloc impl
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
    
    # Insérer AVANT la fermeture
    new_functions = '''

    // ═══════════════════════════════════════════════════════════════
    // 🏛️ ZANDO — LIEUX (mini-sites scrollables)
    // ═══════════════════════════════════════════════════════════════

    /// Crée un nouveau lieu Zando
    pub fn create_zando_lieu(
        &self,
        owner_id: &str,
        lieu_type: &str,
        name: &str,
        description: &str,
        photo_url: &str,
        video_url: &str,
        latitude: f64,
        longitude: f64,
        address: &str,
        phone: &str,
        email: &str,
        hours: &str,
        services: &str,
        social_links: &str,
    ) -> String {
        let conn = match self.sqlite_pool.get() {
            Ok(c) => c,
            Err(_) => return String::new(),
        };
        
        let id = format!("lieu_{}", chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0));
        let now = chrono::Utc::now().timestamp();
        
        let result = conn.execute(
            "INSERT INTO zando_lieux (id, owner_id, type, name, description, photo_url, video_url, latitude, longitude, address, phone, email, hours, services, social_links, created_at, updated_at, published)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, 0)",
            rusqlite::params![id, owner_id, lieu_type, name, description, photo_url, video_url, latitude, longitude, address, phone, email, hours, services, social_links, now, now],
        );
        
        if result.is_ok() { id } else { String::new() }
    }

    /// Récupère un lieu par ID
    pub fn get_zando_lieu(&self, id: &str) -> Option<serde_json::Value> {
        let conn = self.sqlite_pool.get().ok()?;
        conn.query_row(
            "SELECT id, owner_id, type, name, description, photo_url, video_url, latitude, longitude, address, phone, email, hours, services, social_links, created_at, published
             FROM zando_lieux WHERE id = ?1",
            rusqlite::params![id],
            |row| {
                Ok(serde_json::json!({
                    "id": row.get::<_, String>(0)?,
                    "owner_id": row.get::<_, String>(1)?,
                    "type": row.get::<_, String>(2)?,
                    "name": row.get::<_, String>(3)?,
                    "description": row.get::<_, String>(4)?,
                    "photo_url": row.get::<_, String>(5)?,
                    "video_url": row.get::<_, String>(6)?,
                    "latitude": row.get::<_, f64>(7)?,
                    "longitude": row.get::<_, f64>(8)?,
                    "address": row.get::<_, String>(9)?,
                    "phone": row.get::<_, String>(10)?,
                    "email": row.get::<_, String>(11)?,
                    "hours": row.get::<_, String>(12)?,
                    "services": row.get::<_, String>(13)?,
                    "social_links": row.get::<_, String>(14)?,
                    "created_at": row.get::<_, i64>(15)?,
                    "published": row.get::<_, i64>(16)? == 1,
                }))
            },
        ).ok()
    }

    /// Liste tous les lieux publiés
    pub fn get_all_zando_lieux(&self, lieu_type: Option<&str>) -> Vec<serde_json::Value> {
        let conn = match self.sqlite_pool.get() {
            Ok(c) => c,
            Err(_) => return vec![],
        };
        
        let query = match lieu_type {
            Some(_) => "SELECT id, owner_id, type, name, description, photo_url, video_url, latitude, longitude, address, phone, email, hours, services, social_links, created_at, published FROM zando_lieux WHERE published = 1 AND type = ?1 ORDER BY created_at DESC LIMIT 100",
            None => "SELECT id, owner_id, type, name, description, photo_url, video_url, latitude, longitude, address, phone, email, hours, services, social_links, created_at, published FROM zando_lieux WHERE published = 1 ORDER BY created_at DESC LIMIT 100",
        };
        
        let mut stmt = match conn.prepare(query) {
            Ok(s) => s,
            Err(_) => return vec![],
        };
        
        let rows = if let Some(t) = lieu_type {
            stmt.query_map(rusqlite::params![t], |row| {
                Ok(serde_json::json!({
                    "id": row.get::<_, String>(0)?,
                    "owner_id": row.get::<_, String>(1)?,
                    "type": row.get::<_, String>(2)?,
                    "name": row.get::<_, String>(3)?,
                    "description": row.get::<_, String>(4)?,
                    "photo_url": row.get::<_, String>(5)?,
                    "video_url": row.get::<_, String>(6)?,
                    "latitude": row.get::<_, f64>(7)?,
                    "longitude": row.get::<_, f64>(8)?,
                    "address": row.get::<_, String>(9)?,
                    "phone": row.get::<_, String>(10)?,
                    "email": row.get::<_, String>(11)?,
                    "hours": row.get::<_, String>(12)?,
                    "services": row.get::<_, String>(13)?,
                    "social_links": row.get::<_, String>(14)?,
                    "created_at": row.get::<_, i64>(15)?,
                    "published": row.get::<_, i64>(16)? == 1,
                }))
            })
        } else {
            stmt.query_map([], |row| {
                Ok(serde_json::json!({
                    "id": row.get::<_, String>(0)?,
                    "owner_id": row.get::<_, String>(1)?,
                    "type": row.get::<_, String>(2)?,
                    "name": row.get::<_, String>(3)?,
                    "description": row.get::<_, String>(4)?,
                    "photo_url": row.get::<_, String>(5)?,
                    "video_url": row.get::<_, String>(6)?,
                    "latitude": row.get::<_, f64>(7)?,
                    "longitude": row.get::<_, f64>(8)?,
                    "address": row.get::<_, String>(9)?,
                    "phone": row.get::<_, String>(10)?,
                    "email": row.get::<_, String>(11)?,
                    "hours": row.get::<_, String>(12)?,
                    "services": row.get::<_, String>(13)?,
                    "social_links": row.get::<_, String>(14)?,
                    "created_at": row.get::<_, i64>(15)?,
                    "published": row.get::<_, i64>(16)? == 1,
                }))
            })
        };
        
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

    /// Publie un lieu
    pub fn publish_zando_lieu(&self, id: &str) -> Result<(), String> {
        let conn = self.sqlite_pool.get().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE zando_lieux SET published = 1, updated_at = ?1 WHERE id = ?2",
            rusqlite::params![chrono::Utc::now().timestamp(), id],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }
'''
    
    content = content[:i] + new_functions + content[i:]
    
    with open(path, 'w', encoding='utf-8') as f:
        f.write(content)
    
    print('Fonctions CRUD Zando lieux ajoutees')
else:
    print('impl Database non trouve')
