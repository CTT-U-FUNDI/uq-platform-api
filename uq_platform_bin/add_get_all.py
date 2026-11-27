path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\database.rs'
with open(path, 'r', encoding='utf-8') as f:
    lines = f.readlines()

# Trouver la ligne avec 'pub fn get_shop_items'
insert_at = None
for i, line in enumerate(lines):
    if 'pub fn get_shop_items(&self, shop_id: &str)' in line:
        insert_at = i
        break

if insert_at is None:
    print('Fonction get_shop_items introuvable')
    exit(1)

print(f'Fonction trouvee a la ligne {insert_at+1}')

# La fonction get_all_shop_items a inserer AVANT
new_function = '''    /// Recupere TOUS les items Zando (sans filtre shop_id)
    pub fn get_all_shop_items(&self) -> Vec<serde_json::Value> {
        let conn = match self.sqlite_pool.get() {
            Ok(c) => c,
            Err(_) => return vec![],
        };
        
        let mut stmt = match conn.prepare(
            "SELECT id, shop_id, item_type, media_urls, title, description, price_fxb, price_usd, category, commission_enabled, commission_rate, rating, review_count, comment_count, share_count, published FROM shop_items ORDER BY created_at DESC LIMIT 500"
        ) {
            Ok(s) => s,
            Err(_) => return vec![],
        };
        
        let rows = match stmt.query_map([], |row| {
            Ok(serde_json::json!({
                "id": row.get::<_, String>(0)?,
                "shop_id": row.get::<_, String>(1)?,
                "type": row.get::<_, String>(2)?,
                "media_urls": row.get::<_, String>(3)?,
                "title": row.get::<_, String>(4)?,
                "description": row.get::<_, String>(5)?,
                "price_fxb": row.get::<_, i64>(6)?,
                "price_usd": row.get::<_, f64>(7)?,
                "category": row.get::<_, String>(8)?,
                "commission_enabled": row.get::<_, i64>(9)? == 1,
                "commission_rate": row.get::<_, i64>(10)?,
                "rating": row.get::<_, f64>(11)?,
                "review_count": row.get::<_, i64>(12)?,
                "comment_count": row.get::<_, i64>(13)?,
                "share_count": row.get::<_, i64>(14)?,
                "published": row.get::<_, i64>(15)? == 1,
            }))
        }) {
            Ok(r) => r,
            Err(_) => return vec![],
        };
        
        let mut result = Vec::new();
        for row in rows {
            if let Ok(item) = row {
                result.push(item);
            }
        }
        result
    }
    
'''

# Inserer avant la ligne de get_shop_items
new_lines = lines[:insert_at] + [new_function] + lines[insert_at:]

with open(path, 'w', encoding='utf-8') as f:
    f.writelines(new_lines)

print()
print('OK - get_all_shop_items() ajoutee')
