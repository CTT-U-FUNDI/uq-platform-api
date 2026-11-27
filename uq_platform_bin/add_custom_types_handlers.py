path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\api_handlers.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

new_handlers = '''

// ═══════════════════════════════════════════════════════════════
// ⭐ CUSTOM TYPES (types de lieux personnalisés)
// ═══════════════════════════════════════════════════════════════

/// Crée un nouveau type personnalisé
pub async fn custom_type_create(body: web::Json<serde_json::Value>) -> HttpResponse {
    let db = Database::shared("uq_platform_db.json");
    
    let owner_id = body.get("owner_id").and_then(|v| v.as_str()).unwrap_or("");
    let name = body.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let emoji = body.get("emoji").and_then(|v| v.as_str()).unwrap_or("⭐");
    let color = body.get("color").and_then(|v| v.as_str()).unwrap_or("#4A9EFF");
    let description = body.get("description").and_then(|v| v.as_str()).unwrap_or("");
    let fields = body.get("fields").and_then(|v| v.as_str()).unwrap_or("[]");
    
    if name.is_empty() {
        return HttpResponse::BadRequest().json(json!({"status": "error", "message": "name requis"}));
    }
    
    let id = db.create_custom_type(owner_id, name, emoji, color, description, fields);
    
    if id.is_empty() {
        return HttpResponse::BadRequest().json(json!({"status": "error", "message": "Creation echouee"}));
    }
    
    HttpResponse::Ok().json(json!({
        "status": "success",
        "type_id": id
    }))
}

/// Liste les types personnalisés d'un utilisateur
pub async fn custom_types_by_owner(path: web::Path<String>) -> HttpResponse {
    let db = Database::shared("uq_platform_db.json");
    let owner_id = path.into_inner();
    let types = db.get_custom_types_by_owner(&owner_id);
    
    HttpResponse::Ok().json(json!({
        "status": "success",
        "types": types,
        "total": types.len()
    }))
}

/// Liste TOUS les types personnalisés
pub async fn custom_types_list() -> HttpResponse {
    let db = Database::shared("uq_platform_db.json");
    let types = db.get_all_custom_types();
    
    HttpResponse::Ok().json(json!({
        "status": "success",
        "types": types,
        "total": types.len()
    }))
}

/// Récupère un type par ID
pub async fn custom_type_get(path: web::Path<String>) -> HttpResponse {
    let db = Database::shared("uq_platform_db.json");
    let id = path.into_inner();
    
    match db.get_custom_type(&id) {
        Some(t) => HttpResponse::Ok().json(json!({"status": "success", "type": t})),
        None => HttpResponse::NotFound().json(json!({"status": "error", "message": "Type non trouve"}))
    }
}

/// Supprime un type personnalisé
pub async fn custom_type_delete(path: web::Path<String>) -> HttpResponse {
    let db = Database::shared("uq_platform_db.json");
    let id = path.into_inner();
    
    match db.delete_custom_type(&id) {
        Ok(()) => HttpResponse::Ok().json(json!({"status": "success"})),
        Err(e) => HttpResponse::BadRequest().json(json!({"status": "error", "message": e}))
    }
}
'''

content = content + new_handlers

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)

print('Handlers custom_types ajoutes')
