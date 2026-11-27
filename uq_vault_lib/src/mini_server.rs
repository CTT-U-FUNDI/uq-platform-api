// ====================
// MINI SERVEUR UQ — chaque téléphone devient un serveur
// ====================
// Serveur HTTP local (127.0.0.1:PORT) exposé à internet via les
// tunnels de tunnel_multi.rs. C'est LE point d'entrée des esclaves :
//
//   GET    /health              → {ok, storage, uptime}   (health-check tunnels)
//   GET    /                    → infos du nœud
//   POST   /fragment            → dépose un blob chiffré (body = bytes)
//   GET    /fragment/{id}       → récupère le blob chiffré
//   DELETE /fragment/{id}       → supprime
//   GET    /blobs               → liste des IDs (opaques)
//
// Sécurité :
//   - bind 127.0.0.1 UNIQUEMENT (jamais 0.0.0.0 — le tunnel fait le relais)
//   - si UQ_VAULT_TOKEN est défini → Bearer token requis sur POST/DELETE
//   - si UQ_VAULT_SECRET est défini → X-UQ-Signature = sha256(secret|msg)
//     vérifiée sur les routes mutantes (voir signature_attendue)
//   - le contenu stocké est TOUJOURS un blob déjà chiffré E2E —
//     ce serveur ne détient aucune clé de déchiffrement

use crate::db_p2p::DbP2p;
use actix_web::{web, App, HttpRequest, HttpResponse, HttpServer, Responder};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// Mini Serveur UQ — identité + store de fragments
pub struct MiniServer {
    pub node_address: [u8; 32],
    pub db: DbP2p,
    pub bandwidth_limit_kbps: u32,
    pub battery_limit_pct: u8,
    pub always_active: bool,
    demarre_le: Instant,
}

#[derive(Serialize)]
struct HealthJson {
    ok: bool,
    storage_used: u64,
    storage_max: u64,
    usage_pct: f64,
    uptime_secs: u64,
    fragments: usize,
}

#[derive(Serialize)]
struct InfoJson {
    noeud: String,
    role: &'static str,
    endpoints: Vec<&'static str>,
}

impl MiniServer {
    pub fn new(black_key: &uq_black_key_standalone::UqBlackKey) -> Self {
        Self {
            node_address: black_key.address,
            db: DbP2p::ouvrir("data/vault_store").unwrap_or_else(|_| DbP2p::new()),
            bandwidth_limit_kbps: 1024,
            battery_limit_pct: 5,
            always_active: true,
            demarre_le: Instant::now(),
        }
    }

    /// Compat tests : sans clé crypto
    pub fn sans_cle() -> Self {
        Self {
            node_address: [0u8; 32],
            db: DbP2p::new(),
            bandwidth_limit_kbps: 1024,
            battery_limit_pct: 5,
            always_active: true,
            demarre_le: Instant::now(),
        }
    }

    pub fn identity(&self) -> String {
        hex::encode(self.node_address)
    }

    pub fn health(&self) -> (u64, u64, bool) {
        (self.db.storage_used, self.db.storage_max, self.always_active)
    }

    pub fn store(&mut self, fragment: Vec<u8>) -> Result<String, String> {
        self.db.store(fragment, None, None)
    }

    /// Démarre le serveur HTTP sur 127.0.0.1:port.
    /// Le tunnel (tunnel_multi) l'exposera publiquement.
    /// `secret_partage` : optionnel — si Some, vérifie X-UQ-Signature.
    pub fn servir(self, port: u16) -> std::io::Result<()> {
        let rt = actix_web::rt::System::new();
        rt.block_on(async move {
            let partage = Arc::new(Mutex::new(self));
            let server_secret = std::env::var("UQ_VAULT_SECRET").ok();
            let server_token = std::env::var("UQ_VAULT_TOKEN").ok();

            HttpServer::new(move || {
                let state = partage.clone();
                let secret = server_secret.clone();
                let token = server_token.clone();
                App::new()
                    .app_data(web::Data::new(state))
                    .route("/health", web::get().to(health))
                    .route("/", web::get().to(info))
                    .route("/fragment", web::post().to(deposer_fragment))
                    .route("/fragment/{id}", web::get().to(voir_fragment))
                    .route("/fragment/{id}", web::delete().to(supprimer_fragment))
                    .route("/blobs", web::get().to(liste_blobs))
                    .app_data(web::Data::new(secret))
                    .app_data(web::Data::new(token))
            })
            .bind(("127.0.0.1", port))?
            .run()
            .await
        })
    }
}

// ====================
// Helpers sécurité
// ====================

/// Message canonique signé par le client (convention decouverte.rs) :
/// "{METHOD}:{path}:{ts}:{corps_sha256}"
fn message_canonique(req: &HttpRequest, corps_sha: &str) -> String {
    format!(
        "{}:{}:{}:{}",
        req.method().as_str(),
        req.path(),
        req.headers()
            .get("X-UQ-TS")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("0"),
        corps_sha
    )
}

/// Vérifie la signature device : sha256(secret | message)
pub fn signature_attendue(secret: &str, message: &str) -> String {
    let mut h = Sha256::new();
    h.update(secret.as_bytes());
    h.update(b"|");
    h.update(message.as_bytes());
    hex::encode(h.finalize())
}

