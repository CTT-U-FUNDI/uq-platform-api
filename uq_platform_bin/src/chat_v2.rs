// ====================
// CHAT V2 — messagerie : contacts, annuaire, envoi texte/photo/voix
// Routes : /api/chat/v2/*
//
// Differences avec /api/chat/* (v1, conserve pour compat) :
//   - contacts = carnet chat_contacts + conversations, categories incluses
//   - annuaire = recherche pseudo/UQ pour demarrer une discussion
//   - envoi = texte + image + AUDIO (message vocal, data URL webm/opus)
//   - JWT obligatoire partout, jamais d'uid dans le corps non verifie
// ====================

use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::json;

use crate::database::Database;

const MAX_TEXTE: usize = 4000;
const MAX_IMAGE: usize = 900_000; // ~650 Ko de data URL
const MAX_AUDIO: usize = 3_000_000; // ~2 Mo de data URL (~2-3 min de voix)

fn db() -> std::sync::Arc<Database> {
    Database::shared("uq_platform_db.json")
}

fn auth_soi_ou_owner(req: &HttpRequest, cible: &str) -> Result<crate::auth::Claims, HttpResponse> {
    crate::auth_guard::exiger_soi_ou_owner(req, cible)
}

fn auth_user(req: &HttpRequest) -> Result<crate::auth::Claims, HttpResponse> {
    crate::auth_guard::exiger_auth(req)
}

/// GET /api/chat/v2/contacts/{uq}
/// Carnet de contacts + conversations : categorie, dernier message,
/// non-lus, presence. C'est la source unique de l'ecran Contacts.
pub async fn contacts(req: HttpRequest, path: web::Path<String>) -> HttpResponse {
    let uq = path.into_inner();
    if let Err(r) = auth_soi_ou_owner(&req, &uq) {
        return r;
    }
    let uq = uq.trim().to_uppercase();

    let index = crate::uq_index::UqIndex::shared("uq_index.db");
    let mut contacts_json = crate::chat_contacts::liste_contacts(&uq).unwrap_or_default();
    let mut par_peer: std::collections::HashMap<String, serde_json::Value> =
        contacts_json.drain(..).map(|c| {
            let peer = c.get("peer_id").and_then(|v| v.as_str()).unwrap_or("").to_uppercase();
            (peer, c)
        }).collect();

    // Chaque conversation connue entre dans le carnet meme sans contact
    // enregistre : le chat reste utilisable sans « ajouter » d'abord.
    // On garde aussi l'aperçu du dernier message pour la liste.
    let mut dernier: std::collections::HashMap<String, serde_json::Value> =
        std::collections::HashMap::new();
    for conv in db().get_chat_inbox(&uq) {
        let peer = conv.get("peer_id").and_then(|v| v.as_str()).unwrap_or("").to_uppercase();
        if peer.is_empty() {
            continue;
        }
        dernier.insert(peer.clone(), conv.clone());
        if !par_peer.contains_key(&peer) {
            par_peer.insert(peer.clone(), json!({
                "peer_id": peer,
                "categorie": "prive",
                "deleted": false,
                "blocked": false,
                "muted": false,
                "locked": false,
                "ephemere": false,
            }));
        }
    }

    let non_lus = db().non_lus_par_pair(&uq);
    let mut out = Vec::new();
    for (peer, mut c) in par_peer {
        if c.get("deleted").and_then(|v| v.as_bool()).unwrap_or(false) {
            continue;
        }
        let (pseudo, nom) = crate::uq_public_alias::get_public_identity(&peer);
        c["peer_pseudo"] = json!(pseudo);
        c["peer_name"] = json!(nom);
        c["non_lus"] = json!(non_lus.get(&peer).copied().unwrap_or(0));
        c["en_ligne"] = json!(crate::chat_reseau::actif(&peer));
        c["ephemere"] = json!(crate::chat_contacts::conversation_ephemere(&uq, &peer));
        // Photo de profil si l'index la connait
        if let Some((_, photo)) = index.pseudo_and_photo(&peer) {
            if !photo.is_empty() {
                c["photo"] = json!(photo);
            }
        }
        if let Some(conv) = dernier.get(&peer) {
            c["last_message"] = conv.get("last_message").cloned().unwrap_or(json!(""));
            c["timestamp"] = conv.get("timestamp").cloned().unwrap_or(json!(0));
        }
        out.push(c);
    }
    out.sort_by(|a, b| {
        let ua = a.get("non_lus").and_then(|v| v.as_u64()).unwrap_or(0);
        let ub = b.get("non_lus").and_then(|v| v.as_u64()).unwrap_or(0);
        ub.cmp(&ua)
    });

    HttpResponse::Ok().json(json!({
        "status": "success",
        "uq": uq,
        "contacts": out,
        "categories": crate::chat_contacts::CATEGORIES,
        "total": out.len(),
    }))
}

