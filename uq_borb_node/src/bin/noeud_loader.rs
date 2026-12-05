//! Loader sécurisé pour le nœud BORB chiffré.
//!
//! Flux :
//!   1. Lit le fichier .benc (magic BORBENC1 + nonce + ciphertext)
//!   2. Construit la requête {binaire_id, uq_owner, ts, signature}
//!   3. Signe avec la clé privée owner Ed25519 (env BORB_OWNER_SK ou fichier)
//!   4. POST /api/binaire/decrypt → UQ vérifie signature → retourne clé AES-256
//!   5. Déchiffre AES-256-GCM en mémoire
//!   6. Écrit dans un fichier temporaire, exécute, supprime
//!
//! Usage :
//!   noeud_loader.exe [--binaire borb_node] [--uq UQ-00000001]
//!   Variables env :
//!     BORB_UQ_URL     — URL de UQ Platform (défaut http://localhost:5000)
//!     BORB_OWNER_SK   — clé privée owner Ed25519, 64 hex chars (32 bytes seed)
//!     BORB_OWNER_SK_FILE — fichier contenant la clé privée (alternative)

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use ed25519_dalek::{Signer, SigningKey};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MAGIC: &[u8; 8] = b"BORBENC1";
const NONCE_LEN: usize = 12;

fn main() {
    let args: Vec<String> = env::args().collect();
    let binaire_id = arg_val(&args, "--binaire").unwrap_or_else(|| "borb_node".to_string());
    let uq_owner = arg_val(&args, "--uq").unwrap_or_else(|| "UQ-00000001".to_string());

    let uq_url = env::var("BORB_UQ_URL")
        .unwrap_or_else(|_| "http://localhost:5000".to_string());

    eprintln!("🔐 [loader] Binaire protégé : {}", binaire_id);
    eprintln!("🔐 [loader] Owner : {}", uq_owner);
    eprintln!("🌐 [loader] UQ Platform : {}", uq_url);

    // 1. Lire le binaire chiffré
    let encrypted_path = find_encrypted_binary(&binaire_id);
    let encrypted_data = match fs::read(&encrypted_path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("❌ [loader] Binaire chiffré introuvable : {}", encrypted_path.display());
            eprintln!("   Erreur : {}", e);
            eprintln!("   Déposez le fichier {} à côté du loader ou dans data/binaires/", format!("{}_encrypted.benc", binaire_id));
            std::process::exit(1);
        }
    };
    eprintln!("📦 [loader] Binaire chiffré : {} octets", encrypted_data.len());

    // 2. Charger la clé privée owner pour signer
    let sk = match charger_cle_owner() {
        Ok(k) => k,
        Err(e) => {
            eprintln!("❌ [loader] Clé owner introuvable : {}", e);
            eprintln!("   Définissez BORB_OWNER_SK (64 hex) ou BORB_OWNER_SK_FILE");
            std::process::exit(1);
        }
    };

    // 3. Demander la clé de déchiffrement à UQ
    let cle = match demander_cle_uq(&uq_url, &binaire_id, &uq_owner, &sk) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("❌ [loader] Échec demande clé : {}", e);
            std::process::exit(1);
        }
    };
    eprintln!("🔑 [loader] Clé AES-256 reçue ({} chars)", cle.len());

    // 4. Déchiffrer AES-256-GCM
    let decrypted = match dechiffrer(&encrypted_data, &cle) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("❌ [loader] Échec déchiffrement : {}", e);
            std::process::exit(1);
        }
    };
    eprintln!("✅ [loader] Binaire déchiffré : {} octets", decrypted.len());

    // Sécurité : effacer la clé de la mémoire dès que possible
    let mut cle_bytes = cle.into_bytes();
    for b in cle_bytes.iter_mut() { *b = 0; }
    drop(cle_bytes);

    // 5. Écrire dans un fichier temporaire et exécuter
    let temp_path = env::temp_dir().join(format!("borb_node_{}.exe", std::process::id()));
    if let Err(e) = fs::write(&temp_path, &decrypted) {
        eprintln!("❌ [loader] Échec écriture temporaire : {}", e);
        std::process::exit(1);
    }

    // Effacer le plaintext de la mémoire
    let mut dec = decrypted;
    for b in dec.iter_mut() { *b = 0; }
    drop(dec);

    eprintln!("🚀 [loader] Exécution du nœud BORB...");

    let status = Command::new(&temp_path)
        .args(&args[1..])
        .status();

    let _ = fs::remove_file(&temp_path);

    match status {
        Ok(s) => std::process::exit(s.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("❌ [loader] Échec exécution : {}", e);
            std::process::exit(1);
        }
    }
}

// ===== ARGUMENTS =====

