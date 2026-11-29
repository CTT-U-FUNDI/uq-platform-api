// ============================================================
// 💾 BACKUP SYNC — data/users/*.db → repo GitHub PRIVÉ (chiffré)
// ============================================================
//
// Le disque Render free est éphémère : chaque deploy efface les DB
// utilisateurs (identité, KYC, PIN, wallets fiat, messages, sessions).
// Ce module les sauvegarde CHIFFRÉES vers un repo GitHub privé et les
// restaure au boot — même pattern éprouvé que borb state_sync.
//
// CHIFFREMENT : AES-256-GCM (ring). La clé vient de UQ_BACKUP_KEY
// (64 caractères hex = 32 octets). Sans clé → module inactif.
// Le repo ne contient QUE du ciphertext : même une fuite du token
// GitHub ne expose pas les clés privées des comptes.
//
// Variables d'environnement :
//   UQ_BACKUP_REPO   "owner/repo" du repo privé  (ex. eliezernsarhaza-cpu/uq-users-backup)
//   GITHUB_TOKEN     token avec scope `repo` (secret — jamais loggé)
//   UQ_BACKUP_KEY    clé AES-256 en hex (64 chars) — OBLIGATOIRE sinon inactif
//   UQ_BACKUP_SECS   intervalle de la boucle    (défaut : 300 s)
//   UQ_BACKUP_DIR    dossier des DB users        (défaut : data/users)
//   UQ_BACKUP_SYNC   "0" pour désactiver
//
// Restauration : au boot, on ne restaure QUE les fichiers absents en
// local — une machine de dev avec des DB locales n'est jamais écrasée.
// ============================================================

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use base64::Engine;
use ring::aead;

const API: &str = "https://api.github.com";
/// Taille max d'un fichier via Contents API (1 MiB par requête).
const TAILLE_MAX: usize = 900_000;

// ---------- Configuration ----------

fn env(nom: &str) -> Option<String> {
    std::env::var(nom).ok().filter(|s| !s.is_empty())
}

