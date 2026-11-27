// ====================
// UQ MASTER — annuaire mesh GRATUIT et AUTONOME
// ====================
// Un "serveur maître" minimal qui peut tourner N'IMPORTE OÙ :
// Render free, Oracle free tier, un PC, un Raspberry Pi — même
// un autre téléphone. AUCUN compte requis, AUCUNE base de données
// externe : stockage JSON local + Actix-web.
//
// Reproduit EXACTEMENT les routes de mesh_directory.rs (backend
// officiel) pour que les esclaves (uq_node / APK) fonctionnent
// à l'identique — sauf que l'identité vient du champ `uq` du body
// ou du header X-UQ-UQ au lieu du JWT.
//
//   POST /api/mesh/annonce       {uq, endpoint_url, capabilities, stake_borb, lat?, lon?, ttl_secs?}
//   GET  /api/mesh/annonces?lat&lon&limit&uq   → {pairs:[...]}
//   GET  /api/mesh/rendezvous?a&b&uq           → {candidats:[...]}
//   POST /api/mesh/quitter       {uq}
//   GET  /health                              → {ok, annonces_actives}
//
// Sécurité : UQ_MASTER_TOKEN optionnel — si défini, Bearer requis.
// Le maître ne voit QUE les métadonnées (URL, position, stake) —
// jamais le contenu des échanges (E2E entre esclaves).
//
// Lancement : cargo run --bin uq_master
//   UQ_MASTER_PORT=9090 UQ_MASTER_TOKEN=xxx cargo run --bin uq_master

use actix_web::{web, App, HttpRequest, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Annonce {
    uq: String,
    endpoint_url: String,
    capabilities: serde_json::Value,
    stake_borb: f64,
    lat: Option<f64>,
    lon: Option<f64>,
    updated_at: i64,
    expires_at: i64,
}

type Etat = Arc<Mutex<HashMap<String, Annonce>>>;

fn chemin_etat() -> PathBuf {
    PathBuf::from("data").join("master_annonces.json")
}

fn charger() -> HashMap<String, Annonce> {
    let chemin = chemin_etat();
    if chemin.exists() {
        if let Ok(txt) = fs::read_to_string(&chemin) {
            if let Ok(m) = serde_json::from_str(&txt) {
                return m;
            }
        }
    }
    HashMap::new()
}

fn sauver(etat: &HashMap<String, Annonce>) {
    let chemin = chemin_etat();
    if let Some(p) = chemin.parent() {
        let _ = fs::create_dir_all(p);
    }
    if let Ok(txt) = serde_json::to_string_pretty(etat) {
        let _ = fs::write(&chemin, txt);
    }
}

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

fn purge(etat: &mut HashMap<String, Annonce>) {
    let t = now();
    etat.retain(|_, a| a.expires_at > t);
}

fn haversine(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 6371.0f64;
    let dlat = (lat2 - lat1).to_radians();
    let dlon = (lon2 - lon1).to_radians();
    let a = (dlat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (dlon / 2.0).sin().powi(2);
    2.0 * r * a.sqrt().asin()
}

/// UQ effectif : body.uq > header X-UQ-UQ > query.uq
fn uq_de(body: &serde_json::Value, req: &HttpRequest, query: &HashMap<String, String>) -> String {
    body.get("uq")
        .and_then(|v| v.as_str())
        .map(String::from)
        .or_else(|| {
            req.headers()
                .get("X-UQ-UQ")
                .and_then(|v| v.to_str().ok())
                .map(String::from)
        })
        .or_else(|| query.get("uq").cloned())
        .unwrap_or_default()
}

fn token_ok(req: &HttpRequest) -> bool {
    match std::env::var("UQ_MASTER_TOKEN") {
        Ok(t) if !t.is_empty() => req
            .headers()
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .map(|v| v == format!("Bearer {}", t))
            .unwrap_or(false),
        _ => true, // pas de token configuré → ouvert (mode gratuit)
    }
}

async fn health(etat: web::Data<Etat>) -> impl Responder {
    let m = etat.lock().unwrap();
    HttpResponse::Ok().json(serde_json::json!({
        "ok": true,
        "annonces_actives": m.len(),
        "service": "uq-master"
    }))
}

async fn annonce_upsert(
    req: HttpRequest,
    etat: web::Data<Etat>,
    body: web::Json<serde_json::Value>,
) -> impl Responder {
    if !token_ok(&req) {
        return HttpResponse::Unauthorized().json(serde_json::json!({"status":"error","message":"token requis"}));
    }
    let uq = uq_de(&body, &req, &HashMap::new());
    if uq.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({"status":"error","message":"uq requis (body ou X-UQ-UQ)"}));
    }
    let url = body.get("endpoint_url").and_then(|v| v.as_str()).unwrap_or("").trim();
    if url.is_empty() || url.len() > 500 || !(url.starts_with("https://") || url.starts_with("http://")) {
        return HttpResponse::BadRequest().json(serde_json::json!({"status":"error","code":"URL_INVALIDE","message":"endpoint_url https requis"}));
    }

    let ttl = body.get("ttl_secs").and_then(|v| v.as_i64()).unwrap_or(300).clamp(60, 86400);
    let t = now();
    let annonce = Annonce {
        uq: uq.clone(),
        endpoint_url: url.to_string(),
        capabilities: body.get("capabilities").cloned().unwrap_or(serde_json::json!([])),
        stake_borb: body.get("stake_borb").and_then(|v| v.as_f64()).unwrap_or(0.0),
        lat: body.get("lat").and_then(|v| v.as_f64()),
        lon: body.get("lon").and_then(|v| v.as_f64()),
        updated_at: t,
        expires_at: t + ttl,
    };

    {
        let mut m = etat.lock().unwrap();
        purge(&mut m);
        m.insert(uq.clone(), annonce);
        sauver(&m);
    }
    HttpResponse::Ok().json(serde_json::json!({"status":"success","uq":uq,"expires_at":t+ttl}))
}