/// Garde commune : token Bearer + signature optionnelle
fn autorise(
    req: &HttpRequest,
    corps: &[u8],
    secret: &Option<String>,
    token: &Option<String>,
) -> Result<(), HttpResponse> {
    // Bearer token (si configuré)
    if let Some(t) = token {
        let ok = req
            .headers()
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .map(|v| v == format!("Bearer {}", t))
            .unwrap_or(false);
        if !ok {
            return Err(HttpResponse::Unauthorized().json(serde_json::json!({"erreur":"token requis"})));
        }
    }
    // Signature device (si secret configuré)
    if let Some(s) = secret {
        let sig = req
            .headers()
            .get("X-UQ-Signature")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        let corps_sha = hex::encode(Sha256::digest(corps));
        let attendu = signature_attendue(s, &message_canonique(req, &corps_sha));
        if sig != attendu {
            return Err(HttpResponse::Unauthorized().json(serde_json::json!({"erreur":"signature invalide"})));
        }
    }
    Ok(())
}

// ====================
// Handlers
// ====================

async fn health(state: web::Data<Arc<Mutex<MiniServer>>>) -> impl Responder {
    let s = state.lock().unwrap();
    HttpResponse::Ok().json(HealthJson {
        ok: true,
        storage_used: s.db.storage_used,
        storage_max: s.db.storage_max,
        usage_pct: s.db.usage_pct(),
        uptime_secs: s.demarre_le.elapsed().as_secs(),
        fragments: s.db.meta.len(),
    })
}

async fn info(state: web::Data<Arc<Mutex<MiniServer>>>) -> impl Responder {
    let s = state.lock().unwrap();
    HttpResponse::Ok().json(InfoJson {
        noeud: s.identity(),
        role: "gardien-fragments",
        endpoints: vec!["/health", "/fragment", "/fragment/{id}", "/blobs"],
    })
}

/// POST /fragment — body = blob chiffré brut
async fn deposer_fragment(
    req: HttpRequest,
    state: web::Data<Arc<Mutex<MiniServer>>>,
    secret: web::Data<Option<String>>,
    token: web::Data<Option<String>>,
    body: web::Bytes,
) -> impl Responder {
    if let Err(r) = autorise(&req, &body, &secret, &token) {
        return r;
    }
    let deposant = req
        .headers()
        .get("X-UQ-UQ")
        .and_then(|v| v.to_str().ok())
        .map(String::from);
    let signature = req
        .headers()
        .get("X-UQ-Signature")
        .and_then(|v| v.to_str().ok())
        .map(String::from);

    let mut s = state.lock().unwrap();
    match s.db.store(body.to_vec(), deposant, signature) {
        Ok(id) => HttpResponse::Ok().json(serde_json::json!({"id": id, "stocke": true})),
        Err(e) => HttpResponse::InsufficientStorage()
            .json(serde_json::json!({"erreur": e, "stocke": false})),
    }
}

/// GET /fragment/{id} — retourne le blob chiffré brut
async fn voir_fragment(
    req: HttpRequest,
    state: web::Data<Arc<Mutex<MiniServer>>>,
    secret: web::Data<Option<String>>,
    token: web::Data<Option<String>>,
    path: web::Path<String>,
) -> impl Responder {
    // GET sans body : signature sur corps vide
    if let Err(r) = autorise(&req, &[], &secret, &token) {
        return r;
    }
    let id = path.into_inner();
    let mut s = state.lock().unwrap();
    match s.db.retrieve(&id) {
        Ok(blob) => {
            s.db.marquer_acces(&id);
            HttpResponse::Ok()
                .content_type("application/octet-stream")
                .body(blob)
        }
        Err(_) => HttpResponse::NotFound().json(serde_json::json!({"erreur":"fragment inconnu"})),
    }
}

async fn supprimer_fragment(
    req: HttpRequest,
    state: web::Data<Arc<Mutex<MiniServer>>>,
    secret: web::Data<Option<String>>,
    token: web::Data<Option<String>>,
    path: web::Path<String>,
) -> impl Responder {
    if let Err(r) = autorise(&req, &[], &secret, &token) {
        return r;
    }
    let id = path.into_inner();
    let mut s = state.lock().unwrap();
    match s.db.delete(&id) {
        Ok(()) => HttpResponse::Ok().json(serde_json::json!({"supprime": true})),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({"erreur": e})),
    }
}

async fn liste_blobs(state: web::Data<Arc<Mutex<MiniServer>>>) -> impl Responder {
    let s = state.lock().unwrap();
    let items: Vec<serde_json::Value> = s
        .db
        .liste_ids()
        .iter()
        .filter_map(|id| {
            s.db.meta_de(id).map(|m| {
                serde_json::json!({
                    "id": m.id,
                    "taille": m.taille,
                    "cree_le": m.cree_le,
                    "acces": m.acces,
                })
            })
        })
        .collect();
    HttpResponse::Ok().json(serde_json::json!({"blobs": items, "total": items.len()}))
}
