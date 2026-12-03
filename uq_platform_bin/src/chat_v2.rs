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
/* Quota « inconnu » : sans amitie, contact manuel ou invitation acceptee,
 * un expediteur est limite a QUOTA_INCONNU messages par QUOTA_FENETRE_S
 * vers un meme pair. Les amis n'ont aucune limite. */
const QUOTA_INCONNU: i64 = 5;
const QUOTA_FENETRE_S: i64 = 86_400; // 24 h
/* Geolocalisation : au-dela de LOIN_KM, pas d'invitation — la discussion
 * reste cote serveur et purge automatiquement. En dessous, l'invitation
 * est simple : acceptee = limites levees. */
const LOIN_KM: f64 = 2000.0;
const TTL_LOIN_S: i64 = 7 * 86_400; // 7 jours cote serveur pour les loints

fn db() -> std::sync::Arc<Database> {
    Database::shared("uq_platform_db.json")
}

fn auth_soi_ou_owner(req: &HttpRequest, cible: &str) -> Result<crate::auth::Claims, HttpResponse> {
    crate::auth_guard::exiger_soi_ou_owner(req, cible)
}

fn auth_user(req: &HttpRequest) -> Result<crate::auth::Claims, HttpResponse> {
    crate::auth_guard::exiger_auth(req)
}

/// Photo publique d'un membre : d'abord uq_index.photo_url, sinon le
/// vrai avatar (settings.avatar_url de la base du compte).
fn photo_public(peer: &str, index: &crate::uq_index::UqIndex) -> String {
    if let Some((_, photo)) = index.pseudo_and_photo(peer) {
        if !photo.trim().is_empty() {
            return photo;
        }
    }
    crate::uq_public_alias::get_public_avatar_url(peer)
}

/// Cle publique ECDH du pair (chat_pubkey) — permet le chiffrement de
/// bout en bout cote client ; le serveur ne manipule que du ciphertext.
fn chat_key_public(peer: &str) -> String {
    crate::uq_public_alias::get_public_chat_key(peer)
}

/* ==================== INVITATIONS & RELATION ====================
 * Regle : on ne peut PAS ecrire a quelqu'un qu'on ne connait pas.
 * Il faut d'abord envoyer une invitation ; des qu'elle est acceptee,
 * la conversation s'ouvre dans les deux sens.
 * Une conversation deja existante (historique) reste toujours ouverte. */

fn ensure_invites(d: &Database) {
    if let Ok(c) = d.conn() {
        let _ = c.execute_batch(
            "CREATE TABLE IF NOT EXISTS chat_invites (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                from_uq TEXT NOT NULL,
                to_uq TEXT NOT NULL,
                status TEXT NOT NULL DEFAULT 'pending',
                created_at INTEGER NOT NULL,
                responded_at INTEGER,
                UNIQUE(from_uq, to_uq)
            );
            CREATE INDEX IF NOT EXISTS idx_chat_invites_to
                ON chat_invites (to_uq, status);",
        );
    }
}

fn now_ts() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Vrai si l'un des deux a deja ecrit a l'autre (historique = confiance etablie).
fn historique_existe(d: &Database, a: &str, b: &str) -> bool {
    if let Ok(c) = d.conn() {
        c.query_row(
            "SELECT COUNT(1) FROM chat_messages
             WHERE (sender = ?1 AND recipient = ?2)
                OR (sender = ?2 AND recipient = ?1)",
            rusqlite::params![a, b],
            |r| r.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .unwrap_or(false)
    } else {
        false
    }
}

/// Amitie = suivi accepte DANS LES DEUX SENS (followers.status = 'accepted').
/// C'est la relation qui ouvre le chat et les categories sans limite.
fn est_ami(d: &Database, a: &str, b: &str) -> bool {
    if let Ok(c) = d.conn() {
        c.query_row(
            "SELECT EXISTS(
                SELECT 1 FROM followers
                WHERE uq_follower = ?1 AND uq_followed = ?2 AND status = 'accepted'
             ) AND EXISTS(
                SELECT 1 FROM followers
                WHERE uq_follower = ?2 AND uq_followed = ?1 AND status = 'accepted'
             )",
            rusqlite::params![a, b],
            |r| r.get::<_, bool>(0),
        )
        .unwrap_or(false)
    } else {
        false
    }
}

