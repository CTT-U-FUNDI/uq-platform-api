//! Outil de chiffrement AES-256-GCM pour les binaires BORB.
//! Usage :
//!   borb_encrypt --gen-cle                     → génère une clé AES-256
//!   borb_encrypt <input.exe> <output.benc> [cle_hex]
//!   borb_encrypt --info <output.benc>
//!   borb_encrypt --dechiffrer <input.benc> <output.exe> <cle_hex>  (test local)
//!
//! Format du fichier .benc :
//!   [magic "BORBENC1" : 8 octets][nonce : 12 octets][ciphertext+tag]

use aes_gcm::aead::{Aead, KeyInit, OsRng};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use rand::RngCore;
use std::env;
use std::fs;
use std::path::Path;

const MAGIC: &[u8; 8] = b"BORBENC1";
const NONCE_LEN: usize = 12;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage:");
        eprintln!("  borb_encrypt --gen-cle");
        eprintln!("  borb_encrypt <input.exe> <output.benc> [cle_hex]");
        eprintln!("  borb_encrypt --info <fichier.benc>");
        eprintln!("  borb_encrypt --dechiffrer <input.benc> <output.exe> <cle_hex>");
        std::process::exit(1);
    }

    match args[1].as_str() {
        "--gen-cle" => {
            let cle = generer_cle();
            println!("{}", cle);
            eprintln!("→ Stocker cette clé dans UQ via POST /api/binaire/definir {{\"id\":\"borb_node\",\"nom\":\"Nœud BORB\",\"cle\":\"{}\"}}", cle);
        }
        "--info" => {
            if args.len() < 3 {
                eprintln!("Usage: borb_encrypt --info <fichier.benc>");
                std::process::exit(1);
            }
            info(&args[2]);
        }
        "--dechiffrer" => {
            if args.len() < 5 {
                eprintln!("Usage: borb_encrypt --dechiffrer <input.benc> <output.exe> <cle_hex>");
                std::process::exit(1);
            }
            match dechiffrer_fichier(&args[2], &args[3], &args[4]) {
                Ok(()) => println!("✅ Déchiffré : {} → {}", args[2], args[3]),
                Err(e) => {
                    eprintln!("❌ {}", e);
                    std::process::exit(1);
                }
            }
        }
        input_path => {
            if args.len() < 3 {
                eprintln!("Usage: borb_encrypt <input.exe> <output.benc> [cle_hex]");
                std::process::exit(1);
            }
            let output_path = &args[2];
            let (cle, generee) = if args.len() > 3 {
                (args[3].clone(), false)
            } else {
                let k = generer_cle();
                eprintln!("🔑 Clé générée : {}", k);
                (k, true)
            };

            match chiffrer(input_path, output_path, &cle) {
                Ok(()) => {
                    println!("✅ Chiffré : {} → {}", input_path, output_path);
                    if generee {
                        println!("⚠️  CLÉ À ENREGISTRER DANS UQ : {}", cle);
                    }
                }
                Err(e) => {
                    eprintln!("❌ {}", e);
                    std::process::exit(1);
                }
            }
        }
    }
}

/// Génère 32 bytes aléatoires → 64 hex chars (AES-256).
fn generer_cle() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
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

fn chiffrer(input: &str, output: &str, cle_hex: &str) -> Result<(), String> {
    let data = fs::read(input).map_err(|e| format!("Lecture {} : {}", input, e))?;
    let key_bytes = parser_cle(cle_hex)?;

    // Nonce aléatoire 12 bytes
    let mut nonce_bytes = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key_bytes));
    let ciphertext = cipher
        .encrypt(nonce, data.as_ref())
        .map_err(|e| format!("Chiffrement échoué : {:?}", e))?;

    // Format : magic + nonce + ciphertext(tag inclus à la fin par GCM)
    let mut out = Vec::with_capacity(MAGIC.len() + NONCE_LEN + ciphertext.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);

    fs::write(output, &out).map_err(|e| format!("Écriture {} : {}", output, e))?;
    Ok(())
}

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

fn dechiffrer_fichier(input: &str, output: &str, cle_hex: &str) -> Result<(), String> {
    let data = fs::read(input).map_err(|e| format!("Lecture {} : {}", input, e))?;
    let plain = dechiffrer(&data, cle_hex)?;
    fs::write(output, &plain).map_err(|e| format!("Écriture {} : {}", output, e))?;
    Ok(())
}

fn info(path: &str) {
    let p = Path::new(path);
    match fs::metadata(p) {
        Ok(m) => {
            println!("Fichier : {}", path);
            println!("Taille : {} octets", m.len());
            if let Ok(data) = fs::read(p) {
                if data.len() >= 8 {
                    if &data[..8] == MAGIC {
                        println!("Format : BORBENC1 (AES-256-GCM) ✅");
                        println!("Contenu chiffré : {} octets (inclut nonce 12 + tag 16)",
                                 data.len() - 8 - NONCE_LEN);
                    } else {
                        println!("Format : non reconnu (magic = {:?})", &data[..8]);
                    }
                }
            }
        }
        Err(e) => eprintln!("Erreur : {}", e),
    }
}
