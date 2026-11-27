path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\api_handlers.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Trouver le handler verify_account_exists et le remplacer
old_handler_start = 'pub async fn verify_account_exists(body: web::Json<serde_json::Value>) -> HttpResponse {'
old_handler_end = 'HttpResponse::Unauthorized().json(json!({\n        \"status\": \"error\",\n        \"exists\": false,\n        \"message\": \"Compte inexistant. Verifiez votre numero UQ.\"\n    }))\n}'

# Trouver les positions
start_pos = content.find(old_handler_start)
if start_pos == -1:
    print('Handler non trouve')
    exit(1)

# Trouver la fin (accolade fermante apres le start)
brace_count = 0
in_handler = False
end_pos = start_pos
for i in range(start_pos, len(content)):
    if content[i] == '{':
        brace_count += 1
        in_handler = True
    elif content[i] == '}':
        brace_count -= 1
        if in_handler and brace_count == 0:
            end_pos = i + 1
            break

old_handler = content[start_pos:end_pos]

# Nouveau handler avec vraie verification SQLite
new_handler = '''pub async fn verify_account_exists(body: web::Json<serde_json::Value>) -> HttpResponse {
    let number = body.get(\"number\").and_then(|v| v.as_str()).unwrap_or(\"\");
    let email = body.get(\"email\").and_then(|v| v.as_str()).unwrap_or(\"\");
    let password = body.get(\"password\").and_then(|v| v.as_str()).unwrap_or(\"\");

    if number.is_empty() || email.is_empty() || password.is_empty() {
        return HttpResponse::BadRequest().json(json!({
            \"status\": \"error\",
            \"message\": \"number, email et password requis\"
        }));
    }

    // 1. Hasher le mot de passe (meme logique que Python)
    use sha2::{Sha256, Digest};
    let salt = format!(\"uq_{}_salt_v1\", number.to_lowercase());
    let mut result = format!(\"{}{}\", password, salt).into_bytes();
    for _ in 0..1000 {
        let mut hasher = Sha256::new();
        hasher.update(&result);
        result = hasher.finalize().to_vec();
    }
    let password_hash = hex::encode(&result);

    // 2. Chercher le compte dans SQLite
    let db = Database::shared(\"uq_platform_db.json\");
    
    match db.verify_account_credentials(number, email, &password_hash) {
        Ok(Some((is_owner, next_step))) => {
            HttpResponse::Ok().json(json!({
                \"status\": \"success\",
                \"exists\": true,
                \"is_owner\": is_owner,
                \"next_step\": next_step
            }))
        },
        Ok(None) => {
            HttpResponse::Unauthorized().json(json!({
                \"status\": \"error\",
                \"exists\": false,
                \"message\": \"Compte inexistant ou identifiants incorrects\"
            }))
        },
        Err(e) => {
            HttpResponse::InternalServerError().json(json!({
                \"status\": \"error\",
                \"message\": format!(\"Erreur serveur: {}\", e)
            }))
        }
    }
}'''

content = content[:start_pos] + new_handler + content[end_pos:]

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)

print('OK - Handler verify_account_exists corrige (vraie verification SQLite)')
