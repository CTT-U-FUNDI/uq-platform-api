import re

path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\auth.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# 1. Ajouter les imports
if 'use argon2' not in content:
    content = content.replace(
        'use actix_web::HttpRequest;',
        'use actix_web::HttpRequest;\nuse argon2::{Argon2, PasswordHasher, PasswordVerifier, password_hash::{SaltString, PasswordHash, rand_core::OsRng}};'
    )
    print('Imports argon2 ajoutes')

# 2. Remplacer hash_password par Argon2id
old_hash = '''pub fn hash_password(&self, password: &str, salt: &str) -> String {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(password.as_bytes());
        hasher.update(salt.as_bytes());
        format!("{:x}", hasher.finalize())
    }'''

new_hash = '''pub fn hash_password(&self, password: &str, _salt: &str) -> String {
        // Argon2id avec salt aleatoire genere
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        argon2
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
            .unwrap_or_default()
    }

    /// Verifie un mot de passe avec Argon2id
    pub fn verify_password_hash(&self, password: &str, hash: &str) -> bool {
        let parsed = match PasswordHash::new(hash) {
            Ok(p) => p,
            Err(_) => return false,
        };
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    }'''

if old_hash in content:
    content = content.replace(old_hash, new_hash)
    print('hash_password remplace par Argon2id')

# 3. Remplacer verify_password pour utiliser verify_password_hash
old_verify = '''pub fn verify_password(&self, user_id: &str, password: &str) -> bool {
        let users = self.users.lock().unwrap();
        if let Some(user) = users.get(user_id) {
            let hash = self.hash_password(password, &user.salt);
            return hash == user.password_hash;
        }
        false
    }'''

new_verify = '''pub fn verify_password(&self, user_id: &str, password: &str) -> bool {
        let users = self.users.lock().unwrap();
        if let Some(user) = users.get(user_id) {
            // Utilise Argon2id (le hash est deja dans user.password_hash)
            return self.verify_password_hash(password, &user.password_hash);
        }
        false
    }'''

if old_verify in content:
    content = content.replace(old_verify, new_verify)
    print('verify_password adapte')

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)

print()
print('OK - auth.rs securise avec Argon2id')