fn dossier_users() -> PathBuf {
    env("UQ_BACKUP_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("data/users"))
}

fn actif() -> bool {
    if env("UQ_BACKUP_SYNC").as_deref() == Some("0") {
        return false;
    }
    env("UQ_BACKUP_REPO").is_some() && env("GITHUB_TOKEN").is_some() && cle_aes().is_some()
}

/// Clé AES-256 depuis UQ_BACKUP_KEY (hex 64 chars).
fn cle_aes() -> Option<[u8; 32]> {
    let hex_str = env("UQ_BACKUP_KEY")?;
    let bytes = hex::decode(hex_str).ok()?;
    <[u8; 32]>::try_from(bytes.as_slice()).ok()
}

// ---------- Chiffrement AES-256-GCM ----------

/// Chiffre `data` → nonce(12) || ciphertext||tag.
fn chiffrer(data: &[u8]) -> Result<Vec<u8>, String> {
    let cle = cle_aes().ok_or("UQ_BACKUP_KEY absente")?;
    let key = aead::LessSafeKey::new(
        aead::UnboundKey::new(&aead::AES_256_GCM, &cle).map_err(|e| e.to_string())?,
    );
    let mut nonce_bytes = [0u8; 12];
    use rand::RngCore;
    rand::rngs::OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = aead::Nonce::assume_unique_for_key(nonce_bytes);
    let mut out = data.to_vec();
    key.seal_in_place_append_tag(nonce, aead::Aad::empty(), &mut out)
        .map_err(|_| "CHIFFREMENT_ECHEC".to_string())?;
    let mut res = nonce_bytes.to_vec();
    res.extend_from_slice(&out);
    Ok(res)
}

/// Déchiffre nonce(12) || ciphertext||tag → data clair.
fn dechiffrer(data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() < 12 + 16 {
        return Err("CIPHERTEXT_TROP_COURT".to_string());
    }
    let cle = cle_aes().ok_or("UQ_BACKUP_KEY absente")?;
    let key = aead::LessSafeKey::new(
        aead::UnboundKey::new(&aead::AES_256_GCM, &cle).map_err(|e| e.to_string())?,
    );
    let mut nonce_bytes = [0u8; 12];
    nonce_bytes.copy_from_slice(&data[..12]);
    let nonce = aead::Nonce::assume_unique_for_key(nonce_bytes);
    let mut buf = data[12..].to_vec();
    let clair = key
        .open_in_place(nonce, aead::Aad::empty(), &mut buf)
        .map_err(|_| "DECHIFFREMENT_ECHEC (mauvaise clé ?)".to_string())?;
    Ok(clair.to_vec())
}

// ---------- GitHub Contents API (via curl, comme state_sync) ----------

fn curl(args: &[&str], out: &Path) -> i32 {
    let statut = Command::new("curl")
        .args(args)
        .arg("-s")
        .arg("-m")
        .arg("20")
        .arg("-o")
        .arg(out)
        .arg("-w")
        .arg("%{http_code}")
        .output();
    match statut {
        Ok(o) => String::from_utf8_lossy(&o.stdout)
            .trim()
            .parse::<i32>()
            .unwrap_or(0),
        Err(_) => 0,
    }
}

fn github_get(repo: &str, token: &str, chemin: &str, brut: bool, out: &Path) -> i32 {
    let url = format!("{API}/repos/{repo}/contents/{chemin}");
    let accept = if brut {
        "application/vnd.github.raw"
    } else {
        "application/vnd.github+json"
    };
    curl(
        &[
            "-H",
            &format!("Authorization: Bearer {token}"),
            "-H",
            &format!("Accept: {accept}"),
            "-H",
            "User-Agent: uq-backup-sync",
            &url,
        ],
        out,
    )
}

/// Écrit un fichier dans le repo. `sha` = sha du fichier existant (None = création).
fn github_put(
    repo: &str,
    token: &str,
    chemin: &str,
    contenu: &[u8],
    message: &str,
    sha: Option<&str>,
) -> bool {
    let b64 = base64::engine::general_purpose::STANDARD.encode(contenu);
    let mut corps = serde_json::json!({
        "message": message,
        "content": b64,
    });
    if let Some(s) = sha {
        corps["sha"] = serde_json::Value::String(s.to_string());
    }
    let tmp = std::env::temp_dir().join("uq_backup_put.json");
    if std::fs::write(&tmp, corps.to_string()).is_err() {
        return false;
    }
    let url = format!("{API}/repos/{repo}/contents/{chemin}");
    let code = curl(
        &[
            "-X",
            "PUT",
            "-H",
            &format!("Authorization: Bearer {token}"),
            "-H",
            "Content-Type: application/json",
            "-H",
            "User-Agent: uq-backup-sync",
            "-d",
            &format!("@{}", tmp.display()),
            &url,
        ],
        &tmp,
    );
    code == 200 || code == 201
}

// ---------- Restauration au boot ----------

/// Liste les fichiers `users/` du repo et restaure ceux absents en local.
/// Retourne le nombre de DB restaurées.
pub fn restaurer() -> usize {
    if !actif() {
        return 0;
    }
    let repo = env("UQ_BACKUP_REPO").unwrap();
    let token = env("GITHUB_TOKEN").unwrap();
    let dossier = dossier_users();
    let tmp = std::env::temp_dir().join("uq_backup_list.json");

    // Liste le dossier users/ du repo
    if github_get(&repo, &token, "users", false, &tmp) != 200 {
        eprintln!("[BACKUP-SYNC] repo inaccessible ou dossier users/ absent");
        return 0;
    }
    let Some(liste) = std::fs::read(&tmp)
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
    else {
        return 0;
    };
    let Some(items) = liste.as_array() else {
        return 0;
    };

    let mut restaures = 0usize;
    for item in items {
        let nom = item
            .get("name")
            .and_then(|n| n.as_str())
            .unwrap_or("")
            .to_string();
        if !nom.ends_with(".db.enc") {
            continue;
        }
        let db_nom = nom.trim_end_matches(".enc").to_string();
        let local = dossier.join(&db_nom);
        // Ne JAMAIS écraser une DB locale existante (machine de dev).
        if local.exists() {
            continue;
        }
        let chemin_repo = format!("users/{}", nom);
        let tmp_db = std::env::temp_dir().join(format!("uq_backup_dl_{}", db_nom));
        if github_get(&repo, &token, &chemin_repo, true, &tmp_db) != 200 {
            continue;
        }
        let Ok(chiffre) = std::fs::read(&tmp_db) else {
            continue;
        };
        let Ok(clair) = dechiffrer(&chiffre) else {
            eprintln!("[BACKUP-SYNC] {} : déchiffrement échoué", db_nom);
            continue;
        };
        if std::fs::create_dir_all(&dossier).is_err() {
            continue;
        }
        if std::fs::write(&local, &clair).is_ok() {
            restaures += 1;
            eprintln!("[BACKUP-SYNC] restauré {}", db_nom);
        }
        let _ = std::fs::remove_file(&tmp_db);
    }
    if restaures > 0 {
        eprintln!("[BACKUP-SYNC] {} DB utilisateur(s) restaurée(s)", restaures);
    }
    restaures
}

// ---------- Boucle de sauvegarde ----------

/// Sauvegarde tous les data/users/*.db vers le repo (chiffrés).
/// Retourne le nombre de fichiers poussés.
fn sauvegarder() -> usize {
    let repo = match env("UQ_BACKUP_REPO") {
        Some(r) => r,
        None => return 0,
    };
    let token = match env("GITHUB_TOKEN") {
        Some(t) => t,
        None => return 0,
    };
    if cle_aes().is_none() {
        return 0;
    }
    let dossier = dossier_users();
    let Ok(entries) = std::fs::read_dir(&dossier) else {
        return 0;
    };
    let tmp = std::env::temp_dir().join("uq_backup_sha.json");
    let mut pousses = 0usize;

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().map(|x| x == "db").unwrap_or(false) == false {
            continue;
        }
        let Some(nom) = path.file_name().map(|n| n.to_string_lossy().to_string()) else {
            continue;
        };
        let Ok(data) = std::fs::read(&path) else {
            continue;
        };
        if data.len() > TAILLE_MAX {
            eprintln!("[BACKUP-SYNC] {} trop gros ({} o), ignoré", nom, data.len());
            continue;
        }
        let Ok(chiffre) = chiffrer(&data) else {
            continue;
        };
        let chemin_repo = format!("users/{}.enc", nom);
        // SHA du fichier existant (requis par l'API pour écraser).
        let sha = if github_get(&repo, &token, &chemin_repo, false, &tmp) == 200 {
            std::fs::read(&tmp)
                .ok()
                .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
                .and_then(|v| v.get("sha").and_then(|s| s.as_str()).map(|s| s.to_string()))
        } else {
            None
        };
        if github_put(
            &repo,
            &token,
            &chemin_repo,
            &chiffre,
            &format!("backup {}", chrono::Utc::now().format("%Y-%m-%d %H:%M:%S")),
            sha.as_deref(),
        ) {
            pousses += 1;
        }
    }
    pousses
}

/// Démarre la boucle : restauration immédiate puis sauvegarde périodique.
/// À appeler tôt dans main(), AVANT tout accès à data/users/.
pub fn demarrer() {
    if !actif() {
        eprintln!("[BACKUP-SYNC] inactif (UQ_BACKUP_REPO/GITHUB_TOKEN/UQ_BACKUP_KEY requis)");
        return;
    }
    // Restauration synchrone au boot — indispensable avant le bootstrap.
    restaurer();

    let intervalle = env("UQ_BACKUP_SECS")
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(300)
        .max(30);
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(intervalle));
        loop {
            tick.tick().await;
            // Sauvegarde synchrone dans un thread : curl est bloquant.
            let n = tokio::task::spawn_blocking(sauvegarder)
                .await
                .unwrap_or(0);
            if n > 0 {
                eprintln!("[BACKUP-SYNC] {} DB utilisateur(s) sauvegardée(s)", n);
            }
        }
    });
    eprintln!("[BACKUP-SYNC] actif — intervalle {}s", intervalle);
}