async fn annonces_liste(
    req: HttpRequest,
    etat: web::Data<Etat>,
    query: web::Query<HashMap<String, String>>,
) -> impl Responder {
    if !token_ok(&req) {
        return HttpResponse::Unauthorized().json(serde_json::json!({"status":"error","message":"token requis"}));
    }
    let self_uq = uq_de(&serde_json::json!({}), &req, &query);
    let lat_q = query.get("lat").and_then(|v| v.parse::<f64>().ok());
    let lon_q = query.get("lon").and_then(|v| v.parse::<f64>().ok());
    let limit: usize = query.get("limit").and_then(|v| v.parse().ok()).unwrap_or(50).clamp(1, 500);

    let mut m = etat.lock().unwrap();
    purge(&mut m);

    let mut pairs: Vec<serde_json::Value> = m
        .values()
        .filter(|a| a.uq != self_uq)
        .map(|a| {
            let distance = match (lat_q, lon_q, a.lat, a.lon) {
                (Some(qa), Some(qo), Some(la), Some(lo)) => Some(haversine(qa, qo, la, lo)),
                _ => None,
            };
            serde_json::json!({
                "uq": a.uq,
                "endpoint_url": a.endpoint_url,
                "capabilities": a.capabilities,
                "stake_borb": a.stake_borb,
                "lat": a.lat, "lon": a.lon,
                "distance_km": distance,
                "updated_at": a.updated_at,
            })
        })
        .collect();

    pairs.sort_by(|x, y| {
        match (x["distance_km"].as_f64(), y["distance_km"].as_f64()) {
            (Some(dx), Some(dy)) => dx.partial_cmp(&dy).unwrap_or(std::cmp::Ordering::Equal),
            _ => y["stake_borb"].as_f64().unwrap_or(0.0)
                .partial_cmp(&x["stake_borb"].as_f64().unwrap_or(0.0))
                .unwrap_or(std::cmp::Ordering::Equal),
        }
    });
    pairs.truncate(limit);
    sauver(&m);

    HttpResponse::Ok().json(serde_json::json!({"status":"success","total":pairs.len(),"pairs":pairs}))
}

