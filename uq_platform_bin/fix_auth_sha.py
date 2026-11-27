path = r'C:\Users\destin\Desktop\UQ_Platform\uq_platform_bin\src\auth.rs'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# 1. Remplacer les imports Argon2 par SHA-256
content = content.replace(
    'use argon2::{Argon2, PasswordHasher, PasswordVerifier, password_hash::{SaltString, PasswordHash, rand_core::OsRng}};',
    'use sha2::{Sha256, Digest};\nuse rand::RngCore;'
)

# 2. Remplacer hash_password par SHA-256 + salt
old_hash = '''pub fn hash_password(&self, password: &str, _salt: &str) -> String {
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

new_hash = '''pub fn hash_password(&self, password: &str, salt: &str) -> String {
        // SHA-256 avec salt (1000 iterations pour ralentir)
        let mut result = format!("{}{}", password, salt).into_bytes();
        for _ in 0..1000 {
            let mut hasher = Sha256::new();
            hasher.update(&result);
            result = hasher.finalize().to_vec();
        }
        hex::encode(result)
    }

    /// Verifie un mot de passe
    pub fn verify_password_hash(&self, password: &str, salt: &str, hash: &str) -> bool {
        self.hash_password(password, salt) == hash
    }

    /// Genere un salt aleatoire
    pub fn generate_salt(&self) -> String {
        let mut salt = [0u8; 16];
        rand::thread_rng().fill_bytes(&mut salt);
        hex::encode(salt)
    }'''

if old_hash in content:
    content = content.replace(old_hash, new_hash)
    print('hash_password -> SHA-256 1000 iter + salt')

# 3. Adapter verify_password
old_verify = '''pub fn verify_password(&self, user_id: &str, password: &str) -> bool {
        let users = self.users.lock().unwrap();
        if let Some(user) = users.get(user_id) {
            // Utilise Argon2id (le hash est deja dans user.password_hash)
            return self.verify_password_hash(password, &user.password_hash);
        }
        false
    }'''

new_verify = '''pub fn verify_password(&self, user_id: &str, password: &str) -> bool {
        let users = self.users.lock().unwrap();
        if let Some(user) = users.get(user_id) {
            return self.verify_password_hash(password, &user.salt, &user.password_hash);
        }
        false
    }'''

if old_verify in content:
    content = content.replace(old_verify, new_verify)
    print('verify_password adapte')

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)

print()
print('OK - auth.rs utilise SHA-256 1000 iterations')
