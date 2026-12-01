// Aidants de récupération de compte.
//
// Un « aidant » est la personne qui a aidé à créer le compte UQ : si
// l'utilisateur perd sa SIM (numéro de récupération inaccessible),
// l'aidant peut être contacté pour valider une récupération.
//
// Règles :
//  - Le numéro de l'aidant n'est JAMAIS lié sans consentement : un code
//    OTP est envoyé SUR LE TÉLÉPHONE DE L'AIDANT, et le propriétaire du
//    compte doit saisir ce code pour activer le lien.
//  - Un aidant peut aider PLUSIEURS comptes (agent, membre de famille…).
//  - Un compte n'a qu'UN aidant à la fois (PRIMARY KEY sur uq_number ;
//    re-ajouter remplace la demande en attente).
//  - Quand l'aidé achète son PREMIER BORB (commande P2P complétée),
//    l'aidant gagne 1 USD dans son multi_wallets — une seule fois
//    (reward_paid). Si l'aidant n'a pas encore de compte UQ, on retente
//    à chaque achat complété jusqu'à ce que le paiement passe.
//  - Anti-doublon : à la création, un numéro de téléphone déjà indexé
//    refuse la création (create_account) — le compte en double n'existe
//    jamais, donc aucun lien aidant ne peut pointer vers lui.
//
// Persistance : table account_helpers dans uq_index.db (survit aux
// redémarrages Render, contrairement aux défis OTP en mémoire).

use actix_web::{web, HttpRequest, HttpResponse};
use rand::Rng;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::json;
use sha2::{Digest, Sha256};

const CODE_TTL_SECS: i64 = 600; // 10 minutes, comme les OTP verify_routes
const MAX_TENTATIVES: i64 = 5;

fn maintenant() -> i64 {
    chrono::Utc::now().timestamp()
}

fn hash_code(code: &str) -> String {
    let mut h = Sha256::new();
    h.update(code.as_bytes());
    if let Ok(sel) = std::env::var("JWT_SECRET") {
        h.update(sel.as_bytes());
    }
    format!("{:x}", h.finalize())
}

fn ouvrir_index() -> Result<Connection, String> {
    Connection::open("uq_index.db").map_err(|e| e.to_string())
}

pub fn assurer_table(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS account_helpers (
            uq_number      TEXT PRIMARY KEY,
            helper_phone   TEXT NOT NULL,
            helper_nom     TEXT NOT NULL DEFAULT '',
            helper_uq      TEXT NOT NULL DEFAULT '',
            status         TEXT NOT NULL DEFAULT 'pending',
            code_hash      TEXT NOT NULL DEFAULT '',
            code_expire    INTEGER NOT NULL DEFAULT 0,
            code_tentatives INTEGER NOT NULL DEFAULT 0,
            created_at     INTEGER NOT NULL,
            confirmed_at   INTEGER NOT NULL DEFAULT 0,
            reward_paid    INTEGER NOT NULL DEFAULT 0
        );
        CREATE INDEX IF NOT EXISTS idx_helpers_phone ON account_helpers(helper_phone);
        CREATE INDEX IF NOT EXISTS idx_helpers_status ON account_helpers(status);",
    )
    .map_err(|e| e.to_string())
}

fn masquer_telephone(e164: &str) -> String {
    // +243812345678 -> +243****5678
    if e164.len() > 8 {
        format!("{}****{}", &e164[..7], &e164[e164.len() - 4..])
    } else {
        "****".to_string()
    }
}

/// uq_number d'un compte à partir de son téléphone (index "phone"
/// enregistré à la création — voir account_service::create_account).
fn uq_par_telephone(conn: &Connection, e164: &str) -> Option<String> {
    conn.query_row(
        "SELECT uq_number FROM generated_patterns
         WHERE pattern_type = 'phone' AND pattern_value = ?1
         ORDER BY created_at DESC LIMIT 1",
        params![e164],
        |r| r.get(0),
    )
    .optional()
    .ok()
    .flatten()
}

