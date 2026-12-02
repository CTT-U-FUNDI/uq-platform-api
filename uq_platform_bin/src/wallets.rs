// ====================
// 💰 MULTI-WALLETS — soldes multi-devises + taux live + cache hors-ligne
// ====================
//
// `multi_wallets` vit dans uq_index.db (le registre partagé, comme
// trading_routes / wallet_deposit / aidants) : un transfert entre deux
// comptes tient dans une seule transaction SQLite. Chaque DB de
// compte garde dans `rate_cache` (migration v6) le dernier taux observé —
// l'app affiche les soldes et taux même hors-ligne, et le cache se rafraîchit
// à chaque lecture en ligne.
//
// Règle métier : une fois qu'un montant est CONVERTI, le résultat est un
// solde en devise cible — il ne sera plus jamais re-tauxé. Seul le TANT QUE
// le wallet affiche son équivalent live ; le solde stocké, lui, est figé.

use actix_web::{web, HttpRequest, HttpResponse};
use rusqlite::params;
use serde_json::json;

/// Devises créées par défaut pour chaque compte : BORB + fiat international
/// + toutes les monnaies africaines couvertes par le moteur de taux.
pub const DEVISES_DEFAUT: &[&str] = &[
    // Interne / crypto
    "BORB", "BTC", "XAU",
    // Majors
    "USD", "EUR", "GBP", "CHF",
    // Afrique centrale & de l'Ouest (CFA)
    "XAF", "XOF",
    // Afrique de l'Est (EAC)
    "CDF", "KES", "TZS", "UGX", "RWF", "BIF",
    // Afrique australe
    "ZAR", "BWP", "NAD", "SZL", "LSL", "MZN", "ZMW", "ZWL", "AOA",
    // Afrique de l'Ouest & australe (hors CFA)
    "NGN", "GHS", "GNF", "SLL", "LRD", "GMD", "MRU", "STN", "CVE",
    // Afrique du Nord
    "MAD", "TND", "DZD", "LYD", "EGP", "SDG",
    // Corne & autres
    "ETB", "SOS", "DJF", "ERN", "KMF", "MUR", "SCR",
];

fn maintenant() -> i64 {
    chrono::Utc::now().timestamp()
}

/// Ouvre le registre uq_index.db (multi_wallets y vit, comme
/// trading_routes / wallet_deposit / aidants / profile_routes) et garantit
/// les tables même si l'index n'a pas encore été initialisé.
fn registre() -> Option<rusqlite::Connection> {
    let conn = rusqlite::Connection::open("uq_index.db").ok()?;
    let _ = conn.busy_timeout(std::time::Duration::from_secs(5));
    let _ = conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS multi_wallets (
            uq_number TEXT NOT NULL,
            currency TEXT NOT NULL,
            balance REAL NOT NULL DEFAULT 0,
            updated_at INTEGER NOT NULL,
            UNIQUE(uq_number, currency)
        );
        CREATE TABLE IF NOT EXISTS wallet_conversions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            uq_number TEXT NOT NULL,
            from_currency TEXT NOT NULL,
            to_currency TEXT NOT NULL,
            amount_in REAL NOT NULL,
            amount_out REAL NOT NULL,
            rate_borb REAL NOT NULL,
            created_at INTEGER NOT NULL
        );",
    );
    Some(conn)
}

fn chemin_base_compte(uq: &str) -> String {
    format!(
        "data/users/{}.db",
        uq.replace('-', "_").to_lowercase()
    )
}

/// Taux live `devise → BORB/unité` via l'oracle existant, BORB = 1.0.
async fn taux_vers_borb() -> std::collections::HashMap<String, f64> {
    let mut taux = crate::api_handlers::taux_live_borb().await;
    taux.insert("BORB".to_string(), 1.0);
    taux
}

/// Rafraîchit `rate_cache` dans la DB du compte avec les taux observés.
/// Silencieux : le cache est un confort, jamais un blocage.
fn rafraichir_cache_compte(uq: &str, taux: &std::collections::HashMap<String, f64>, maintenant_ts: i64) {
    let path = chemin_base_compte(uq);
    let Ok(conn) = rusqlite::Connection::open(&path) else {
        return;
    };
    let _ = conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS rate_cache (
            currency TEXT PRIMARY KEY,
            taux_borb REAL NOT NULL,
            taux_usd REAL,
            source TEXT,
            observed_at INTEGER NOT NULL
        );",
    );
    for (devise, t) in taux.iter() {
        let _ = conn.execute(
            "INSERT INTO rate_cache (currency, taux_borb, taux_usd, source, observed_at)
             VALUES (?1, ?2, NULL, 'live', ?3)
             ON CONFLICT(currency) DO UPDATE SET
                taux_borb = excluded.taux_borb,
                source = excluded.source,
                observed_at = excluded.observed_at",
            params![devise, t, maintenant_ts],
        );
    }
}

