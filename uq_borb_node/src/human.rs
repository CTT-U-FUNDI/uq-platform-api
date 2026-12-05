// ====================
// 🧩 DÉFI HUMAIN — SCÈNE NUMÉROTÉE (anti-robot)
// ====================
//
// Portage du défi visuel de la plateforme UQ, adapté au nœud BORB :
// 5 objets portent des numéros uniques (10-99). Le client les affiche en
// mouvement pendant ~2 s (numéros permutés + lumières), puis l'utilisateur
// lit le numéro de l'objet ciblé et le soumet.
//
// Le serveur reste l'autorité : il connaît la correspondance et valide.
// Une vérification réussie émet un « pass » (X-Human-Pass) à durée de vie
// limitée, exigé par les endpoints de création (/compte/ouvrir, /ordres).
//
// ====================

use rand::seq::SliceRandom;
use rand::Rng;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

const TTL_DEFI_SECS: i64 = 300; // 5 min pour résoudre le défi
const TENTATIVES_MAX: i32 = 3;
const DUREE_MIN_SECS: i64 = 2; // anti-TropRapide : la scène dure ~2 s
const TTL_PASS_SECS: i64 = 3600; // pass valable 1 h (session wallet)
const NB_OBJETS: usize = 5;
const NB_COULEURS: u8 = 7; // palette partagée avec le client

struct Defi {
    numeros: Vec<u16>,
    couleurs: Vec<u8>, // index dans la palette (doublons possibles)
    genre: String,     // "numero" | "couleur" | "compte_couleur" | "compte_pair"
    question: u64,     // paramètre de la question (numéro ou couleur)
    attendu: u64,      // réponse correcte (numéro, index couleur ou compte)
    expire_at: i64,
    tentatives: i32,
    consomme: bool,
    debut_at: i64,
}

fn maintenant() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn defis() -> &'static Mutex<HashMap<String, Defi>> {
    static D: OnceLock<Mutex<HashMap<String, Defi>>> = OnceLock::new();
    D.get_or_init(|| Mutex::new(HashMap::new()))
}

fn passes() -> &'static Mutex<HashMap<String, i64>> {
    static P: OnceLock<Mutex<HashMap<String, i64>>> = OnceLock::new();
    P.get_or_init(|| Mutex::new(HashMap::new()))
}

fn jeton_aleatoire() -> String {
    let mut rng = rand::thread_rng();
    let bytes: [u8; 12] = rng.gen();
    hex::encode(bytes)
}

fn purger_expires() {
    let maintenant = maintenant();
    if let Ok(mut d) = defis().lock() {
        d.retain(|_, v| !v.consomme && v.expire_at > maintenant);
    }
    if let Ok(mut p) = passes().lock() {
        p.retain(|_, &mut expire| expire > maintenant);
    }
}

