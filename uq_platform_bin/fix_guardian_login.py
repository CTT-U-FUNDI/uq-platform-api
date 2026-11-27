path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\guardian_routes.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

old = '''    if number == OWNER_NUMBER && email == OWNER_EMAIL && password == OWNER_PASSWORD_INITIAL.as_str() {
        state.failed_attempts = 0;
        state.session_active = true;
        drop(state);
        // Issue a JWT token for the guardian session (24h)
        let auth = crate::auth::AuthManager::new();
        match auth.create_jwt(OWNER_NUMBER, \"guardian\", 24) {'''

new = '''    // CAS 1 : Proprietaire (hardcode)
    let is_owner = number == OWNER_NUMBER
        && email == OWNER_EMAIL
        && password == OWNER_PASSWORD_INITIAL.as_str();

    if is_owner {
        state.failed_attempts = 0;
        state.session_active = true;
        drop(state);
        // Issue a JWT token for the guardian session (24h)
        let auth = crate::auth::AuthManager::new();
        match auth.create_jwt(OWNER_NUMBER, \"guardian\", 24) {'''

if old in content:
    content = content.replace(old, new)
    print('OK - Detection owner separee')

# Ajouter le CAS 2 : utilisateur normal via uq_index
old2 = '''    } else {
        state.failed_attempts += 1;
        if state.failed_attempts >= 3 {'''

new2 = '''    } else {
        // CAS 2 : Utilisateur normal -> verifier dans uq_index.db
        let idx = crate::uq_index::UqIndex::shared(\"uq_index.db\");
        if let Some(account) = idx.verify_credentials(number, email, password) {
            state.failed_attempts = 0;
            state.session_active = true;
            drop(state);
            let auth = crate::auth::AuthManager::new();
            match auth.create_jwt(number, \"user\", 24) {
                Ok(token) => return HttpResponse::Ok().json(json!({
                    \"status\": \"success\",
                    \"message\": \"Connexion reussie\",
                    \"token\": token,
                    \"account\": account
                })),
                Err(_) => return HttpResponse::InternalServerError().json(json!({
                    \"status\": \"error\",
                    \"message\": \"Failed to create token\"
                })),
            }
        }

        state.failed_attempts += 1;
        if state.failed_attempts >= 3 {'''

if old2 in content:
    content = content.replace(old2, new2)
    print('OK - Verification utilisateur normal ajoutee')

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)
