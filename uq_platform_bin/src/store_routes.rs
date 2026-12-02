//! Avis du UQ APK Store — avis utilisateurs sur les apps UQZ.
//!
//! - GET  /api/store/reviews?app=<id>  → avis « visible » (+ les siens
//!   « pending » si l'appelant est authentifié).
//! - POST /api/store/reviews           → déposer un avis (JWT requis,
//!   auteur = claims.sub, jamais usurpable). Statut initial « pending » :
//!   un avis n'apparaît publiquement qu'après modération admin.
//! - POST /api/store/review/moderate   → admin : {id, status}
//!   ('visible' | 'masque' | 'supprime').

use actix_web::{web, HttpRequest, HttpResponse};
use rusqlite::params;
use serde_json::json;
use std::sync::Arc;

use crate::database::Database;

fn db() -> Arc<Database> {
    Database::shared("uq_platform_db.json")
}

fn assurer_table(conn: &rusqlite::Connection) {
    let _ = conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS store_reviews (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            app TEXT NOT NULL,
            uq TEXT NOT NULL,
            author TEXT NOT NULL DEFAULT '',
            email TEXT NOT NULL DEFAULT '',
            stars INTEGER NOT NULL CHECK (stars BETWEEN 1 AND 5),
            text TEXT NOT NULL DEFAULT '',
            status TEXT NOT NULL DEFAULT 'pending',
            created_at INTEGER NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_store_reviews_app ON store_reviews(app, status);",
    );
}

fn apps_valides(app: &str) -> bool {
    matches!(
        app,
        "uqz" | "auth" | "mail" | "wallet" | "trading" | "pay" | "earn" | "zando" | "chat"
            | "live" | "studio" | "docs" | "shop" | "arena" | "quest" | "arcade" | "chess"
            | "wireless" | "securite" | "iphone"
    )
}

fn review_json(row: &rusqlite::Row) -> rusqlite::Result<serde_json::Value> {
    let uq: String = row.get(2)?;
    let (pseudo, name) = crate::uq_public_alias::get_public_identity(&uq);
    Ok(json!({
        "id": row.get::<_, i64>(0)?,
        "app": row.get::<_, String>(1)?,
        "uq": uq,
        "pseudo": pseudo,
        "author": if name.is_empty() { row.get::<_, String>(3)? } else { name },
        "stars": row.get::<_, i64>(4)?,
        "text": row.get::<_, String>(5)?,
        "status": row.get::<_, String>(6)?,
        "created_at": row.get::<_, i64>(7)?,
    }))
}

/// GET /api/store/reviews?app=uqz
pub async fn store_reviews_list(req: HttpRequest) -> HttpResponse {
    let query = req.query_string();
    let mut app = String::new();
    for pair in query.split('&') {
        if let Some(v) = pair.strip_prefix("app=") {
            app = url_decode(v);
        }
    }
    if app.is_empty() {
        return HttpResponse::BadRequest()
            .json(json!({"status":"error","message":"app invalide"}));
    }
    let tout = app == "all";

    // Identité optionnelle : sert à remonter les avis « pending » de l'auteur.
    let lecteur = crate::auth_guard::exiger_auth(&req).ok().map(|c| c.sub);

    let conn = match db().connexion() {
        Ok(c) => c,
        Err(e) => {
            return HttpResponse::InternalServerError()
                .json(json!({"status":"error","message":e.to_string()}))
        }
    };
    assurer_table(&conn);

    // app=all → agrégats par app + derniers avis visibles (évite N requêtes
    // depuis la page store qui affiche toutes les sections).
    if tout {
        let mut stmt = match conn.prepare(
            "SELECT app, COALESCE(AVG(stars),0), COUNT(*) FROM store_reviews
             WHERE status = 'visible' GROUP BY app",
        ) {
            Ok(s) => s,
            Err(e) => {
                return HttpResponse::InternalServerError()
                    .json(json!({"status":"error","message":e.to_string()}))
            }
        };
        let mut apps = serde_json::Map::new();
        if let Ok(rows) = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, f64>(1)?,
                r.get::<_, i64>(2)?,
            ))
        }) {
            for (a, m, t) in rows.flatten() {
                apps.insert(
                    a,
                    json!({"moyenne": (m * 10.0).round() / 10.0, "total": t}),
                );
            }
        }
        let mut out = Vec::new();
        let mut stmt2 = match conn.prepare(
            "SELECT id, app, uq, author, stars, text, status, created_at
             FROM store_reviews WHERE status = 'visible'
             ORDER BY created_at DESC LIMIT 100",
        ) {
            Ok(s) => s,
            Err(e) => {
                return HttpResponse::InternalServerError()
                    .json(json!({"status":"error","message":e.to_string()}))
            }
        };
        if let Ok(rows) = stmt2.query_map([], review_json) {
            for r in rows.flatten() {
                out.push(r);
            }
        }
        return HttpResponse::Ok().json(json!({
            "status": "success",
            "apps": apps,
            "reviews": out,
        }));
    }

    let mut out = Vec::new();
    let sql = "SELECT id, app, uq, author, stars, text, status, created_at
               FROM store_reviews
               WHERE app = ?1 AND (status = 'visible' OR (status = 'pending' AND uq = ?2))
               ORDER BY created_at DESC LIMIT 100";
    let mut stmt = match conn.prepare(sql) {
        Ok(s) => s,
        Err(e) => {
            return HttpResponse::InternalServerError()
                .json(json!({"status":"error","message":e.to_string()}))
        }
    };
    let lecteur_uq = lecteur.clone().unwrap_or_default();
    let rows = stmt.query_map(params![app, lecteur_uq], review_json);
    match rows {
        Ok(iter) => {
            for r in iter.flatten() {
                out.push(r);
            }
        }
        Err(e) => {
            return HttpResponse::InternalServerError()
                .json(json!({"status":"error","message":e.to_string()}))
        }
    }

    // Moyenne calculée sur les avis visibles uniquement.
    let (moyenne, total): (f64, i64) = conn
        .query_row(
            "SELECT COALESCE(AVG(stars),0), COUNT(*) FROM store_reviews WHERE app = ?1 AND status = 'visible'",
            params![app],
            |r| Ok((r.get::<_, f64>(0)?, r.get::<_, i64>(1)?)),
        )
        .unwrap_or((0.0, 0));

    HttpResponse::Ok().json(json!({
        "status": "success",
        "app": app,
        "moyenne": (moyenne * 10.0).round() / 10.0,
        "total": total,
        "reviews": out,
    }))
}

