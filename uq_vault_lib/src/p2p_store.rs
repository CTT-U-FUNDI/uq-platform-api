// Handlers store/retrieve adossés au vrai DbP2p.
// Utilisés si on monte ces routes dans un serveur existant —
// sinon préférer mini_server.rs qui expose déjà /fragment.
use crate::db_p2p::DbP2p;
use actix_web::{web, HttpResponse};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Deserialize)]
pub struct StoreRequest {
    /// Blob chiffré encodé (base64/hex selon l'appelant)
    pub fragment_hex: String,
    #[serde(default)]
    pub deposant: Option<String>,
}

#[derive(Serialize)]
pub struct StoreResponse {
    pub stored: bool,
    pub id: String,
}

#[derive(Deserialize)]
pub struct RetrieveRequest {
    pub id: String,
}

#[derive(Serialize)]
pub struct RetrieveResponse {
    pub fragment_hex: String,
}

type Etat = web::Data<Arc<Mutex<DbP2p>>>;

pub async fn store(
    etat: Etat,
    body: web::Json<StoreRequest>,
) -> HttpResponse {
    let fragment = match hex::decode(&body.fragment_hex) {
        Ok(f) => f,
        Err(_) => {
            return HttpResponse::BadRequest()
                .json(serde_json::json!({"stored": false, "erreur": "hex invalide"}))
        }
    };
    let mut db = etat.lock().unwrap();
    match db.store(fragment, body.deposant.clone(), None) {
        Ok(id) => HttpResponse::Ok().json(StoreResponse { stored: true, id }),
        Err(e) => HttpResponse::InsufficientStorage()
            .json(StoreResponse { stored: false, id: e }),
    }
}

pub async fn retrieve(
    etat: Etat,
    body: web::Json<RetrieveRequest>,
) -> HttpResponse {
    let db = etat.lock().unwrap();
    match db.retrieve(&body.id) {
        Ok(blob) => HttpResponse::Ok().json(RetrieveResponse {
            fragment_hex: hex::encode(blob),
        }),
        Err(_) => HttpResponse::NotFound()
            .json(serde_json::json!({"erreur": "fragment inconnu"})),
    }
}