async fn rendezvous(
    req: HttpRequest,
    etat: web::Data<Etat>,
    query: web::Query<HashMap<String, String>>,
) -> impl Responder {
    if !token_ok(&req) {
        return HttpResponse::Unauthorized().json(serde_json::json!({"status":"error","message":"token requis"}));
    }
    let a = query.get("a").cloned().unwrap_or_default();
    let b = query.get("b").cloned().unwrap_or_default();
    if a.is_empty() || b.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({"status":"error","message":"a et b requis"}));
    }
    let mut m = etat.lock().unwrap();
    purge(&mut m);

    let mut candidats: Vec<&Annonce> = m
        .values()
        .filter(|x| x.uq != a && x.uq != b)
        .collect();
    candidats.sort_by(|x, y| {
        y.stake_borb
            .partial_cmp(&x.stake_borb)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(y.updated_at.cmp(&x.updated_at))
    });
    candidats.truncate(10);

    let liste: Vec<serde_json::Value> = candidats
        .iter()
        .map(|c| {
            serde_json::json!({
                "uq": c.uq,
                "endpoint_url": c.endpoint_url,
                "stake_borb": c.stake_borb,
                "updated_at": c.updated_at,
            })
        })
        .collect();

    HttpResponse::Ok().json(serde_json::json!({
        "status":"success","a":a,"b":b,"candidats":liste,
        "note":"Le client choisit un candidat (aléatoire pondéré par stake) comme relais E2E chiffré."
    }))
}

async fn annonce_quitter(
    req: HttpRequest,
    etat: web::Data<Etat>,
    body: web::Json<serde_json::Value>,
) -> impl Responder {
    if !token_ok(&req) {
        return HttpResponse::Unauthorized().json(serde_json::json!({"status":"error","message":"token requis"}));
    }
    let uq = uq_de(&body, &req, &HashMap::new());
    let mut m = etat.lock().unwrap();
    m.remove(&uq);
    sauver(&m);
    HttpResponse::Ok().json(serde_json::json!({"status":"success","message":"Annonce retirée."}))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let port: u16 = std::env::var("UQ_MASTER_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(9090);
    let etat: Etat = Arc::new(Mutex::new(charger()));

    println!("╔══════════════════════════════════════════╗");
    println!("║   UQ MASTER — annuaire mesh autonome     ║");
    println!("║   http://127.0.0.1:{}", port);
    println!("╚══════════════════════════════════════════╝");
    if std::env::var("UQ_MASTER_TOKEN").map(|t| !t.is_empty()).unwrap_or(false) {
        println!("🔒 Token Bearer requis (UQ_MASTER_TOKEN)");
    } else {
        println!("🔓 Mode ouvert — aucun compte requis");
    }

    // Purge périodique des annonces expirées (toutes les 60s)
    {
        let etat2 = etat.clone();
        actix_web::rt::spawn(async move {
            loop {
                actix_web::rt::time::sleep(std::time::Duration::from_secs(60)).await;
                let mut m = etat2.lock().unwrap();
                let avant = m.len();
                purge(&mut m);
                if m.len() != avant {
                    sauver(&m);
                }
            }
        });
    }

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(etat.clone()))
            .route("/health", web::get().to(health))
            .route("/api/mesh/annonce", web::post().to(annonce_upsert))
            .route("/api/mesh/annonces", web::get().to(annonces_liste))
            .route("/api/mesh/rendezvous", web::get().to(rendezvous))
            .route("/api/mesh/quitter", web::post().to(annonce_quitter))
    })
    .bind(("0.0.0.0", port))?
    .run()
    .await
}
