# 1. Ajouter dans api_routes.rs
path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\api_routes.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Ajouter AVANT le dernier point-virgule
old = '.route("/api/journal/summary/{account_id}", web::get().to(journal_summary));'
new = old + '''

        // ─── UQ ADDRESSES (3 routes) ───
        .route("/api/address/generate-number", web::post().to(address_generate_number))
        .route("/api/address/generate-email", web::post().to(address_generate_email))
        .route("/api/address/generate-pseudo", web::post().to(address_generate_pseudo));'''

if old in content:
    content = content.replace(old, new)
    with open(path, 'w', encoding='utf-8') as f:
        f.write(content)
    print('OK - 3 routes ajoutees a api_routes.rs')
else:
    print('Pattern introuvable - voir api_routes.rs manuellement')

# 2. Ajouter les handlers dans api_handlers.rs
path2 = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\api_handlers.rs'
with open(path2, 'r', encoding='utf-8') as f:
    content2 = f.read()

handlers = '''
// ═══════════════════════════════════════════════════════════════
// UQ ADDRESSES — Generation (3 handlers)
// ═══════════════════════════════════════════════════════════════

pub async fn address_generate_number(body: web::Json<serde_json::Value>) -> HttpResponse {
    let country_code = body.get("country_code").and_then(|v| v.as_str()).unwrap_or("RDC");
    let nom = body.get("nom").and_then(|v| v.as_str()).unwrap_or("");
    let prenom = body.get("prenom").and_then(|v| v.as_str()).unwrap_or("");
    let position = body.get("position").and_then(|v| v.as_u64()).unwrap_or(1);
    
    let number = uq_blockchain::uq_address::generate_uq_number(country_code, nom, prenom, position);
    
    HttpResponse::Ok().json(json!({
        "status": "success",
        "uq_number": number,
        "country_code": country_code,
        "nom": nom,
        "prenom": prenom,
        "position": position
    }))
}

pub async fn address_generate_email(body: web::Json<serde_json::Value>) -> HttpResponse {
    let prenom = body.get("prenom").and_then(|v| v.as_str()).unwrap_or("");
    let existing_count = body.get("existing_count").and_then(|v| v.as_u64()).unwrap_or(0);
    
    let email = uq_blockchain::uq_address::generate_uq_email(prenom, existing_count);
    
    HttpResponse::Ok().json(json!({
        "status": "success",
        "uq_email": email
    }))
}

pub async fn address_generate_pseudo(body: web::Json<serde_json::Value>) -> HttpResponse {
    let prenom = body.get("prenom").and_then(|v| v.as_str()).unwrap_or("");
    let existing_count = body.get("existing_count").and_then(|v| v.as_u64()).unwrap_or(0);
    
    let pseudo = uq_blockchain::uq_address::generate_uq_pseudo(prenom, existing_count);
    
    HttpResponse::Ok().json(json!({
        "status": "success",
        "uq_pseudo": pseudo
    }))
}
'''

content2 = content2 + handlers
with open(path2, 'w', encoding='utf-8') as f:
    f.write(content2)
print('OK - 3 handlers ajoutes a api_handlers.rs')
