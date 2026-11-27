path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\api_handlers.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

if 'pub async fn account_me' not in content:
    new_handler = '''
// ═══════════════════════════════════════════════════════════════
// ACCOUNT ME — Profil dynamique (via JWT)
// ═══════════════════════════════════════════════════════════════

pub async fn account_me(req: actix_web::HttpRequest) -> HttpResponse {
    use crate::auth::AuthManager;

    // Verifier JWT (user, admin, guardian)
    let claims = match AuthManager::require_role(&req, &["user", "admin", "guardian"]) {
        Ok(c) => c,
        Err(resp) => return resp,
    };

    let uq_number = &claims.sub;

    // Chercher dans uq_index.db
    let idx = crate::uq_index::UqIndex::shared("uq_index.db");

    match idx.get_account(uq_number) {
        Some(account) => HttpResponse::Ok().json(json!({
            "status": "success",
            "account": account
        })),
        None => HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Compte introuvable"
        })),
    }
}
'''
    content += new_handler
    with open(path, 'w', encoding='utf-8') as f:
        f.write(content)
    print('OK - Handler account_me ajoute')
else:
    print('Deja present')

# Ajouter la route
routes_path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\api_routes.rs'
with open(routes_path, 'r', encoding='utf-8') as f:
    routes = f.read()

if '/api/account/me' not in routes:
    old = '.route("/api/auth/verify-account", web::post().to(verify_account_exists))'
    new = old + chr(10) + '        .route("/api/account/me", web::get().to(account_me))'
    routes = routes.replace(old, new)
    with open(routes_path, 'w', encoding='utf-8') as f:
        f.write(routes)
    print('OK - Route /api/account/me ajoutee')
else:
    print('Route deja presente')