/// Contact « manuel » = ajoute explicitement, range dans une vraie
/// categorie, ou issu d'une invitation acceptee. Les contacts crees
/// automatiquement par un message ne comptent pas.
fn est_contact_manuel(uq: &str, peer: &str) -> bool {
    crate::chat_contacts::contact(uq, peer)
        .map(|c| {
            if c.get("deleted").and_then(|v| v.as_bool()).unwrap_or(false) {
                return false;
            }
            if c.get("manuel").and_then(|v| v.as_bool()).unwrap_or(false) {
                return true;
            }
            matches!(
                c.get("categorie").and_then(|v| v.as_str()).unwrap_or("prive"),
                "famille" | "eglise" | "amis" | "clients" | "collegues" | "business"
                    | "ecole" | "association" | "voisinage"
            )
        })
        .unwrap_or(false)
}

/// Position actuelle d'un membre (table positions_actuelles, sync GPS).
fn position_uq(d: &Database, uq: &str) -> Option<(f64, f64)> {
    d.conn()
        .ok()?
        .query_row(
            "SELECT latitude, longitude FROM positions_actuelles WHERE uq = ?1",
            rusqlite::params![uq],
            |r| Ok((r.get::<_, f64>(0)?, r.get::<_, f64>(1)?)),
        )
        .ok()
}