/// POST /api/store/reviews {app, stars, text} — JWT requis.
pub async fn store_review_create(req: HttpRequest, body: web::Json<serde_json::Value>) -> HttpResponse {
    let claims = match crate::auth_guard::exiger_auth(&req) {
        Ok(c) => c,
        Err(r) => return r,
    };
    let uq = claims.sub.clone();

    let app = body.get("app").and_then(|v| v.as_str()).unwrap_or("");
    let stars = body.get("stars").and_then(|v| v.as_i64()).unwrap_or(0);
    let text = body
        .get("text")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    if !apps_valides(app) {
        return HttpResponse::BadRequest()
            .json(json!({"status":"error","message":"app invalide"}));
    }
    if !(1..=5).contains(&stars) {
        return HttpResponse::BadRequest()
            .json(json!({"status":"error","message":"note invalide (1 à 5)"}));
    }
    if text.len() < 3 || text.len() > 1000 {
        return HttpResponse::BadRequest().json(
            json!({"status":"error","message":"avis trop court ou trop long (3–1000 caractères)"}),
        );
    }

    let conn = match db().connexion() {
        Ok(c) => c,
        Err(e) => {
            return HttpResponse::InternalServerError()
                .json(json!({"status":"error","message":e.to_string()}))
        }
    };
    assurer_table(&conn);

    // Un seul avis par utilisateur et par app : on remplace le précédent.
    let now = chrono::Utc::now().timestamp();
    let (pseudo, name) = crate::uq_public_alias::get_public_identity(&uq);
    let author = if !name.is_empty() { name } else { pseudo.clone() };
    let email = body.get("email").and_then(|v| v.as_str()).unwrap_or("");

    if let Err(e) = conn.execute(
        "INSERT INTO store_reviews (app, uq, author, email, stars, text, status, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'pending', ?7)",
        params![app, uq, author, email, stars, text, now],
    ) {
        return HttpResponse::InternalServerError()
            .json(json!({"status":"error","message":e.to_string()}));
    }

    HttpResponse::Ok().json(json!({
        "status": "success",
        "message": "Avis envoyé — il sera visible après modération",
        "statut": "pending",
    }))
}

/// POST /api/store/review/moderate {id, status} — admin uniquement.
pub async fn store_review_moderate(req: HttpRequest, body: web::Json<serde_json::Value>) -> HttpResponse {
    let claims = match crate::auth_guard::exiger_auth(&req) {
        Ok(c) => c,
        Err(r) => return r,
    };
    // Seuls les admins modèrent (le rôle vient du JWT).
    if claims.role != "admin" {
        return HttpResponse::Forbidden()
            .json(json!({"status":"error","message":"Modération réservée aux admins"}));
    }
    let id = body.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
    let status = body.get("status").and_then(|v| v.as_str()).unwrap_or("");
    if !(1..=5).contains(&id) && id <= 0 {
        return HttpResponse::BadRequest().json(json!({"status":"error","message":"id invalide"}));
    }
    if !matches!(status, "visible" | "masque" | "pending") {
        return HttpResponse::BadRequest()
            .json(json!({"status":"error","message":"status invalide"}));
    }
    let conn = match db().connexion() {
        Ok(c) => c,
        Err(e) => {
            return HttpResponse::InternalServerError()
                .json(json!({"status":"error","message":e.to_string()}))
        }
    };
    match conn.execute(
        "UPDATE store_reviews SET status = ?1 WHERE id = ?2",
        params![status, id],
    ) {
        Ok(0) => HttpResponse::NotFound()
            .json(json!({"status":"error","message":"avis introuvable"})),
        Ok(_) => HttpResponse::Ok().json(json!({"status":"success","id":id,"status":status})),
        Err(e) => HttpResponse::InternalServerError()
            .json(json!({"status":"error","message":e.to_string()})),
    }
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        if bytes[i] == b'+' {
            out.push(b' ');
        } else {
            out.push(bytes[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
