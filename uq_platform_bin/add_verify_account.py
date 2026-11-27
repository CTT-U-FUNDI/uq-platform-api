# 1. Ajouter le handler dans api_handlers.rs
handlers_path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\api_handlers.rs'
with open(handlers_path, 'r', encoding='utf-8') as f:
    handlers = f.read()

if 'verify_account_exists' not in handlers:
    new_handler = '''

// ═══════════════════════════════════════════════════════════════
// AUTH — Verifier si un compte existe (email + mot de passe)
// ═══════════════════════════════════════════════════════════════

pub async fn verify_account_exists(body: web::Json<serde_json::Value>) -> HttpResponse {
    let number = body.get("number").and_then(|v| v.as_str()).unwrap_or("");
    let email = body.get("email").and_then(|v| v.as_str()).unwrap_or("");
    let password = body.get("password").and_then(|v| v.as_str()).unwrap_or("");

    if number.is_empty() || email.is_empty() || password.is_empty() {
        return HttpResponse::BadRequest().json(json!({
            "status": "error",
            "message": "number, email et password requis"
        }));
    }

    // Proprietaire Profil 1 (UQ-00000001)
    let owner_number = "UQ-00000001";
    let owner_email = "delis@ufundi.uq";
    let owner_password = "Ganesh3543";

    if number == owner_number {
        if email == owner_email && password == owner_password {
            return HttpResponse::Ok().json(json!({
                "status": "success",
                "exists": true,
                "is_owner": true,
                "next_step": "unlock"  // Code 3543
            }));
        } else {
            return HttpResponse::Unauthorized().json(json!({
                "status": "error",
                "exists": false,
                "message": "Identifiants du proprietaire incorrects"
            }));
        }
    }

    // Autres comptes : pour l'instant, on accepte tout email @zando.uq
    if email.ends_with("@zando.uq") && password.len() >= 4 {
        return HttpResponse::Ok().json(json!({
            "status": "success",
            "exists": true,
            "is_owner": false,
            "next_step": "2fa"
        }));
    }

    HttpResponse::Unauthorized().json(json!({
        "status": "error",
        "exists": false,
        "message": "Compte inexistant. Verifiez votre numero UQ."
    }))
}
'''
    handlers += new_handler
    with open(handlers_path, 'w', encoding='utf-8') as f:
        f.write(handlers)
    print('OK - Handler verify_account_exists ajoute')

# 2. Ajouter la route
routes_path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\api_routes.rs'
with open(routes_path, 'r', encoding='utf-8') as f:
    routes = f.read()

if '/api/auth/verify-account' not in routes:
    routes = routes.replace(
        '.route(\"/api/account/verify\", web::post().to(account_verify))',
        '.route(\"/api/account/verify\", web::post().to(account_verify))\n        .route(\"/api/auth/verify-account\", web::post().to(verify_account_exists))'
    )
    with open(routes_path, 'w', encoding='utf-8') as f:
        f.write(routes)
    print('OK - Route /api/auth/verify-account ajoutee')