/// Distance orthodromique en km (haversine).
fn distance_km(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (lat1, lon1) = (a.0.to_radians(), a.1.to_radians());
    let (lat2, lon2) = (b.0.to_radians(), b.1.to_radians());
    let dlat = lat2 - lat1;
    let dlon = lon2 - lon1;
    let h = (dlat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (dlon / 2.0).sin().powi(2);
    2.0 * 6_371.0 * h.sqrt().asin()
}

/// Distance entre deux membres ; None si l'un des deux n'a pas de position.
fn distance_entre(d: &Database, a: &str, b: &str) -> Option<f64> {
    match (position_uq(d, a), position_uq(d, b)) {
        (Some(pa), Some(pb)) => Some(distance_km(pa, pb)),
        _ => None,
    }
}

/// Lien fort = amitie OU contact manuel OU invitation acceptee (dans un sens).
/// Seul un lien fort leve le quota « inconnu » et ouvre les categories.
fn lien_fort(d: &Database, a: &str, b: &str) -> bool {
    est_ami(d, a, b)
        || est_contact_manuel(a, b)
        || est_contact_manuel(b, a)
        || statut_invite(d, a, b) == "accepted"
        || statut_invite(d, b, a) == "accepted"
}

/// Contact non supprime dans le carnet de `uq` vers `peer`.
fn est_contact(uq: &str, peer: &str) -> bool {
    crate::chat_contacts::contact(uq, peer)
        .map(|c| !c.get("deleted").and_then(|v| v.as_bool()).unwrap_or(false))
        .unwrap_or(false)
}

/// Statut de l'invitation directe from→to : "none"|"pending"|"accepted"|"declined".
fn statut_invite(d: &Database, from: &str, to: &str) -> String {
    ensure_invites(d);
    if let Ok(c) = d.conn() {
        c.query_row(
            "SELECT status FROM chat_invites WHERE from_uq = ?1 AND to_uq = ?2",
            rusqlite::params![from, to],
            |r| r.get::<_, String>(0),
        )
        .unwrap_or_else(|_| "none".to_string())
    } else {
        "none".to_string()
    }
}

/// La discussion est-elle permise ?
/// historique OU contact dans un sens OU invitation acceptee dans un sens.
fn peut_discuter(d: &Database, a: &str, b: &str) -> (bool, &'static str) {
    if est_ami(d, a, b) {
        return (true, "ami");
    }
    if historique_existe(d, a, b) {
        return (true, "historique");
    }
    if est_contact(a, b) || est_contact(b, a) {
        return (true, "contact");
    }
    if statut_invite(d, a, b) == "accepted" || statut_invite(d, b, a) == "accepted" {
        return (true, "invitation_acceptee");
    }
    if statut_invite(d, a, b) == "pending" {
        return (false, "invitation_envoyee");
    }
    if statut_invite(d, b, a) == "pending" {
        return (false, "invitation recue");
    }
    (false, "aucun_lien")
}

/// POST /api/chat/v2/key
/// Publie la cle publique ECDH du client (base64url, 65 octets
/// non compresse P-256). Le serveur la relaie telle quelle — elle ne
/// permet pas de lire les messages, seulement de chiffrer vers moi.
pub async fn set_key(req: HttpRequest, body: web::Json<serde_json::Value>) -> HttpResponse {
    let claims = match auth_user(&req) {
        Ok(c) => c,
        Err(r) => return r,
    };
    let uq = claims.sub.trim().to_uppercase();
    let key = body.get("public_key").and_then(|v| v.as_str()).unwrap_or("").trim();
    // P-256 non compresse : 0x04 + 64 octets = 65 octets = 88 chars base64url.
    let ok_len = key.len() >= 80 && key.len() <= 96;
    if key.is_empty() || !ok_len || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '=') {
        return HttpResponse::BadRequest().json(json!({
            "status": "error",
            "message": "Cle publique invalide (P-256 base64url attendue)"
        }));
    }
    let db_path = format!(
        "data/users/{}.db",
        uq.replace("-", "_").to_lowercase()
    );
    if !std::path::Path::new(&db_path).is_file() {
        return HttpResponse::NotFound().json(json!({"status": "error", "message": "Compte introuvable"}));
    }
    let conn = match rusqlite::Connection::open(&db_path) {
        Ok(c) => c,
        Err(_) => return HttpResponse::InternalServerError().json(json!({"status":"error","message":"DB indisponible"})),
    };
    let now = now_ts();
    let _ = conn.execute(
        "INSERT OR REPLACE INTO settings (key, value, updated_at) VALUES ('chat_pubkey', ?1, ?2)",
        rusqlite::params![key, now],
    );
    HttpResponse::Ok().json(json!({"status": "success", "published": true}))
}

/// GET /api/chat/v2/relation?me=&peer=
/// Etat de la relation : peut-on discuter ? invitation en attente ?
pub async fn relation(req: HttpRequest, query: web::Query<std::collections::HashMap<String, String>>) -> HttpResponse {
    let me = query.get("me").cloned().unwrap_or_default();
    let me = me.trim();
    if me.is_empty() {
        return HttpResponse::BadRequest().json(json!({"status":"error","message":"parametre me requis"}));
    }
    let claims = match auth_soi_ou_owner(&req, me) {
        Ok(c) => c,
        Err(r) => return r,
    };
    let peer_saisi = query.get("peer").cloned().unwrap_or_default();
    let peer = match crate::uq_public_alias::resoudre_destinataire(&peer_saisi) {
        Some(uq) => uq,
        None => {
            return HttpResponse::NotFound().json(json!({"status":"error","message":"Interlocuteur introuvable"}))
        }
    };
    let d = db();
    let (can, rel) = peut_discuter(&d, me, &peer);
    let km = distance_entre(&d, me, &peer);
    /* « aucun_lien » = inconnu et « invitation_envoyee » = invitation
     * qui traine : l'envoi reste possible sous quota (5 msg/24h,
     * verifie dans send) — le champ de saisie doit rester affiche.
     * Seule une invitation recue bloque (a traiter d'abord). */
    let can_ui = can || rel == "aucun_lien" || rel == "invitation_envoyee";
    HttpResponse::Ok().json(json!({
        "status": "success",
        "me": claims.sub,
        "peer": peer,
        "can_chat": can_ui,
        "quota_inconnu": rel == "aucun_lien" && !lien_fort(&d, me, &peer),
        "relation": rel,
        "invitation_envoyee": rel == "invitation_envoyee",
        "invitation_recue": rel == "invitation recue",
        "distance_km": km.map(|v| v.round() as i64),
        "tres_loin": km.map(|v| v > LOIN_KM).unwrap_or(false),
        "lien_fort": lien_fort(&d, me, &peer),
    }))
}