/// POST /human/begin {"v":2} → défi scène multi-types.
/// Sans "v":2 → ancien format (genre "numero" seul) pour compat wallet legacy.
pub fn begin(v2: bool) -> Value {
    purger_expires();
    let mut rng = rand::thread_rng();
    // 5 numéros distincts entre 10 et 99
    let mut numeros: Vec<u16> = (10..=99).collect();
    numeros.shuffle(&mut rng);
    numeros.truncate(NB_OBJETS);
    // Couleurs aléatoires (doublons possibles → les défis de comptage
    // ont un sens ; chaque objet = couleur[i] + numeros[i]).
    let couleurs: Vec<u8> = (0..NB_OBJETS).map(|_| rng.gen_range(0..NB_COULEURS)).collect();

    // Genre : v2 tire parmi 4 défis ; legacy reste sur "numero".
    let genres: [&str; 4] = ["numero", "couleur", "compte_couleur", "compte_pair"];
    let genre = if v2 {
        genres[rng.gen_range(0..genres.len())]
    } else {
        "numero"
    };

    let (question, attendu, cible_idx) = match genre {
        // « Quel objet porte le numéro X ? » → clic objet, réponse = numéro
        "numero" => {
            let idx = rng.gen_range(0..NB_OBJETS);
            (numeros[idx] as u64, numeros[idx] as u64, idx)
        }
        // « De quelle couleur est l'objet n° X ? » → réponse = index couleur
        "couleur" => {
            let idx = rng.gen_range(0..NB_OBJETS);
            (numeros[idx] as u64, couleurs[idx] as u64, idx)
        }
        // « Combien d'objets sont de la couleur C ? » → réponse = compte
        "compte_couleur" => {
            let c = couleurs[rng.gen_range(0..NB_OBJETS)] as u64;
            let n = couleurs.iter().filter(|&&x| x as u64 == c).count() as u64;
            (c, n, 0)
        }
        // « Combien d'objets ont un numéro pair ? » → réponse = compte
        _ => {
            let n = numeros.iter().filter(|&&x| x % 2 == 0).count() as u64;
            (0, n, 0)
        }
    };

    let jeton = format!("human-{}", jeton_aleatoire());
    let expire_at = maintenant() + TTL_DEFI_SECS;
    if let Ok(mut d) = defis().lock() {
        d.insert(
            jeton.clone(),
            Defi {
                numeros: numeros.clone(),
                couleurs: couleurs.clone(),
                genre: genre.to_string(),
                question,
                attendu,
                expire_at,
                tentatives: 0,
                consomme: false,
                debut_at: maintenant(),
            },
        );
    }
    json!({
        "status": "success",
        "jeton": jeton,
        "mode": "scene",
        "type": genre,
        "objets": numeros,
        "couleurs": couleurs,
        "question": question,
        "cible_idx": cible_idx,
        "expire_at": expire_at,
    })
}

/// POST /human/verify {jeton, choix} → vérifie le numéro lu.
/// Succès → émet un pass (header X-Human-Pass des routes protégées).
pub fn verify(jeton: &str, choix: Option<u64>) -> Value {
    purger_expires();
    let mut garde = match defis().lock() {
        Ok(g) => g,
        Err(_) => {
            return json!({"status":"error","verification_reussie":false,"raison":"indisponible"})
        }
    };
    let Some(defi) = garde.get_mut(jeton) else {
        return json!({"status":"error","verification_reussie":false,"raison":"expire",
            "message":"Défi introuvable ou expiré — recommence."});
    };
    if defi.consomme || defi.expire_at <= maintenant() {
        return json!({"status":"error","verification_reussie":false,"raison":"expire",
            "message":"Défi expiré — recommence."});
    }
    if defi.tentatives >= TENTATIVES_MAX {
        defi.consomme = true;
        return json!({"status":"error","verification_reussie":false,"raison":"limite",
            "message":"Trop de tentatives — nouveau défi requis."});
    }
    if choix != Some(defi.attendu) {
        defi.tentatives += 1;
        if defi.tentatives >= TENTATIVES_MAX {
            defi.consomme = true;
            return json!({"status":"error","verification_reussie":false,"raison":"limite",
                "message":"Trop de tentatives — nouveau défi requis."});
        }
        return json!({"status":"error","verification_reussie":false,"raison":"choix",
            "message":"Mauvais numéro — réessaie."});
    }
    if maintenant() - defi.debut_at < DUREE_MIN_SECS {
        return json!({"status":"error","verification_reussie":false,"raison":"trop_rapide",
            "message":"Réponse trop rapide — observe la scène."});
    }
    defi.consomme = true;
    let passe = format!("pass-{}", jeton_aleatoire());
    if let Ok(mut p) = passes().lock() {
        p.insert(passe.clone(), maintenant() + TTL_PASS_SECS);
    }
    drop(garde);
    json!({
        "status": "success",
        "verification_reussie": true,
        "pass": passe,
        "expire_at": maintenant() + TTL_PASS_SECS,
    })
}

/// Vrai si la requête porte un pass humain valide (header X-Human-Pass).
pub fn pass_ok(req: &tiny_http::Request) -> bool {
    let token = req.headers().iter().find_map(|h| {
        if h.field.equiv("X-Human-Pass") {
            Some(h.value.as_str().to_string())
        } else {
            None
        }
    });
    let Some(token) = token else { return false };
    let maintenant = maintenant();
    if let Ok(p) = passes().lock() {
        match p.get(&token) {
            Some(&expire) if expire > maintenant => true,
            _ => false,
        }
    } else {
        false
    }
}