/// GET /api/chat/v2/directory?q=&limite=
/// Annuaire : recherche de membres pour demarrer une conversation.
/// JWT requis ; on exclut toujours l'appelant des resultats.
pub async fn directory(req: HttpRequest, query: web::Query<std::collections::HashMap<String, String>>) -> HttpResponse {
    let claims = match auth_user(&req) {
        Ok(c) => c,
        Err(r) => return r,
    };
    let q = query.get("q").cloned().unwrap_or_default();
    let q = q.trim();
    if q.len() < 2 {
        return HttpResponse::BadRequest().json(json!({
            "status": "error",
            "message": "Recherche trop courte (2 caracteres min)"
        }));
    }
    let limite = query.get("limite").and_then(|v| v.parse::<i64>().ok()).unwrap_or(30);

    let index = crate::uq_index::UqIndex::shared("uq_index.db");
    let mut membres = Vec::new();
    for row in index.search_pseudos(q, limite.clamp(1, 50)) {
        let uq = row.get("uq_number").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if uq.is_empty() || uq.eq_ignore_ascii_case(&claims.sub) {
            continue;
        }
        membres.push(json!({
            "uq": uq,
            "pseudo": row.get("pseudo").and_then(|v| v.as_str()).unwrap_or(""),
            "display": row.get("display").and_then(|v| v.as_str()).unwrap_or(""),
            "photo": row.get("photo_url").and_then(|v| v.as_str()).unwrap_or(""),
            "ville": row.get("ville_actuelle").and_then(|v| v.as_str()).unwrap_or(""),
            "emploi": row.get("emploi").and_then(|v| v.as_str()).unwrap_or(""),
            "kyc": row.get("verified").and_then(|v| v.as_bool()).unwrap_or(false),
            "en_ligne": crate::chat_reseau::actif(&uq),
        }));
        if membres.len() >= 30 { break; }
    }

    HttpResponse::Ok().json(json!({
        "status": "success",
        "query": q,
        "membres": membres,
        "total": membres.len(),
    }))
}

/// POST /api/chat/v2/send
/// Envoi : texte et/ou image (data URL) et/ou audio vocal (data URL).
/// Le sender doit etre le porteur du JWT — jamais un usurpateur.
pub async fn send(req: HttpRequest, body: web::Json<serde_json::Value>) -> HttpResponse {
    let claims = match auth_user(&req) {
        Ok(c) => c,
        Err(r) => return r,
    };

    let sender = claims.sub.trim().to_uppercase();
    let recipient_saisi = body.get("recipient").and_then(|v| v.as_str()).unwrap_or("").trim();
    let recipient = match crate::uq_public_alias::resoudre_destinataire(recipient_saisi) {
        Some(uq) => uq,
        None => {
            return HttpResponse::BadRequest().json(json!({
                "status": "error",
                "message": "Destinataire introuvable (UQ-… ou pseudo uq@…)"
            }))
        }
    };
    if recipient.eq_ignore_ascii_case(&sender) {
        return HttpResponse::BadRequest().json(json!({
            "status": "error",
            "message": "Impossible de s'ecrire a soi-meme"
        }));
    }

    let content = body.get("content").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    if content.len() > MAX_TEXTE {
        return HttpResponse::BadRequest().json(json!({
            "status": "error",
            "message": format!("Message trop long (max {} caracteres)", MAX_TEXTE)
        }));
    }

    // Image : data URL image/* plafonnee
    let image = match body.get("image").and_then(|v| v.as_str()) {
        Some(data) => {
            let data = data.trim();
            if !data.starts_with("data:image/") {
                return HttpResponse::BadRequest().json(json!({
                    "status": "error",
                    "message": "Format d'image invalide"
                }));
            }
            if data.len() > MAX_IMAGE {
                return HttpResponse::BadRequest().json(json!({
                    "status": "error",
                    "message": "Photo trop lourde (max ~650 Ko)"
                }));
            }
            Some(data.to_string())
        }
        None => None,
    };

    // Audio vocal : data URL audio/* plafonnee
    let audio = match body.get("audio").and_then(|v| v.as_str()) {
        Some(data) => {
            let data = data.trim();
            if !data.starts_with("data:audio/") {
                return HttpResponse::BadRequest().json(json!({
                    "status": "error",
                    "message": "Format audio invalide"
                }));
            }
            if data.len() > MAX_AUDIO {
                return HttpResponse::BadRequest().json(json!({
                    "status": "error",
                    "message": "Vocal trop long (max ~2-3 minutes)"
                }));
            }
            Some(data.to_string())
        }
        None => None,
    };

    // Sticker = emoji seul dans le contenu, rien d'autre a preparer.
    if content.is_empty() && image.is_none() && audio.is_none() {
        return HttpResponse::BadRequest().json(json!({
            "status": "error",
            "message": "Message vide : texte, photo ou vocal requis"
        }));
    }

    // Blocage : le destinataire a-t-il bloque l'expediteur ?
    if crate::chat_contacts::bloquant(&recipient, &sender) {
        return HttpResponse::Forbidden().json(json!({
            "status": "error",
            "code": "BLOCKED",
            "message": "Ce membre ne peut plus recevoir vos messages"
        }));
    }

    // Le pair devient contact du destinateur a la reception du premier
    // message (miroir de la regle v1 : l'expediteur non, le fil oui).
    let ephemere = crate::chat_contacts::conversation_ephemere(&sender, &recipient);
    let message_id = db().send_message_complet(
        &sender, &recipient, &content,
        image.as_deref(), audio.as_deref(), ephemere,
    );
    crate::chat_contacts::ajouter_contact(&recipient, &sender, None, None);
    crate::chat_contacts::ajouter_contact(&sender, &recipient, None, None);

    HttpResponse::Ok().json(json!({
        "status": "success",
        "message_id": message_id,
        "sent": true,
        "ephemere": ephemere,
    }))
}