/// POST /api/chat/v2/invite
/// Envoyer une invitation de discussion. Le JWT fait foi pour l'expediteur.
pub async fn invite(req: HttpRequest, body: web::Json<serde_json::Value>) -> HttpResponse {
    let claims = match auth_user(&req) {
        Ok(c) => c,
        Err(r) => return r,
    };
    let from = claims.sub.trim().to_uppercase();
    let to_saisi = body.get("to").and_then(|v| v.as_str()).unwrap_or("").trim();
    let to = match crate::uq_public_alias::resoudre_destinataire(to_saisi) {
        Some(uq) => uq,
        None => {
            return HttpResponse::BadRequest().json(json!({"status":"error","message":"Destinataire introuvable"}))
        }
    };
    if to.eq_ignore_ascii_case(&from) {
        return HttpResponse::BadRequest().json(json!({"status":"error","message":"Impossible de s'inviter soi-meme"}));
    }
    let d = db();
    let (can, rel) = peut_discuter(&d, &from, &to);
    if can {
        return HttpResponse::Ok().json(json!({"status":"success","deja_lie": true, "relation": rel}));
    }
    /* Au-dela de 2000 km, pas d'invitation : la discussion resterait
     * « serveur seul » et purgee — le reseau a 1 USD est le seul
     * deblocage. Position inconnue = on ne bloque pas (pas de preuve). */
    if let Some(km) = distance_entre(&d, &from, &to) {
        if km > LOIN_KM {
            return HttpResponse::Forbidden().json(json!({
                "status": "error",
                "code": "TOO_FAR",
                "distance_km": km.round() as i64,
                "message": "Invitation impossible a plus de 2000 km — ajoutez ce membre au reseau (1 USD) pour debloquer la discussion."
            }));
        }
    }
    ensure_invites(&d);
    if let Ok(c) = d.conn() {
        // pending existant ou nouveau ; declined → on repasse en pending
        let _ = c.execute(
            "INSERT INTO chat_invites (from_uq, to_uq, status, created_at)
             VALUES (?1, ?2, 'pending', ?3)
             ON CONFLICT(from_uq, to_uq) DO UPDATE SET
                status = CASE WHEN chat_invites.status = 'accepted' THEN 'accepted' ELSE 'pending' END,
                responded_at = CASE WHEN chat_invites.status = 'accepted' THEN chat_invites.responded_at ELSE NULL END",
            rusqlite::params![from, to, now_ts()],
        );
    }
    HttpResponse::Ok().json(json!({
        "status": "success",
        "invitation": "pending",
        "message": "Invitation envoyee — la discussion s'ouvrira des son acceptation"
    }))
}

