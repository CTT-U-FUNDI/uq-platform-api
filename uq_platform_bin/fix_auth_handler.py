path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\api_handlers.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Remplacer le handler verify_account_exists
old_handler_start = 'pub async fn verify_account_exists(body: web::Json<serde_json::Value>) -> HttpResponse {'

if old_handler_start in content:
    # Trouver le debut et la fin du handler
    start = content.find(old_handler_start)
    # Chercher la prochaine '}\n\npub async fn' ou fin de fonction
    end = content.find('\npub async fn', start + 10)
    if end == -1:
        end = content.find('\n// ', start + 10)

    new_handler = '''pub async fn verify_account_exists(body: web::Json<serde_json::Value>) -> HttpResponse {
    let number = body.get("number").and_then(|v| v.as_str()).unwrap_or("");
    let email = body.get("email").and_then(|v| v.as_str()).unwrap_or("");
    let password = body.get("password").and_then(|v| v.as_str()).unwrap_or("");

    if number.is_empty() || email.is_empty() || password.is_empty() {
        return HttpResponse::BadRequest().json(json!({
            "status": "error",
            "message": "number, email et password requis"
        }));
    }

    // Chercher dans uq_index.db (P2P)
    let idx = crate::uq_index::UqIndex::shared("uq_index.db");

    match idx.verify_credentials(number, email, password) {
        Some(account_info) => HttpResponse::Ok().json(json!({
            "status": "success",
            "exists": true,
            "account": account_info
        })),
        None => HttpResponse::Unauthorized().json(json!({
            "status": "error",
            "message": "Identifiants incorrects"
        })),
    }
}
'''

    content = content[:start] + new_handler + content[end:]
    with open(path, 'w', encoding='utf-8') as f:
        f.write(content)
    print('OK - Handler verify_account_exists remplace par uq_index')
else:
    print('Handler non trouve')
