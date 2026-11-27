// ====================
// MESH DIRECTORY — Annuaire des nœuds-esclaves
// ====================
// Chaque APK-esclave s'annonce ici avec son URL tunnel publique.
// Le central ne voit que : UQ, URL, capacités, position, timestamp.
// Il ne transporte JAMAIS le contenu des échanges — les esclaves
// se parlent directement en 4G via leur URL tunnel (E2E chiffré).
//
// Endpoints :
//   POST /api/mesh/annonce          — s'annoncer / heartbeat
//   GET  /api/mesh/annonces         — découvrir les pairs
//   GET  /api/mesh/rendezvous?a&b   — points de rencontre communs
//   POST /api/mesh/quitter          — se retirer (propre shutdown)

use actix_web::{web, HttpResponse};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::json;

fn init(conn: &Connection) {
    let _ = conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS mesh_annonces (
            uq TEXT PRIMARY KEY,
            endpoint_url TEXT NOT NULL,
            capabilities TEXT DEFAULT '[]',
            stake_borb REAL DEFAULT 0,
            latitude REAL,
            longitude REAL,
            updated_at INTEGER NOT NULL,
            expires_at INTEGER NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_mesh_annonces_exp ON mesh_annonces(expires_at);",
    );
}

fn db() -> Result<Connection, HttpResponse> {
    let conn = Connection::open("uq_index.db").map_err(|e| {
        HttpResponse::InternalServerError().json(json!({"status":"error","message":e.to_string()}))
    })?;
    init(&conn);
    Ok(conn)
}

/// POST /api/mesh/annonce
/// {endpoint_url, capabilities:[], stake_borb, lat?, lon?, ttl_secs?}
/// Le client signe le corps avec sa clé device — le serveur vérifie
/// la cohérence mais ne peut pas usurper l'identité (JWT = claims.sub).
pub async fn annonce_upsert(
    req: actix_web::HttpRequest,
    body: web::Json<serde_json::Value>,
) -> HttpResponse {
    let claims = match crate::auth_guard::exiger_auth(&req) {
        Ok(c) => c,
        Err(r) => return r,
    };
    let uq = claims.sub.clone();

    let url = body
        .get("endpoint_url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    if url.is_empty() || url.len() > 500 || !(url.starts_with("https://") || url.starts_with("http://")) {
        return HttpResponse::BadRequest().json(json!({
            "status": "error", "code": "URL_INVALIDE",
            "message": "endpoint_url https requis (max 500 chars)"
        }));
    }

    let capabilities = body
        .get("capabilities")
        .map(|v| v.to_string())
        .unwrap_or_else(|| "[]".to_string());
    let stake = body.get("stake_borb").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let lat = body.get("lat").and_then(|v| v.as_f64());
    let lon = body.get("lon").and_then(|v| v.as_f64());
    let ttl = body.get("ttl_secs").and_then(|v| v.as_i64()).unwrap_or(300).clamp(60, 3600);

    let now = chrono::Utc::now().timestamp();
    let conn = match db() {
        Ok(c) => c,
        Err(r) => return r,
    };

    // Purge opportuniste des annonces expirées
    let _ = conn.execute(
        "DELETE FROM mesh_annonces WHERE expires_at < ?1",
        params![now],
    );

    let res = conn.execute(
        "INSERT INTO mesh_annonces (uq, endpoint_url, capabilities, stake_borb, latitude, longitude, updated_at, expires_at)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8)
         ON CONFLICT(uq) DO UPDATE SET
            endpoint_url = excluded.endpoint_url,
            capabilities = excluded.capabilities,
            stake_borb = excluded.stake_borb,
            latitude = excluded.latitude,
            longitude = excluded.longitude,
            updated_at = excluded.updated_at,
            expires_at = excluded.expires_at",
        params![uq, url, capabilities, stake, lat, lon, now, now + ttl],
    );

    match res {
        Ok(_) => HttpResponse::Ok().json(json!({
            "status": "success",
            "uq": uq,
            "expires_at": now + ttl,
            "message": "Annonce en ligne — les pairs peuvent vous joindre via votre URL tunnel."
        })),
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "status": "error", "message": e.to_string()
        })),
    }
}