/// POST /api/chat/v2/invite/respond
/// Le destinataire accepte ou refuse l'invitation.
pub async fn invite_respond(req: HttpRequest, body: web::Json<serde_json::Value>) -> HttpResponse {
    let uq = body.get("uq").and_then(|v| v.as_str()).unwrap_or("").trim();
    let from = body.get("from").and_then(|v| v.as_str()).unwrap_or("").trim();
    let accept = body.get("accept").and_then(|v| v.as_bool()).unwrap_or(false);
    if uq.is_empty() || from.is_empty() {
        return HttpResponse::BadRequest().json(json!({"status":"error","message":"uq et from requis"}));
    }
    if let Err(r) = auth_soi_ou_owner(&req, uq) {
        return r;
    }
    let d = db();
    ensure_invites(&d);
    let n = if let Ok(c) = d.conn() {
        c.execute(
            "UPDATE chat_invites SET status = ?1, responded_at = ?2
             WHERE from_uq = ?3 AND to_uq = ?4 AND status = 'pending'",
            rusqlite::params![if accept { "accepted" } else { "declined" }, now_ts(), from, uq],
        ).unwrap_or(0)
    } else { 0 };
    if n == 0 {
        return HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Invitation introuvable ou deja traitee"
        }));
    }
    if accept {
        // Les deux deviennent contacts : la discussion s'ouvre.
        crate::chat_contacts::ajouter_contact(uq, from, None, None, true);
        crate::chat_contacts::ajouter_contact(from, uq, None, None, true);
    } else {
        // Refus : la conversation est rangee dans « inconnue » des deux
        // cotes — elle n'apparait que si on la cherche explicitement.
        let _ = crate::chat_contacts::regler(uq, from, None, None, None, None, Some("inconnue"));
        let _ = crate::chat_contacts::regler(from, uq, None, None, None, None, Some("inconnue"));
    }
    HttpResponse::Ok().json(json!({
        "status": "success",
        "acceptee": accept,
        "contacts_ajoutes": accept,
    }))
}

/// GET /api/chat/v2/requests?uq=
/// Invitations recues et envoyees en attente.
pub async fn requests(req: HttpRequest, query: web::Query<std::collections::HashMap<String, String>>) -> HttpResponse {
    let uq = query.get("uq").cloned().unwrap_or_default();
    let uq = uq.trim();
    if uq.is_empty() {
        return HttpResponse::BadRequest().json(json!({"status":"error","message":"parametre uq requis"}));
    }
    if let Err(r) = auth_soi_ou_owner(&req, uq) {
        return r;
    }
    let d = db();
    ensure_invites(&d);
    let mut recues = Vec::new();
    let mut envoyees = Vec::new();
    if let Ok(c) = d.conn() {
        if let Ok(mut stmt) = c.prepare(
            "SELECT from_uq, to_uq, created_at FROM chat_invites
             WHERE status = 'pending' AND (from_uq = ?1 OR to_uq = ?1)",
        ) {
            if let Ok(mut rows) = stmt.query(rusqlite::params![uq]) {
            while let Ok(Some(row)) = rows.next() {
                let from: String = row.get(0).unwrap_or_default();
                let to: String = row.get(1).unwrap_or_default();
                let ts: i64 = row.get(2).unwrap_or(0);
                let (peer, sens) = if from == uq { (to.clone(), "envoyee") } else { (from.clone(), "recue") };
                let (pseudo, _nom) = crate::uq_public_alias::get_public_identity(&peer);
                let item = json!({
                    "peer": peer,
                    "pseudo": pseudo,
                    "sens": sens,
                    "created_at": ts,
                });
                if sens == "recue" { recues.push(item); } else { envoyees.push(item); }
            }
            }
        }
    }
    HttpResponse::Ok().json(json!({
        "status": "success",
        "uq": uq,
        "recues": recues,
        "envoyees": envoyees,
        "total": recues.len() + envoyees.len(),
    }))
}