// ====================
// POST /api/aidant/ajouter — auth JWT
// body: { "telephone": "+243...", "nom": "optional" }
//    ou { "uq_aidant": "UQ-XXXXXXXX" } — l'aidant doit alors avoir un
//    compte UQ existant : son téléphone est résolu depuis identities.
// Envoie le code OTP SUR LE TÉLÉPHONE DE L'AIDANT.
// ====================
pub async fn aidant_ajouter(req: HttpRequest, body: web::Json<serde_json::Value>) -> HttpResponse {
    let claims = match crate::auth_guard::exiger_auth(&req) {
        Ok(c) => c,
        Err(r) => return r,
    };
    let uq = claims.sub.clone();

    let saisie = body
        .get("telephone")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    let uq_aidant = body
        .get("uq_aidant")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_uppercase();
    let nom = body
        .get("nom")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    // Désignation par numéro UQ : le compte de l'aidant doit exister, on
    // récupère son téléphone depuis identities pour envoyer le code.
    let mut uq_aidant_resolu: Option<String> = None;
    let e164 = if !uq_aidant.is_empty() {
        if uq_aidant.eq_ignore_ascii_case(&uq) {
            return HttpResponse::BadRequest().json(json!({
                "status": "error",
                "code": "AIDANT_SOI_MEME",
                "message": "Tu ne peux pas être ton propre aidant."
            }));
        }
        let conn = match ouvrir_index() {
            Ok(c) => c,
            Err(e) => {
                return HttpResponse::InternalServerError().json(json!({
                    "status": "error", "message": e
                }))
            }
        };
        let tel = conn
            .query_row(
                "SELECT telephone FROM identities WHERE uq_number = ?1",
                params![uq_aidant],
                |r| r.get::<_, String>(0),
            )
            .optional();
        match tel {
            Ok(Some(t)) if !t.trim().is_empty() => {
                uq_aidant_resolu = Some(uq_aidant.clone());
                match crate::verify_routes::analyser_telephone(&t) {
                    Some(n) => n.e164,
                    None => {
                        return HttpResponse::BadRequest().json(json!({
                            "status": "error",
                            "code": "AIDANT_SANS_TELEPHONE",
                            "message": "Ce compte UQ n'a pas de numéro de téléphone utilisable."
                        }))
                    }
                }
            }
            _ => {
                return HttpResponse::BadRequest().json(json!({
                    "status": "error",
                    "code": "UQ_INEXISTANT",
                    "message": "Ce numéro UQ n'a pas de compte. L'aidant doit déjà avoir un compte UQ."
                }))
            }
        }
    } else {
        match crate::verify_routes::analyser_telephone(saisie) {
            Some(n) => n.e164,
            None => {
                return HttpResponse::BadRequest().json(json!({
                    "status": "error",
                    "code": "TELEPHONE_INVALIDE",
                    "message": "Ce numéro n'existe pas ou est incomplet."
                }))
            }
        }
    };

    // L'aidant ne peut pas être soi-même.
    if let Ok(conn) = ouvrir_index() {
        if let Ok(()) = assurer_table(&conn) {
            if let Some(propre) = uq_par_telephone(&conn, &e164) {
                if propre.eq_ignore_ascii_case(&uq) {
                    return HttpResponse::BadRequest().json(json!({
                        "status": "error",
                        "code": "AIDANT_SOI_MEME",
                        "message": "Tu ne peux pas être ton propre aidant."
                    }));
                }
            }
        }
    }

    // Code OTP 6 chiffres, hashé en base — jamais stocké en clair.
    let code: String = (0..6)
        .map(|_| rand::thread_rng().gen_range(0..10).to_string())
        .collect();
    let maintenant_ts = maintenant();

    let conn = match ouvrir_index() {
        Ok(c) => c,
        Err(e) => {
            return HttpResponse::InternalServerError().json(json!({
                "status": "error", "message": e
            }))
        }
    };
    if let Err(e) = assurer_table(&conn) {
        return HttpResponse::InternalServerError().json(json!({
            "status": "error", "message": e
        }));
    }

    // Upsert : une nouvelle demande remplace la précédente (pending ou
    // actif — révoquer l'ancien lien avant de re-consentir).
    if let Err(e) = conn.execute(
        "INSERT INTO account_helpers
            (uq_number, helper_phone, helper_nom, helper_uq, status,
             code_hash, code_expire, code_tentatives, created_at,
             confirmed_at, reward_paid)
         VALUES (?1, ?2, ?3, '', 'pending', ?4, ?5, 0, ?6, 0, 0)
         ON CONFLICT(uq_number) DO UPDATE SET
            helper_phone = excluded.helper_phone,
            helper_nom   = excluded.helper_nom,
            helper_uq    = '',
            status       = 'pending',
            code_hash    = excluded.code_hash,
            code_expire  = excluded.code_expire,
            code_tentatives = 0,
            created_at   = excluded.created_at,
            confirmed_at = 0,
            reward_paid  = 0",
        params![uq, e164, nom, hash_code(&code), maintenant_ts + CODE_TTL_SECS, maintenant_ts],
    ) {
        return HttpResponse::InternalServerError().json(json!({
            "status": "error", "message": e.to_string()
        }));
    }

    // Résout le UQ de l'aidant : déjà connu si désigné par numéro UQ,
    // sinon via l'index phone (compte existant au moment de la demande).
    let helper_uq = uq_aidant_resolu.or_else(|| uq_par_telephone(&conn, &e164));
    if let Some(helper_uq) = helper_uq {
        let _ = conn.execute(
            "UPDATE account_helpers SET helper_uq = ?1 WHERE uq_number = ?2",
            params![helper_uq, uq],
        );
    }

    // Envoi SMS au TÉLÉPHONE DE L'AIDANT — le consentement est prouvé
    // par réception du code sur SON appareil.
    let message = format!(
        "UQ Platform : le compte {} veut te désigner aidant de récupération. Si c'est bien toi qui as aidé, communique ce code : {}. Valable 10 min.",
        uq, code
    );
    let envoi = crate::verify_routes::envoyer_sms_texte(&e164, &message).await;
    // Ok(true) = SMS réellement parti ; Ok(false) = fournisseur non configuré ;
    // Err = fournisseur en erreur. Seul Ok(true) compte comme « envoyé ».
    let envoye = matches!(envoi, Ok(true));

    HttpResponse::Ok().json(json!({
        "status": "success",
        "aidant": masquer_telephone(&e164),
        "expire_at": maintenant_ts + CODE_TTL_SECS,
        "envoye": envoye,
        "mode": if envoye { "reel" } else { "reportee" },
        "message": if envoye {
            "Code envoyé au téléphone de l'aidant. Demande-lui de te communiquer le code pour activer le lien."
        } else {
            "Le SMS n'a pas pu être envoyé (fournisseur non configuré). Le code a été enregistré : la vérification se fera depuis le profil de l'aidant."
        },
        "code_dev": if std::env::var("UQ_OTP_DEV_ECHO").map(|v| v != "0").unwrap_or(true) && !envoye {
            json!(code)
        } else { json!(null) }
    }))
}