/// Lit le cache local (dernier taux vu) — utilisé en repli hors-ligne.
fn lire_cache_compte(uq: &str) -> std::collections::HashMap<String, (f64, i64)> {
    let mut out = std::collections::HashMap::new();
    let Ok(conn) = rusqlite::Connection::open(chemin_base_compte(uq)) else {
        return out;
    };
    let mut stmt = match conn.prepare("SELECT currency, taux_borb, observed_at FROM rate_cache") {
        Ok(s) => s,
        Err(_) => return out,
    };
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, f64>(1)?, row.get::<_, i64>(2)?))
    });
    if let Ok(rows) = rows {
        for r in rows.flatten() {
            out.insert(r.0, (r.1, r.2));
        }
    }
    out
}

/// GET /api/wallets/multi/{uq} — soldes + taux live (cache compte rafraîchi)
/// + repli sur le dernier taux connu si l'oracle est indisponible.
pub async fn soldes(req: HttpRequest, path: web::Path<String>) -> HttpResponse {
    let uq = path.into_inner();
    if !crate::auth_guard::ressemble_a_un_uq(&uq) {
        return HttpResponse::BadRequest().json(json!({
            "status": "error", "message": "Identifiant de compte invalide"
        }));
    }
    if let Err(response) = crate::auth_guard::exiger_soi_ou_owner(&req, &uq) {
        return response;
    }

    let now = maintenant();

    let Some(conn) = registre() else {
        return HttpResponse::InternalServerError().json(json!({
            "status": "error", "message": "Registre uq_index indisponible"
        }));
    };

    // Auto-guérison : les comptes créés avant l'introduction de la table
    // (ou dont le seed a échoué silencieusement) reçoivent leurs wallets.
    let nb_wallets: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM multi_wallets WHERE uq_number = ?1",
            params![uq],
            |row| row.get(0),
        )
        .unwrap_or(0);
    if nb_wallets == 0 {
        for currency in DEVISES_DEFAUT.iter() {
            let _ = conn.execute(
                "INSERT OR IGNORE INTO multi_wallets (uq_number, currency, balance, updated_at)
                 VALUES (?1, ?2, 0.0, ?3)",
                params![uq, currency, now],
            );
        }
    }

    let taux_live = taux_vers_borb().await;
    let en_ligne = !taux_live.is_empty();
    if en_ligne {
        rafraichir_cache_compte(&uq, &taux_live, now);
    }
    let cache = lire_cache_compte(&uq);

    let mut stmt = match conn.prepare(
        "SELECT currency, balance, updated_at FROM multi_wallets WHERE uq_number = ?1 ORDER BY currency",
    ) {
        Ok(s) => s,
        Err(e) => {
            return HttpResponse::InternalServerError().json(json!({
                "status": "error", "message": format!("multi_wallets: {}", e)
            }))
        }
    };
    let rows = stmt.query_map(params![uq], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, f64>(1)?,
            row.get::<_, i64>(2)?,
        ))
    });
    let mut wallets = Vec::new();
    if let Ok(rows) = rows {
        for r in rows.flatten() {
            let (devise, solde, maj) = r;
            // Taux : live d'abord, sinon dernier taux en cache du compte.
            let (taux, origine, observe_le) = if let Some(t) = taux_live.get(&devise) {
                (*t, "live", now)
            } else if let Some((t, ts)) = cache.get(&devise) {
                (*t, "cache", *ts)
            } else {
                (0.0, "aucun", 0)
            };
            wallets.push(json!({
                "currency": devise,
                "balance": solde,
                "borb_equivalent": solde * taux,
                "rate_borb": taux,
                "rate_source": origine,
                "rate_observed_at": observe_le,
                "updated_at": maj,
            }));
        }
    }

    HttpResponse::Ok().json(json!({
        "status": "success",
        "uq": uq,
        "en_ligne": en_ligne,
        "rates_age_secs": if en_ligne { 0 } else { -1 },
        "wallets": wallets,
    }))
}