fn arg_val(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

// ===== FICHIER CHIFFRÉ =====

fn find_encrypted_binary(id: &str) -> PathBuf {
    let candidates = vec![
        PathBuf::from(format!("{}_encrypted.benc", id)),
        PathBuf::from(format!("target/release/{}_encrypted.benc", id)),
        PathBuf::from(format!("data/binaires/{}_encrypted.benc", id)),
        PathBuf::from(format!("../data/binaires/{}_encrypted.benc", id)),
    ];

    for path in &candidates {
        if path.exists() {
            return path.clone();
        }
    }

    let exe_dir = env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));
    exe_dir.join(format!("{}_encrypted.benc", id))
}

// ===== CLÉ OWNER =====

/// Charge la clé privée Ed25519 owner (32 bytes seed, 64 hex).
/// Sources : env BORB_OWNER_SK, puis fichier BORB_OWNER_SK_FILE.
fn charger_cle_owner() -> Result<SigningKey, String> {
    let sk_hex = if let Ok(v) = env::var("BORB_OWNER_SK") {
        v.trim().to_string()
    } else if let Ok(f) = env::var("BORB_OWNER_SK_FILE") {
        fs::read_to_string(&f)
            .map_err(|e| format!("Lecture {} : {}", f, e))?
            .trim()
            .to_string()
    } else {
        return Err("BORB_OWNER_SK ou BORB_OWNER_SK_FILE requis".to_string());
    };

    if sk_hex.len() != 64 {
        return Err(format!("Clé owner invalide : {} chars, 64 hex requis", sk_hex.len()));
    }
    let bytes = hex::decode(&sk_hex).map_err(|e| format!("Hex invalide : {}", e))?;
    if bytes.len() != 32 {
        return Err("Clé owner doit faire 32 bytes".to_string());
    }
    let mut seed = [0u8; 32];
    seed.copy_from_slice(&bytes);
    Ok(SigningKey::from_bytes(&seed))
}

// ===== REQUÊTE UQ =====

/// Construit le message canonique : UQ_BIN_V1|{binaire_id}|{uq}|{ts}
fn message_signature(binaire_id: &str, uq: &str, ts: u64) -> String {
    format!("UQ_BIN_V1|{}|{}|{}", binaire_id, uq, ts)
}

/// Demande la clé AES-256 à UQ Platform.
/// POST {uq_url}/api/binaire/decrypt
fn demander_cle_uq(
    uq_url: &str,
    binaire_id: &str,
    uq: &str,
    sk: &SigningKey,
) -> Result<String, String> {
    let ts = now_ts();
    let msg = message_signature(binaire_id, uq, ts);
    let signature = sk.sign(msg.as_bytes());
    let sig_hex = hex::encode(signature.to_bytes());

    let body = serde_json::json!({
        "binaire_id": binaire_id,
        "uq_owner": uq,
        "ts": ts,
        "signature": sig_hex,
    });

    let url = format!("{}/api/binaire/decrypt", uq_url.trim_end_matches('/'));
    eprintln!("📡 [loader] POST {}", url);

    let resp = ureq::post(&url)
        .set("Content-Type", "application/json")
        .timeout(Duration::from_secs(15))
        .send_string(&body.to_string())
        .map_err(|e| format!("HTTP erreur : {}", e))?;

    let status = resp.status();
    let text = resp.into_string().map_err(|e| format!("Lecture réponse : {}", e))?;

    if status != 200 {
        return Err(format!("UQ a refusé (HTTP {}): {}", status, text));
    }

    let json: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| format!("JSON invalide : {}", e))?;

    if json.get("status").and_then(|v| v.as_str()) != Some("success") {
        return Err(format!("UQ refus : {}", text));
    }

    json.get("cle")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| "Réponse UQ sans clé".to_string())
}

// ===== DÉCHIFFREMENT AES-256-GCM =====

fn dechiffrer(data: &[u8], cle_hex: &str) -> Result<Vec<u8>, String> {
    if data.len() < MAGIC.len() + NONCE_LEN + 16 {
        return Err("Fichier chiffré trop court".to_string());
    }
    if &data[..8] != MAGIC {
        return Err("Magic invalide — pas un fichier BORBENC1".to_string());
    }

    let key_bytes = parser_cle(cle_hex)?;
    let nonce = Nonce::from_slice(&data[8..8 + NONCE_LEN]);
    let ciphertext = &data[8 + NONCE_LEN..];

    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key_bytes));
    cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| "Déchiffrement échoué — clé incorrecte ou données corrompues".to_string())
}

fn parser_cle(cle_hex: &str) -> Result<[u8; 32], String> {
    if cle_hex.len() != 64 {
        return Err(format!("Clé invalide : {} chars, 64 hex requis", cle_hex.len()));
    }
    let bytes = hex::decode(cle_hex).map_err(|e| format!("Clé hex invalide : {}", e))?;
    if bytes.len() != 32 {
        return Err("Clé doit faire 32 bytes".to_string());
    }
    let mut key = [0u8; 32];
    key.copy_from_slice(&bytes);
    Ok(key)
}

// ===== UTILITAIRES =====

fn now_ts() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