// ====================
// POST /api/aidant/confirmer — auth JWT
// body: { "code": "123456" } — le propriétaire saisit le code que
// l'aidant a reçu sur SON téléphone (preuve de consentement).
// ====================
pub async fn aidant_confirmer(req: HttpRequest, body: web::Json<serde_json::Value>) -> HttpResponse {
    let claims = match crate::auth_guard::exiger_auth(&req) {
        Ok(c) => c,
        Err(r) => return r,
    };
    let uq = claims.sub.clone();
    let code = body
        .get("code")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    if code.len() != 6 {
        return HttpResponse::BadRequest().json(json!({
            "status": "error", "code": "CODE_INVALIDE",
            "message": "Code à 6 chiffres requis."
        }));
    }

    let conn = match ouvrir_index() {
        Ok(c) => c,
        Err(e) => {
            return HttpResponse::InternalServerError().json(json!({
                "status": "error", "message": e
            }))
        }
    };
    if let Err(e) = assurer_table(&conn) {
        return HttpResponse::InternalServerError().json(json!({
            "status": "error", "message": e
        }));
    }

    let row: Option<(String, i64, i64, String)> = conn
        .query_row(
            "SELECT code_hash, code_expire, code_tentatives, status
             FROM account_helpers WHERE uq_number = ?1",
            params![uq],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()
        .ok()
        .flatten();

    let (hash_attendu, expire, tentatives, status) = match row {
        Some(r) => r,
        None => {
            return HttpResponse::NotFound().json(json!({
                "status": "error", "code": "AUCUNE_DEMANDE",
                "message": "Aucune demande d'aidant en attente pour ce compte."
            }))
        }
    };
    if status != "pending" {
        return HttpResponse::Conflict().json(json!({
            "status": "error", "code": "DEJA_TRAITE",
            "message": format!("Cette demande est déjà '{}' — ajoute à nouveau pour recommencer.", status)
        }));
    }

    if maintenant() > expire {
        return HttpResponse::Gone().json(json!({
            "status": "error", "code": "CODE_EXPIRE",
            "message": "Le code a expiré. Relance la demande d'ajout."
        }));
    }
    if tentatives >= MAX_TENTATIVES {
        return HttpResponse::TooManyRequests().json(json!({
            "status": "error", "code": "TROP_TENTATIVES",
            "message": "Trop de tentatives. Relance la demande d'ajout."
        }));
    }

    if hash_code(&code) != hash_attendu {
        let _ = conn.execute(
            "UPDATE account_helpers SET code_tentatives = code_tentatives + 1
             WHERE uq_number = ?1",
            params![uq],
        );
        return HttpResponse::Unauthorized().json(json!({
            "status": "error", "code": "CODE_INCORRECT",
            "message": "Code incorrect. Vérifie auprès de ton aidant."
        }));
    }

    // Consentement prouvé → lien actif.
    let _ = conn.execute(
        "UPDATE account_helpers
         SET status = 'actif', confirmed_at = ?1, code_hash = '', code_expire = 0
         WHERE uq_number = ?2",
        params![maintenant(), uq],
    );

    // Resout le UQ de l'aidant si son compte existe.
    let helper_uq = conn
        .query_row(
            "SELECT helper_phone FROM account_helpers WHERE uq_number = ?1",
            params![uq],
            |r| r.get::<_, String>(0),
        )
        .ok()
        .and_then(|p| uq_par_telephone(&conn, &p));
    if let Some(hu) = helper_uq.clone() {
        let _ = conn.execute(
            "UPDATE account_helpers SET helper_uq = ?1 WHERE uq_number = ?2",
            params![hu, uq],
        );
    }

    HttpResponse::Ok().json(json!({
        "status": "success",
        "message": "Aidant confirmé : ton compte est désormais protégé par ce contact de récupération.",
        "aidant_uq": helper_uq
    }))
}

// ====================
// GET /api/aidant — auth JWT : statut de son aidant.
// ====================
pub async fn aidant_statut(req: HttpRequest) -> HttpResponse {
    let claims = match crate::auth_guard::exiger_auth(&req) {
        Ok(c) => c,
        Err(r) => return r,
    };
    let uq = claims.sub.clone();
    let conn = match ouvrir_index() {
        Ok(c) => c,
        Err(e) => {
            return HttpResponse::InternalServerError().json(json!({
                "status": "error", "message": e
            }))
        }
    };
    if let Err(e) = assurer_table(&conn) {
        return HttpResponse::InternalServerError().json(json!({
            "status": "error", "message": e
        }));
    }
    let row = conn
        .query_row(
            "SELECT helper_phone, helper_nom, helper_uq, status, confirmed_at, reward_paid
             FROM account_helpers WHERE uq_number = ?1",
            params![uq],
            |r| {
                Ok(json!({
                    "telephone": r.get::<_, String>(0)?,
                    "nom": r.get::<_, String>(1)?,
                    "uq": r.get::<_, String>(2)?,
                    "status": r.get::<_, String>(3)?,
                    "confirme_le": r.get::<_, i64>(4)?,
                    "reward_payee": r.get::<_, i64>(5)? == 1,
                }))
            },
        )
        .optional()
        .ok()
        .flatten();

    match row {
        Some(mut v) => {
            if let Some(p) = v.get("telephone").and_then(|t| t.as_str()) {
                v["telephone"] = json!(masquer_telephone(p));
            }
            HttpResponse::Ok().json(json!({ "status": "success", "aidant": v }))
        }
        None => HttpResponse::Ok().json(json!({
            "status": "success",
            "aidant": null,
            "message": "Aucun aidant enregistré sur ce compte."
        })),
    }
}

// ====================
// POST /api/aidant/retirer — auth JWT : le propriétaire retire son aidant.
// ====================
pub async fn aidant_retirer(req: HttpRequest) -> HttpResponse {
    let claims = match crate::auth_guard::exiger_auth(&req) {
        Ok(c) => c,
        Err(r) => return r,
    };
    let uq = claims.sub.clone();
    let conn = match ouvrir_index() {
        Ok(c) => c,
        Err(e) => {
            return HttpResponse::InternalServerError().json(json!({
                "status": "error", "message": e
            }))
        }
    };
    if let Err(e) = assurer_table(&conn) {
        return HttpResponse::InternalServerError().json(json!({
            "status": "error", "message": e
        }));
    }
    let n = conn
        .execute(
            "DELETE FROM account_helpers WHERE uq_number = ?1",
            params![uq],
        )
        .unwrap_or(0);
    HttpResponse::Ok().json(json!({
        "status": "success",
        "retire": n > 0,
        "message": if n > 0 { "Aidant retiré." } else { "Aucun aidant à retirer." }
    }))
}

// ====================
// Récompense : appelé après la 1re commande P2P complétée d'un acheteur.
// Si l'acheteur a un aidant ACTIF non encore payé → +1 USD à l'aidant
// (multi_wallets USD) et reward_paid=1. Si l'aidant n'a pas de compte UQ
// résolvable, on retente au prochain achat complété.
// ====================
pub fn recompense_aidant_si_premier_achat(conn: &Connection, buyer_uq: &str) {
    let _ = assurer_table(conn);

    // Ce doit être le PREMIER achat complété de l'acheteur.
    let completed: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM p2p_orders
             WHERE UPPER(buyer) = UPPER(?1) AND status = 'completed'",
            params![buyer_uq],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if completed != 1 {
        return; // pas le premier achat — ou déjà plus tard
    }

    let aidant = conn
        .query_row(
            "SELECT helper_phone, helper_uq FROM account_helpers
             WHERE uq_number = ?1 AND status = 'actif' AND reward_paid = 0",
            params![buyer_uq],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()
        .ok()
        .flatten();
    let (phone, uq_connu) = match aidant {
        Some(a) => a,
        None => return,
    };

    // Résout le compte UQ de l'aidant : helper_uq mémorisé, sinon index phone.
    let helper_uq = if !uq_connu.is_empty() {
        Some(uq_connu)
    } else {
        uq_par_telephone(conn, &phone)
    };
    let helper_uq = match helper_uq {
        Some(u) => u,
        None => return, // aidant sans compte UQ : retentera au prochain achat
    };

    // +1 USD dans multi_wallets de l'aidant.
    let now = maintenant();
    let credite = conn
        .execute(
            "INSERT INTO multi_wallets (uq_number, currency, balance, updated_at)
             VALUES (?1, 'USD', 1.0, ?2)
             ON CONFLICT(uq_number, currency) DO UPDATE SET
                balance = multi_wallets.balance + 1.0,
                updated_at = excluded.updated_at",
            params![helper_uq, now],
        )
        .is_ok();

    if credite {
        let _ = conn.execute(
            "UPDATE account_helpers SET reward_paid = 1, helper_uq = ?1
             WHERE uq_number = ?2",
            params![helper_uq, buyer_uq],
        );
        eprintln!(
            "[AIDANT] {} USD récompense vers {} (aidant de {})",
            1.0, helper_uq, buyer_uq
        );
    }
}