/// POST /api/wallets/convert — conversion figée entre deux wallets du compte.
/// Débite `from`, crédite `to` au taux live du moment ; le montant crédité
/// devient un solde — jamais re-tauxé ensuite.
pub async fn convertir(req: HttpRequest, body: web::Json<serde_json::Value>) -> HttpResponse {
    let uq = body.get("uq").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let from = body.get("from").and_then(|v| v.as_str()).unwrap_or("").trim().to_uppercase();
    let to = body.get("to").and_then(|v| v.as_str()).unwrap_or("").trim().to_uppercase();
    let amount: f64 = body.get("amount").and_then(|v| v.as_f64()).unwrap_or(0.0);

    if !crate::auth_guard::ressemble_a_un_uq(&uq) {
        return HttpResponse::BadRequest().json(json!({
            "status": "error", "code": "UQ_INVALIDE", "message": "Identifiant de compte invalide"
        }));
    }
    if let Err(response) = crate::auth_guard::exiger_soi_ou_owner(&req, &uq) {
        return response;
    }
    if from.is_empty() || to.is_empty() || from == to || !(amount > 0.0) || !amount.is_finite() {
        return HttpResponse::BadRequest().json(json!({
            "status": "error", "code": "PARAMETRES_INVALIDES",
            "message": "from/to différents et amount > 0 requis"
        }));
    }
    if !DEVISES_DEFAUT.contains(&from.as_str()) || !DEVISES_DEFAUT.contains(&to.as_str()) {
        return HttpResponse::BadRequest().json(json!({
            "status": "error", "code": "DEVISE_NON_SUPPORTEE",
            "message": "Devise hors catalogue"
        }));
    }

    let taux = taux_vers_borb().await;
    let (Some(&taux_from), Some(&taux_to)) = (taux.get(&from), taux.get(&to)) else {
        return HttpResponse::ServiceUnavailable().json(json!({
            "status": "error", "code": "TAUX_INDISPONIBLE",
            "message": "Taux live indisponible pour cette conversion"
        }));
    };
    if taux_from <= 0.0 || taux_to <= 0.0 {
        return HttpResponse::ServiceUnavailable().json(json!({
            "status": "error", "code": "TAUX_INDISPONIBLE",
            "message": "Taux invalide"
        }));
    }

    // Montant en BORB intermédiaire, puis en devise cible. Le résultat est
    // arrondi au centième : c'est CE solde figé qui sera stocké.
    let en_borb = amount * taux_from;
    let amount_out = (en_borb / taux_to * 100.0).round() / 100.0;
    if !(amount_out > 0.0) {
        return HttpResponse::BadRequest().json(json!({
            "status": "error", "code": "MONTANT_TROP_FAIBLE",
            "message": "Le montant converti est nul après arrondi"
        }));
    }

    let Some(mut conn) = registre() else {
        return HttpResponse::InternalServerError().json(json!({
            "status": "error", "message": "Registre uq_index indisponible"
        }));
    };
    let now = maintenant();

    let tx = match conn.transaction() {
        Ok(t) => t,
        Err(e) => {
            return HttpResponse::InternalServerError().json(json!({
                "status": "error", "message": format!("transaction: {}", e)
            }))
        }
    };

    // Débit source — refusé si solde insuffisant (tout est rollback).
    let debite = tx
        .execute(
            "UPDATE multi_wallets SET balance = balance - ?1, updated_at = ?2
             WHERE uq_number = ?3 AND currency = ?4 AND balance >= ?1",
            params![amount, now, uq, from],
        )
        .unwrap_or(0);
    if debite != 1 {
        return HttpResponse::BadRequest().json(json!({
            "status": "error", "code": "SOLDE_INSUFFISANT",
            "message": format!("Solde {} insuffisant", from)
        }));
    }

    // Crédit cible — la ligne est créée si la devise n'existait pas encore.
    let credite = tx
        .execute(
            "INSERT INTO multi_wallets (uq_number, currency, balance, updated_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(uq_number, currency)
             DO UPDATE SET balance = multi_wallets.balance + excluded.balance,
                           updated_at = excluded.updated_at",
            params![uq, to, amount_out, now],
        )
        .unwrap_or(0);
    if credite != 1 {
        return HttpResponse::InternalServerError().json(json!({
            "status": "error", "message": "Crédit impossible"
        }));
    }

    // Trace de la conversion figée (taux figé à l'instant T).
    let _ = tx.execute(
        "INSERT INTO wallet_conversions
            (uq_number, from_currency, to_currency, amount_in, amount_out, rate_borb, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![uq, from, to, amount, amount_out, taux_from, now],
    );

    if tx.commit().is_err() {
        return HttpResponse::InternalServerError().json(json!({
            "status": "error", "message": "Commit impossible"
        }));
    }
    drop(conn);

    // Le cache du compte intègre les nouveaux taux.
    rafraichir_cache_compte(&uq, &taux, now);

    HttpResponse::Ok().json(json!({
        "status": "success",
        "from": from,
        "to": to,
        "amount_in": amount,
        "amount_out": amount_out,
        "rate_borb_from": taux_from,
        "rate_borb_to": taux_to,
        "fige": true,
    }))
}