/// GET /api/mesh/annonces?lat=&lon=&limit=
/// Liste les esclaves en ligne (annonces non expirées), hors soi-même.
/// Tri : plus proche d'abord si lat/lon fournis, sinon plus gros stake.
pub async fn annonces_liste(
    req: actix_web::HttpRequest,
    query: web::Query<std::collections::HashMap<String, String>>,
) -> HttpResponse {
    let claims = match crate::auth_guard::exiger_auth(&req) {
        Ok(c) => c,
        Err(r) => return r,
    };
    let lat_q: Option<f64> = query.get("lat").and_then(|v| v.parse().ok());
    let lon_q: Option<f64> = query.get("lon").and_then(|v| v.parse().ok());
    let limit: i64 = query.get("limit").and_then(|v| v.parse().ok()).unwrap_or(50).clamp(1, 200);

    let conn = match db() {
        Ok(c) => c,
        Err(r) => return r,
    };
    let now = chrono::Utc::now().timestamp();
    let _ = conn.execute("DELETE FROM mesh_annonces WHERE expires_at < ?1", params![now]);

    let mut stmt = match conn.prepare(
        "SELECT uq, endpoint_url, capabilities, stake_borb, latitude, longitude, updated_at
         FROM mesh_annonces WHERE uq != ?1 AND expires_at > ?2",
    ) {
        Ok(s) => s,
        Err(e) => return HttpResponse::InternalServerError().json(json!({"status":"error","message":e.to_string()})),
    };

    let rows = stmt.query_map(params![claims.sub, now], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, f64>(3).unwrap_or(0.0),
            row.get::<_, Option<f64>>(4)?,
            row.get::<_, Option<f64>>(5)?,
            row.get::<_, i64>(6)?,
        ))
    });

    let mut pairs: Vec<serde_json::Value> = Vec::new();
    if let Ok(rs) = rows {
        for r in rs.flatten() {
            let (uq, url, caps, stake, lat, lon, ts) = r;
            let distance = match (lat_q, lon_q, lat, lon) {
                (Some(qa), Some(qo), Some(a), Some(o)) => {
                    Some(crate::geo::haversine_distance(qa, qo, a, o))
                }
                _ => None,
            };
            pairs.push(json!({
                "uq": uq,
                "endpoint_url": url,
                "capabilities": serde_json::from_str::<serde_json::Value>(&caps).unwrap_or(json!([])),
                "stake_borb": stake,
                "lat": lat, "lon": lon,
                "distance_km": distance,
                "updated_at": ts,
                "ttl_restant": (ts + 300) - now,
            }));
        }
    }

    // Tri : distance d'abord si dispo, sinon stake décroissant
    pairs.sort_by(|a, b| {
        let da = a["distance_km"].as_f64();
        let db_ = b["distance_km"].as_f64();
        match (da, db_) {
            (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
            _ => b["stake_borb"].as_f64().unwrap_or(0.0)
                .partial_cmp(&a["stake_borb"].as_f64().unwrap_or(0.0))
                .unwrap_or(std::cmp::Ordering::Equal),
        }
    });
    pairs.truncate(limit as usize);

    HttpResponse::Ok().json(json!({
        "status": "success",
        "total": pairs.len(),
        "pairs": pairs
    }))
}

/// GET /api/mesh/rendezvous?a={uq}&b={uq}
/// Points de rencontre entre deux esclaves : les nœuds les plus
/// "centraux" (stake élevé, récemment actifs) hors a et b.
/// Le client choisit ensuite un point — le serveur ne voit ni le
/// contenu ni la destination réelle des échanges.
pub async fn rendezvous(
    req: actix_web::HttpRequest,
    query: web::Query<std::collections::HashMap<String, String>>,
) -> HttpResponse {
    let claims = match crate::auth_guard::exiger_auth(&req) {
        Ok(c) => c,
        Err(r) => return r,
    };
    let a = query.get("a").cloned().unwrap_or_default();
    let b = query.get("b").cloned().unwrap_or_default();
    if a.is_empty() || b.is_empty() {
        return HttpResponse::BadRequest().json(json!({
            "status":"error","message":"a et b requis (UQ des deux esclaves)"
        }));
    }
    // Seuls les participants (ou l'owner) peuvent demander la rencontre
    if claims.sub != a && claims.sub != b && claims.sub != "UQ-00000001" {
        return HttpResponse::Forbidden().json(json!({
            "status":"error","message":"Réservé aux deux esclaves ou à l'owner"
        }));
    }

    let conn = match db() {
        Ok(c) => c,
        Err(r) => return r,
    };
    let now = chrono::Utc::now().timestamp();
    let _ = conn.execute("DELETE FROM mesh_annonces WHERE expires_at < ?1", params![now]);

    let mut stmt = match conn.prepare(
        "SELECT uq, endpoint_url, stake_borb, updated_at
         FROM mesh_annonces
         WHERE uq NOT IN (?1, ?2) AND expires_at > ?3
         ORDER BY stake_borb DESC, updated_at DESC
         LIMIT 10",
    ) {
        Ok(s) => s,
        Err(e) => return HttpResponse::InternalServerError().json(json!({"status":"error","message":e.to_string()})),
    };

    let candidats: Vec<serde_json::Value> = stmt
        .query_map(params![a, b, now], |row| {
            Ok(json!({
                "uq": row.get::<_, String>(0)?,
                "endpoint_url": row.get::<_, String>(1)?,
                "stake_borb": row.get::<_, f64>(2).unwrap_or(0.0),
                "updated_at": row.get::<_, i64>(3)?,
            }))
        })
        .map(|rows| rows.flatten().collect())
        .unwrap_or_default();

    HttpResponse::Ok().json(json!({
        "status": "success",
        "a": a, "b": b,
        "candidats": candidats,
        "note": "Le client choisit un candidat (idéalement au hasard pondéré par stake) et l'utilise comme relais E2E chiffré."
    }))
}

/// POST /api/mesh/quitter — se retirer proprement (shutdown/appareil éteint)
pub async fn annonce_quitter(req: actix_web::HttpRequest) -> HttpResponse {
    let claims = match crate::auth_guard::exiger_auth(&req) {
        Ok(c) => c,
        Err(r) => return r,
    };
    if let Ok(conn) = db() {
        let _ = conn.execute("DELETE FROM mesh_annonces WHERE uq = ?1", params![claims.sub]);
    }
    HttpResponse::Ok().json(json!({"status":"success","message":"Annonce retirée."}))
}
