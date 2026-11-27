path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\api_handlers.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Ajouter les handlers à la fin du fichier
new_handlers = '''

// ═══════════════════════════════════════════════════════════════
// 🏛️ ZANDO — LIEUX (mini-sites scrollables)
// ═══════════════════════════════════════════════════════════════

/// Crée un nouveau lieu Zando
pub async fn zando_lieu_create(body: web::Json<serde_json::Value>) -> HttpResponse {
    let db = Database::shared("uq_platform_db.json");
    
    let owner_id = body.get("owner_id").and_then(|v| v.as_str()).unwrap_or("");
    let lieu_type = body.get("type").and_then(|v| v.as_str()).unwrap_or("boutique");
    let name = body.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let description = body.get("description").and_then(|v| v.as_str()).unwrap_or("");
    let photo_url = body.get("photo_url").and_then(|v| v.as_str()).unwrap_or("");
    let video_url = body.get("video_url").and_then(|v| v.as_str()).unwrap_or("");
    let latitude = body.get("latitude").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let longitude = body.get("longitude").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let address = body.get("address").and_then(|v| v.as_str()).unwrap_or("");
    let phone = body.get("phone").and_then(|v| v.as_str()).unwrap_or("");
    let email = body.get("email").and_then(|v| v.as_str()).unwrap_or("");
    let hours = body.get("hours").and_then(|v| v.as_str()).unwrap_or("[]");
    let services = body.get("services").and_then(|v| v.as_str()).unwrap_or("[]");
    let social_links = body.get("social_links").and_then(|v| v.as_str()).unwrap_or("[]");
    
    let id = db.create_zando_lieu(
        owner_id, lieu_type, name, description, photo_url, video_url,
        latitude, longitude, address, phone, email, hours, services, social_links,
    );
    
    if id.is_empty() {
        return HttpResponse::BadRequest().json(json!({"status": "error", "message": "Creation echouee"}));
    }
    
    HttpResponse::Ok().json(json!({
        "status": "success",
        "lieu_id": id
    }))
}

/// Liste tous les lieux publiés
pub async fn zando_lieux_list() -> HttpResponse {
    let db = Database::shared("uq_platform_db.json");
    let lieux = db.get_all_zando_lieux(None);
    
    HttpResponse::Ok().json(json!({
        "status": "success",
        "lieux": lieux,
        "total": lieux.len()
    }))
}

/// Liste les lieux par type
pub async fn zando_lieux_by_type(path: web::Path<String>) -> HttpResponse {
    let db = Database::shared("uq_platform_db.json");
    let lieu_type = path.into_inner();
    let lieux = db.get_all_zando_lieux(Some(&lieu_type));
    
    HttpResponse::Ok().json(json!({
        "status": "success",
        "type": lieu_type,
        "lieux": lieux,
        "total": lieux.len()
    }))
}

/// Récupère un lieu par ID
pub async fn zando_lieu_get(path: web::Path<String>) -> HttpResponse {
    let db = Database::shared("uq_platform_db.json");
    let id = path.into_inner();
    
    match db.get_zando_lieu(&id) {
        Some(lieu) => HttpResponse::Ok().json(json!({
            "status": "success",
            "lieu": lieu
        })),
        None => HttpResponse::NotFound().json(json!({"status": "error", "message": "Lieu non trouve"}))
    }
}

/// Publie un lieu
pub async fn zando_lieu_publish(path: web::Path<String>) -> HttpResponse {
    let db = Database::shared("uq_platform_db.json");
    let id = path.into_inner();
    
    match db.publish_zando_lieu(&id) {
        Ok(()) => HttpResponse::Ok().json(json!({"status": "success"})),
        Err(e) => HttpResponse::BadRequest().json(json!({"status": "error", "message": e}))
    }
}
'''

content = content + new_handlers

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)

print('Handlers Zando lieux ajoutes')