/// GET /api/chat/v2/known?uq=
/// Contacts reels : amis et abonnes (table followers, statut actif).
/// Renvoie pseudo/display/photo — le frontend n'affiche JAMAIS le
/// numero UQ en clair, seulement le pseudo public.
pub async fn known(req: HttpRequest, query: web::Query<std::collections::HashMap<String, String>>) -> HttpResponse {
    let uq = query.get("uq").cloned().unwrap_or_default();
    let uq = uq.trim();
    if uq.is_empty() {
        return HttpResponse::BadRequest().json(json!({"status":"error","message":"parametre uq requis"}));
    }
    if let Err(r) = auth_soi_ou_owner(&req, uq) {
        return r;
    }
    let d = db();
    let mut pairs: Vec<String> = Vec::new();
    if let Ok(c) = d.conn() {
        // Amis dans les deux sens : je suis follower OU followé.
        // Exclus : pending/rejected/expired (demandes en cours).
        let mut stmt = match c.prepare(
            "SELECT uq_followed FROM followers
             WHERE uq_follower = ?1
               AND COALESCE(status,'accepted') NOT IN ('pending','rejected','expired')
             UNION
             SELECT uq_follower FROM followers
             WHERE uq_followed = ?1
               AND COALESCE(status,'accepted') NOT IN ('pending','rejected','expired')",
        ) {
            Ok(s) => s,
            Err(e) => {
                return HttpResponse::InternalServerError().json(json!({
                    "status":"error","message":e.to_string()
                }))
            }
        };
        {
            let rows_res = stmt.query(rusqlite::params![uq]);
            if let Ok(mut rows) = rows_res {
                while let Ok(Some(row)) = rows.next() {
                    let p: String = row.get(0).unwrap_or_default();
                    if !p.is_empty() && !p.eq_ignore_ascii_case(uq) {
                        pairs.push(p);
                    }
                }
            }
        }
    }
    pairs.sort();
    pairs.dedup();

    let index = crate::uq_index::UqIndex::shared("uq_index.db");
    let mut membres = Vec::new();
    for peer in pairs.into_iter().take(200) {
        let (pseudo, nom) = crate::uq_public_alias::get_public_identity(&peer);
        let mut m = json!({
            "uq": peer,
            "pseudo": pseudo,
            "display": if nom.is_empty() { pseudo.clone() } else { nom },
            "photo": "",
            "en_ligne": crate::chat_reseau::actif(&peer),
        });
        m["photo"] = json!(photo_public(&peer, &index));
        m["chat_key"] = json!(chat_key_public(&peer));
        let (can, rel) = peut_discuter(&d, uq, &peer);
        m["can_chat"] = json!(can);
        m["relation"] = json!(rel);
        membres.push(m);
    }
    HttpResponse::Ok().json(json!({
        "status": "success",
        "uq": uq,
        "membres": membres,
        "total": membres.len(),
    }))
}