/// GET /api/chat/v2/thread/{peer}?me=
/// Fil complet entre moi et le pair — texte, images, vocaux.
pub async fn thread(req: HttpRequest, path: web::Path<String>, query: web::Query<std::collections::HashMap<String, String>>) -> HttpResponse {
    let me = query.get("me").cloned().unwrap_or_default();
    let me = me.trim();
    if me.is_empty() {
        return HttpResponse::BadRequest().json(json!({
            "status": "error",
            "message": "parametre me requis"
        }));
    }
    let claims = match auth_soi_ou_owner(&req, me) {
        Ok(c) => c,
        Err(r) => return r,
    };
    let peer_saisi = path.into_inner();
    let peer = match crate::uq_public_alias::resoudre_destinataire(&peer_saisi) {
        Some(uq) => uq,
        None => {
            return HttpResponse::NotFound().json(json!({
                "status": "error",
                "message": "Interlocuteur introuvable"
            }))
        }
    };
    crate::chat_reseau::signaler(&claims.sub);
    let lus = db().marquer_lus(me, &peer);
    let messages = db().get_messages_between(me, &peer);
    HttpResponse::Ok().json(json!({
        "status": "success",
        "peer": peer,
        "messages": messages,
        "lus_marques": lus,
        "ephemere": crate::chat_contacts::conversation_ephemere(me, &peer),
    }))
}

/// POST /api/chat/v2/lire
/// Accuse de lecture : l'expediteur voit ses messages comme lus.
pub async fn read(req: HttpRequest, body: web::Json<serde_json::Value>) -> HttpResponse {
    let user_id = body.get("user_id").and_then(|v| v.as_str()).unwrap_or("").trim();
    let peer_id = body.get("peer_id").and_then(|v| v.as_str()).unwrap_or("").trim();
    if user_id.is_empty() || peer_id.is_empty() {
        return HttpResponse::BadRequest().json(json!({
            "status": "error",
            "message": "user_id et peer_id requis"
        }));
    }
    if let Err(r) = auth_soi_ou_owner(&req, user_id) {
        return r;
    }
    let lus = db().marquer_lus(user_id, peer_id);
    HttpResponse::Ok().json(json!({ "status": "success", "lus_marques": lus }))
}

/// POST /api/chat/v2/categorie
/// Range une conversation dans une categorie (prive, famille, eglise...).
pub async fn categorie(req: HttpRequest, body: web::Json<serde_json::Value>) -> HttpResponse {
    let uq = body.get("uq").and_then(|v| v.as_str()).unwrap_or("").trim();
    let peer = body.get("peer_id").and_then(|v| v.as_str()).unwrap_or("").trim();
    let cat = body.get("categorie").and_then(|v| v.as_str()).unwrap_or("").trim();
    if uq.is_empty() || peer.is_empty() || cat.is_empty() {
        return HttpResponse::BadRequest().json(json!({
            "status": "error",
            "message": "uq, peer_id et categorie requis"
        }));
    }
    if let Err(r) = auth_soi_ou_owner(&req, uq) {
        return r;
    }
    match crate::chat_contacts::regler(uq, peer, None, None, None, None, Some(cat)) {
        Ok(c) => HttpResponse::Ok().json(json!({ "status": "success", "contact": c })),
        Err(e) => HttpResponse::BadRequest().json(json!({
            "status": "error",
            "message": e
        })),
    }
}