/// GET /api/chat/v2/notifs?uq=
/// Centre de notifications chat : invitations reçues, non-lus, demandes.
pub async fn notifs(req: HttpRequest, query: web::Query<std::collections::HashMap<String, String>>) -> HttpResponse {
    let uq = query.get("uq").cloned().unwrap_or_default();
    let uq = uq.trim();
    if uq.is_empty() {
        return HttpResponse::BadRequest().json(json!({"status":"error","message":"parametre uq requis"}));
    }
    if let Err(r) = auth_soi_ou_owner(&req, uq) {
        return r;
    }
    let d = db();
    ensure_invites(&d);

    // Invitations recus en attente (avec pseudo de l'expediteur)
    let mut invitations = Vec::new();
    // Invitations que J'AI envoyees et qui ont ete refusees : le
    // demandeur doit pouvoir proposer l'ajout au reseau (1 USD).
    let mut refusees = Vec::new();
    if let Ok(c) = d.conn() {
        if let Ok(mut stmt) = c.prepare(
            "SELECT from_uq, to_uq, created_at, responded_at, status FROM chat_invites
             WHERE (to_uq = ?1 AND status = 'pending')
                OR (from_uq = ?1 AND status = 'declined')
             ORDER BY created_at DESC",
        ) {
            if let Ok(mut rows) = stmt.query(rusqlite::params![uq]) {
                while let Ok(Some(row)) = rows.next() {
                    let from: String = row.get(0).unwrap_or_default();
                    let to: String = row.get(1).unwrap_or_default();
                    let ts: i64 = row.get(2).unwrap_or(0);
                    let status: String = row.get(4).unwrap_or_default();
                    let (pseudo, _nom) = crate::uq_public_alias::get_public_identity(&from);
                    if status == "declined" {
                        refusees.push(json!({
                            "type": "invitation_refusee",
                            "peer": to,
                            "pseudo": crate::uq_public_alias::get_public_identity(&to).0,
                            "created_at": ts,
                        }));
                    } else {
                        invitations.push(json!({
                            "type": "invitation",
                            "from": from,
                            "pseudo": pseudo,
                            "created_at": ts,
                        }));
                    }
                }
            }
        }
    }

    // Conversations avec non-lus
    let non_lus = d.non_lus_par_pair(uq);
    let mut messages_non_lus = Vec::new();
    let mut total_non_lus = 0usize;
    for (peer, n) in &non_lus {
        if *n == 0 { continue; }
        total_non_lus += n;
        let (pseudo, _nom) = crate::uq_public_alias::get_public_identity(peer);
        messages_non_lus.push(json!({
            "type": "messages",
            "peer": peer,
            "pseudo": pseudo,
            "non_lus": n,
        }));
    }

    // Signalements en attente contre ce compte : la personne peut
    // contester depuis la cloche (copie deja notifiee via
    // screen_notifications pour les autres canaux).
    let signalements = crate::chat_reports::signalements_contre(uq);
    let total_signalements = signalements.len();

    HttpResponse::Ok().json(json!({
        "status": "success",
        "uq": uq,
        "invitations": invitations,
        "invitations_refusees": refusees,
        "signalements": signalements,
        "total_signalements": total_signalements,
        "messages_non_lus": messages_non_lus,
        "total_invitations": invitations.len(),
        "total_non_lus": total_non_lus,
        "en_ligne": crate::chat_reseau::actif(uq),
    }))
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
        // Photo de profil : index d'abord, avatar du compte en repli.
        let photo = photo_public(&peer, &index);
        if !photo.is_empty() {
            c["photo"] = json!(photo);
        }
        let chat_key = chat_key_public(&peer);
        if !chat_key.is_empty() {
            c["chat_key"] = json!(chat_key);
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
    let d = db();
    let mut membres = Vec::new();
    for row in index.search_pseudos(q, limite.clamp(1, 50)) {
        let uq = row.get("uq_number").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if uq.is_empty() || uq.eq_ignore_ascii_case(&claims.sub) {
            continue;
        }
        if !visible_dans_recherche(&d, &uq, &claims.sub) {
            continue;
        }
        let photo_idx = row.get("photo_url").and_then(|v| v.as_str()).unwrap_or("");
        let photo = if photo_idx.trim().is_empty() {
            photo_public(&uq, &index)
        } else {
            photo_idx.to_string()
        };
        membres.push(json!({
            "uq": uq,
            "pseudo": row.get("pseudo").and_then(|v| v.as_str()).unwrap_or(""),
            "display": row.get("display").and_then(|v| v.as_str()).unwrap_or(""),
            "photo": photo,
            "ville": row.get("ville_actuelle").and_then(|v| v.as_str()).unwrap_or(""),
            "emploi": row.get("emploi").and_then(|v| v.as_str()).unwrap_or(""),
            "kyc": row.get("verified").and_then(|v| v.as_bool()).unwrap_or(false),
            "en_ligne": crate::chat_reseau::actif(&uq),
            "chat_key": chat_key_public(&uq),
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

/// Visibilite dans la recherche : le reglage `search_visibility` du compte
/// CIBLE s'applique au spectateur. Modes : all | none | friends |
/// all_except | friends_except (exceptions = CSV de UQ dans
/// `search_exceptions`). Defaut : visible par tous.
fn visible_dans_recherche(d: &Database, cible: &str, viewer: &str) -> bool {
    let db_path = format!(
        "data/users/{}.db",
        cible.replace("-", "_").to_lowercase()
    );
    let Ok(conn) = rusqlite::Connection::open(&db_path) else {
        return true;
    };
    let lire = |key: &str| -> String {
        conn.query_row(
            "SELECT value FROM settings WHERE key = ?1",
            rusqlite::params![key],
            |r| r.get::<_, String>(0),
        )
        .unwrap_or_default()
    };
    let mode = lire("search_visibility");
    let mode = if mode.trim().is_empty() { "all" } else { mode.trim() };
    let exceptions = lire("search_exceptions");
    let sauf = exceptions
        .split(',')
        .any(|e| !e.trim().is_empty() && e.trim().eq_ignore_ascii_case(viewer));
    match mode {
        "none" => false,
        "friends" => est_ami(d, cible, viewer),
        "all_except" => !sauf,
        "friends_except" => est_ami(d, cible, viewer) && !sauf,
        _ => true,
    }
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

    // Lien fort (amitie, contact manuel, invitation acceptee) : pas de
    // quota. Sinon, l'expediteur « inconnu » est limite — anti-spam.
    let d = db();
    let (can, rel) = peut_discuter(&d, &sender, &recipient);
    /* Seule une invitation RECUE bloque l'envoi (il faut d'abord repondre).
     * « invitation_envoyee » et « aucun_lien » passent sous le quota
     * « inconnu » : l'invitation qui traine ne doit pas empecher
     * d'ecrire — elle reste en attente en parallele. */
    if !can && rel != "aucun_lien" && rel != "invitation_envoyee" {
        let code = if rel == "invitation_envoyee" { "INVITE_PENDING" } else { "INVITE_REQUIRED" };
        return HttpResponse::Forbidden().json(json!({
            "status": "error",
            "code": code,
            "relation": rel,
            "message": if rel == "invitation_envoyee" {
                "Invitation deja envoyee — en attente d'acceptation"
            } else if rel == "invitation recue" {
                "Cette personne vous a invite : repondez d'abord"
            } else {
                "Envoyez d'abord une invitation pour discuter avec ce membre"
            }
        }));
    }
    // « aucun_lien » ou simple historique sans lien fort : quota « inconnu ».
    let fort = lien_fort(&d, &sender, &recipient);
    if !fort {
        let depuis = now_ts() - QUOTA_FENETRE_S;
        let envoyes = d
            .conn()
            .ok()
            .and_then(|c| {
                c.query_row(
                    "SELECT COUNT(1) FROM chat_messages
                     WHERE sender = ?1 AND recipient = ?2 AND timestamp > ?3",
                    rusqlite::params![sender, recipient, depuis],
                    |r| r.get::<_, i64>(0),
                )
                .ok()
            })
            .unwrap_or(0);
        if envoyes >= QUOTA_INCONNU {
            return HttpResponse::Forbidden().json(json!({
                "status": "error",
                "code": "QUOTA_INCONNU",
                "message": "Limite atteinte : les membres non-amis sont limites a 5 messages par jour. Envoyez une demande d'amitie pour continuer."
            }));
        }
    }

    // Le pair devient contact du destinateur a la reception du premier
    // message (miroir de la regle v1 : l'expediteur non, le fil oui).
    /* Discussions « lointaines » sans lien fort : le message vit cote
     * serveur puis purge automatiquement (7 j) — sauf si le reseau a
     * 1 USD establish un lien. */
    let tres_loin = !fort
        && distance_entre(&d, &sender, &recipient)
            .map(|km| km > LOIN_KM)
            .unwrap_or(false);
    let ephemere = crate::chat_contacts::conversation_ephemere(&sender, &recipient);
    let message_id = db().send_message_complet(
        &sender, &recipient, &content,
        image.as_deref(), audio.as_deref(), ephemere,
        if tres_loin { Some(TTL_LOIN_S) } else { None },
    );
    // Contact automatique (non manuel) : ne cree pas de « lien fort ».
    crate::chat_contacts::ajouter_contact(&recipient, &sender, None, None, false);
    crate::chat_contacts::ajouter_contact(&sender, &recipient, None, None, false);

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
    // Relais pur : une fois le fil livre a l'appareil, le serveur
    // oublie les messages recus — ils vivent en local desormais.
    // (Uniquement pour le titulaire du JWT : un owner qui consulte
    // le fil de quelqu'un d'autre ne doit rien purger.)
    if me.eq_ignore_ascii_case(&claims.sub) {
        db().purge_recus(me, &peer);
    }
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
