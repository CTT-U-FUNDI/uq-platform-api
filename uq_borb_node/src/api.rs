// ====================
// 🌐 API HTTP DU NŒUD BORB
// ====================
//
// « Le réel est sur le net ; les téléphones sont des miroirs. »
//
// Cette API expose le nœud aux wallets (APK, PC wallet, gadgets OTG) :
// - GET  /sante              → santé + invariant 40 Md
// - GET  /taux               → moteur de taux live + observations par bande
// - GET  /taux/live          → taux USD simple pour affichage
// - GET  /solde/{uq}         → solde BORB d'un wallet
// - GET  /bande/{n}/txs      → journal d'une bande (sync)
// - POST /tx/import          → importe une tx signée (anti-rejeu + signature)
//
// Toutes les réponses sont JSON. Les tx exigent une signature Ed25519
// valide — la clé du wallet reste sur l'appareil, jamais ici.
//
// ====================

use std::io::Read;
use std::sync::{Arc, Mutex};
use std::thread;

use serde_json::json;
use tiny_http::{Response, Server, StatusCode};

use crate::block_orb::TxBorb;
use crate::human;
use crate::noeud::BorbNode;

/// Page wallet autonome (HTML embarqué — aucun fichier externe requis).
const WALLET_HTML: &str = include_str!("wallet.html");

/// App wallet React (Vite build → src/wallet_app, embarquée par build.rs).
/// index.html + assets hashés ; la table est générée dans OUT_DIR.
mod wallet_app_gen {
    include!(concat!(env!("OUT_DIR"), "/wallet_app.rs"));
}
use wallet_app_gen::FILES as WALLET_APP_FILES;

fn wallet_app_mime(chemin: &str) -> &'static str {
    if chemin.ends_with(".js") {
        "application/javascript; charset=utf-8"
    } else if chemin.ends_with(".css") {
        "text/css; charset=utf-8"
    } else if chemin.ends_with(".html") {
        "text/html; charset=utf-8"
    } else if chemin.ends_with(".svg") {
        "image/svg+xml"
    } else if chemin.ends_with(".webmanifest") || chemin.ends_with(".json") {
        "application/json"
    } else {
        "application/octet-stream"
    }
}

/// Ancienne page wallet vanilla — fallback tant que React n'est pas à parité.
fn servir_wallet_legacy() -> Response<std::io::Cursor<Vec<u8>>> {
    let cle = std::env::var("BORB_API_KEY").unwrap_or_default();
    let html = WALLET_HTML.replace("__BORB_API_KEY__", &cle);
    let mut r = Response::from_string(html)
        .with_status_code(StatusCode(200))
        .with_header(
            tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..])
                .unwrap(),
        );
    r.add_header(cors());
    // no-store : la page contient la clé API injectée — le navigateur
    // ne doit JAMAIS resservir une version périmée depuis son cache.
    r.add_header(
        tiny_http::Header::from_bytes(&b"Cache-Control"[..], &b"no-store, must-revalidate"[..])
            .unwrap(),
    );
    r
}

fn servir_wallet_app(chemin: &str) -> Option<Response<std::io::Cursor<Vec<u8>>>> {
    // index.html à la racine, sinon lookup exact dans la table embarquée.
    let rel = if chemin.is_empty() { "index.html" } else { chemin };
    let entry = WALLET_APP_FILES.iter().find(|(p, _)| *p == rel)?;
    let corps: Vec<u8> = if rel == "index.html" {
        // Injection serveur de BORB_API_KEY (comme wallet.html legacy).
        let cle = std::env::var("BORB_API_KEY").unwrap_or_default();
        // Ne remplacer que la VALEUR quotée — pas le nom de propriété
        // window.__BORB_API_KEY__ (sinon on obtient window.="";).
        let html = String::from_utf8_lossy(entry.1)
            .replace("\"__BORB_API_KEY__\"", &format!("\"{}\"", cle));
        html.into_bytes()
    } else {
        entry.1.to_vec()
    };
    let mut r = Response::from_data(corps)
        .with_status_code(StatusCode(200))
        .with_header(
            tiny_http::Header::from_bytes(
                &b"Content-Type"[..],
                wallet_app_mime(rel).as_bytes(),
            )
            .unwrap(),
        );
    r.add_header(cors());
    if rel == "index.html" {
        // Jamais de cache sur l'entrypoint (clé API injectée).
        r.add_header(
            tiny_http::Header::from_bytes(&b"Cache-Control"[..], &b"no-store, must-revalidate"[..])
                .unwrap(),
        );
    } else {
        // Les assets sont hashés → cache immutable safe.
        r.add_header(
            tiny_http::Header::from_bytes(
                &b"Cache-Control"[..],
                &b"public, max-age=31536000, immutable"[..],
            )
            .unwrap(),
        );
    }
    Some(r)
}

/// Libs crypto embarquées : le wallet fonctionne même si le CDN tombe.
/// nacl.min.js = TweetNaCl (Ed25519 pur JS) ; english.txt = wordlist BIP39.
const NACL_JS: &[u8] = include_bytes!("vendor/nacl.min.js");
const BIP39_EN: &[u8] = include_bytes!("vendor/english.txt");
const QR_JS: &[u8] = include_bytes!("vendor/qrcode.min.js");

/// PWA : manifest + service worker + icône (installable sur Android).
const MANIFEST: &[u8] = include_bytes!("pwa/manifest.webmanifest");
const SW_JS: &[u8] = include_bytes!("pwa/sw.js");
const ICON_SVG: &[u8] = include_bytes!("pwa/wallet-icon.svg");

/// Démarre l'API HTTP dans un thread dédié.
/// `noeud` est partagé : l'API verrouille pour chaque requête.
/// Retourne le handle du thread (join à l'arrêt).
pub fn demarrer(noeud: Arc<Mutex<BorbNode>>, adresse: &str) -> Result<thread::JoinHandle<()>, String> {
    let server = Server::http(adresse).map_err(|e| format!("API_BIND: {}", e))?;
    println!("[borb-api] écoute sur http://{}", adresse);
    Ok(thread::spawn(move || {
        for mut req in server.incoming_requests() {
            let mut noeud = match noeud.lock() {
                Ok(n) => n,
                Err(_) => continue,
            };
            let (method, url) = (req.method().to_string(), req.url().to_string());
            let reponse = router(&mut noeud, &method, &url, &mut req);
            let _ = req.respond(reponse);
        }
    }))
}

fn json_reponse(code: u16, corps: serde_json::Value) -> Response<std::io::Cursor<Vec<u8>>> {
    let mut r = Response::from_string(serde_json::to_string(&corps).unwrap_or_default())
        .with_status_code(StatusCode(code))
        .with_header(
            tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..])
                .unwrap(),
        );
    r.add_header(
        tiny_http::Header::from_bytes(&b"Access-Control-Allow-Origin"[..], &b"*"[..]).unwrap(),
    );
    r
}

fn cors() -> tiny_http::Header {
    tiny_http::Header::from_bytes(&b"Access-Control-Allow-Origin"[..], &b"*"[..]).unwrap()
}

fn ok(v: serde_json::Value) -> Response<std::io::Cursor<Vec<u8>>> {
    json_reponse(200, v)
}

fn err(code: u16, msg: &str) -> Response<std::io::Cursor<Vec<u8>>> {
    json_reponse(code, json!({ "status": "error", "message": msg }))
}

/// Vrai si la requête porte le token admin (env BORB_ADMIN_TOKEN).
/// Protège le provisionnement des comptes — réservé à la plateforme UQ.
fn admin_ok(req: &tiny_http::Request) -> bool {
    let want = std::env::var("BORB_ADMIN_TOKEN").unwrap_or_default();
    if want.is_empty() {
        return false;
    }
    req.headers().iter().any(|h| {
        h.field.equiv("X-Admin-Token") && h.value.as_str() == want
    })
}

/// Vrai si la requête porte la clé API valide (env BORB_API_KEY).
/// Protège les endpoints sensibles — wallet et app UQZ uniquement.
fn api_key_ok(req: &tiny_http::Request) -> bool {
    let want = std::env::var("BORB_API_KEY").unwrap_or_default();
    if want.is_empty() {
        return false; // Pas de clé configurée = refusé
    }
    req.headers().iter().any(|h| {
        (h.field.equiv("X-API-Key") || h.field.equiv("Authorization")) && {
            let val = h.value.as_str();
            val == want || val.strip_prefix("Bearer ").map(|t| t == want).unwrap_or(false)
        }
    })
}

/// Endpoints publics (pas d'auth requise)
fn is_public_endpoint(segments: &[&str]) -> bool {
    matches!(segments, [] | ["sante"] | ["wallet"] | ["wallet-assets", ..] | ["wallet-legacy"] | ["taux"] | ["taux", "live"] | ["vendor", ..] | ["pwa", ..] | ["sw.js"] | ["manifest.webmanifest"] | ["manifest.json"] | ["wallet-icon.svg"])
}

/// Routeur minimal : méthode + chemin → handler.
fn router(
    noeud: &mut BorbNode,
    method: &str,
    url: &str,
    req: &mut tiny_http::Request,
) -> Response<std::io::Cursor<Vec<u8>>> {
    let (chemin, query) = url.split_once('?').unwrap_or((url, ""));
    let segments: Vec<&str> = chemin.trim_matches('/').split('/').filter(|s| !s.is_empty()).collect();

    // Preflight CORS : le navigateur l'exige avant toute requête cross-origin
    // avec Content-Type: application/json (sinon "Failed to fetch").
    if method == "OPTIONS" {
        let r = Response::from_string("")
            .with_status_code(StatusCode(204))
            .with_header(cors())
            .with_header(
                tiny_http::Header::from_bytes(
                    &b"Access-Control-Allow-Methods"[..],
                    &b"GET, POST, OPTIONS"[..],
                )
                .unwrap(),
            )
            .with_header(
                tiny_http::Header::from_bytes(
                    &b"Access-Control-Allow-Headers"[..],
                    &b"Content-Type, X-Admin-Token, X-API-Key, Authorization, X-Human-Pass, X-Mot-Signature"[..],
                )
                .unwrap(),
            );
        return r;
    }

    // AUTH : endpoints sensibles exigent clé API ou token admin.
    // Le token admin (plateforme UQ) est un canal de confiance à part :
    // sans ce bypass, /compte/provisionner répondait 401 et les comptes
    // UQ n'étaient jamais provisionnés sur le nœud.
    // GET /compte/{uq} est PUBLIC : info ledger en lecture seule
    // (solde + clé publique) — nécessaire à la connexion wallet même
    // si le navigateur sert une page périmée sans clé injectée.
    // Les écritures (/compte/ouvrir, /compte/provisionner) restent protégées.
    let lecture_compte_publique = method == "GET"
        && segments.len() == 2
        && segments[0] == "compte"
        && segments[1] != "ouvrir"
        && segments[1] != "provisionner";
    // /human/* est PUBLIC : c'est la porte anti-robot — elle doit être
    // accessible AVANT toute authentification (sinon un client sans clé
    // ne peut jamais prouver qu'il est humain).
    let defi_publique = segments.len() == 2 && segments[0] == "human";
    if !is_public_endpoint(&segments)
        && !lecture_compte_publique
        && !defi_publique
        && !api_key_ok(req)
        && !admin_ok(req)
    {
        return err(401, "CLE_API_REQUISE: header X-API-Key ou Authorization: Bearer <key>");
    }

    match (method, segments.as_slice()) {
        // ---- Défi humain (scène numérotée) — anti-robot ----
        ("POST", ["human", "begin"]) => {
            let mut buf = String::new();
            let _ = req.as_reader().read_to_string(&mut buf);
            // v2 = défis multi-types (couleur, comptage) ; absent = legacy
            let v2 = serde_json::from_str::<serde_json::Value>(&buf)
                .ok()
                .and_then(|v| v.get("v").and_then(|x| x.as_u64()))
                == Some(2);
            ok(human::begin(v2))
        }
        ("POST", ["human", "verify"]) => {
            let mut buf = String::new();
            let _ = req.as_reader().read_to_string(&mut buf);
            let v: serde_json::Value = serde_json::from_str(&buf).unwrap_or(json!({}));
            let jeton = v.get("jeton").and_then(|j| j.as_str()).unwrap_or("");
            let choix = v.get("choix").and_then(|c| c.as_u64());
            ok(human::verify(jeton, choix))
        }
        // ---- Racine : infos service ----
        ("GET", []) => ok(json!({
            "service": "uq_borb_node",
            "status": "ok",
            "docs": ["/sante", "/taux", "/taux/live", "/solde/{uq}", "/bande/{n}/txs", "POST /tx/import"],
        })),

        // ---- Santé ----
        ("GET", ["sante"]) => ok(json!({
            "status": "ok",
            "service": "uq_borb_node",
            "hauteur": noeud.hauteur(),
            "invariant_40md": noeud.verifier_invariant(),
            "tx_vues": noeud.tx_vues_count(),
            "taux_live_usd": noeud.taux_live_usd(),
        })),

        // ---- État complet : push vers nœuds secondaires (Android/LAN) ----
        ("GET", ["etat"]) => match serde_json::to_value(noeud.snapshot()) {
            Ok(v) => ok(v),
            Err(e) => err(500, &e.to_string()),
        },

        // ---- Auto-régulation des cases ----
        ("POST", ["regulation"]) => {
            if !admin_ok(req) {
                return err(403, "ADMIN_REQUIS");
            }
            match noeud.auto_regulation() {
                Ok(resultat) => ok(resultat),
                Err(e) => err(500, &e),
            }
        }
        ("GET", ["regulation", "status"]) => {
            ok(json!({
                "requis": noeud.regulation_requise(),
                "dernier_cycle": noeud.dernier_cycle_regulation(),
            }))
        }

        // ---- Taux live ----
        ("GET", ["taux"]) => ok(noeud.exporter_taux()),
        ("GET", ["taux", "live"]) => ok(json!({
            "taux_micro": noeud.taux_live_micro(),
            "taux_usd": noeud.taux_live_usd(),
        })),

        // ---- Solde wallet ----
        ("GET", ["solde", uq]) => {
            let solde = noeud.solde(uq);
            match solde {
                Some(s) => ok(json!({
                    "uq": uq,
                    "solde_femto": s.to_string(),
                    "solde_borb": s as f64 / 1e15,
                    "bande": noeud.bande_de(uq),
                })),
                None => err(404, &format!("WALLET_INCONNU: {}", uq)),
            }
        }

        // ---- Journal d'une bande (sync) ----
        ("GET", ["bande", n, "txs"]) => {
            let Ok(bande) = n.parse::<usize>() else {
                return err(400, "BANDE_INVALIDE");
            };
            if bande >= crate::bandes::NB_BANDES {
                return err(400, "BANDE_INVALIDE");
            }
            let txs = noeud.exporter_bande(bande);
            ok(json!({ "bande": bande, "count": txs.len(), "txs": txs }))
        }

        // ---- Libs crypto du wallet (auto-hébergées) ----
        ("GET", ["vendor", "nacl.min.js"]) => {
            let mut r = Response::from_data(NACL_JS.to_vec())
                .with_status_code(StatusCode(200))
                .with_header(
                    tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/javascript"[..])
                        .unwrap(),
                );
            r.add_header(
                tiny_http::Header::from_bytes(&b"Access-Control-Allow-Origin"[..], &b"*"[..]).unwrap(),
            );
            return r;
        }
        ("GET", ["vendor", "qrcode.min.js"]) => {
            let mut r = Response::from_data(QR_JS.to_vec())
                .with_status_code(StatusCode(200))
                .with_header(
                    tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/javascript"[..])
                        .unwrap(),
                );
            r.add_header(cors());
            return r;
        }
        ("GET", ["vendor", "english.txt"]) => {
            let mut r = Response::from_data(BIP39_EN.to_vec())
                .with_status_code(StatusCode(200))
                .with_header(
                    tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"text/plain; charset=utf-8"[..])
                        .unwrap(),
                );
            r.add_header(
                tiny_http::Header::from_bytes(&b"Access-Control-Allow-Origin"[..], &b"*"[..]).unwrap(),
            );
            return r;
        }

        // ---- PWA : manifest / service worker / icône ----
        ("GET", ["manifest.webmanifest"]) | ("GET", ["manifest.json"]) => {
            let mut r = Response::from_data(MANIFEST.to_vec())
                .with_status_code(StatusCode(200))
                .with_header(
                    tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/manifest+json"[..])
                        .unwrap(),
                );
            r.add_header(cors());
            return r;
        }
        ("GET", ["sw.js"]) => {
            let mut r = Response::from_data(SW_JS.to_vec())
                .with_status_code(StatusCode(200))
                .with_header(
                    tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/javascript"[..])
                        .unwrap(),
                );
            r.add_header(cors());
            return r;
        }
        ("GET", ["wallet-icon.svg"]) => {
            let mut r = Response::from_data(ICON_SVG.to_vec())
                .with_status_code(StatusCode(200))
                .with_header(
                    tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"image/svg+xml"[..])
                        .unwrap(),
                );
            r.add_header(cors());
            return r;
        }

        // ---- Assets de l'app React (chemins relatifs au build Vite) ----
        ("GET", ["wallet-assets", chemin @ ..]) => {
            let rel = chemin.join("/");
            return match servir_wallet_app(&rel) {
                Some(r) => r,
                None => err(404, "ASSET_INCONNU"),
            };
        }

        // ---- Wallet React (nouvelle app) — /wallet ----
        // L'ancienne version vanilla reste accessible sur /wallet-legacy.
        ("GET", ["wallet"]) => {
            if query.contains("legacy=1") {
                return servir_wallet_legacy();
            }
            return match servir_wallet_app("") {
                Some(r) => r,
                None => servir_wallet_legacy(), // fallback si dist absent
            };
        }

        // ---- Wallet legacy (vanilla, fallback) ----
        ("GET", ["wallet-legacy"]) => servir_wallet_legacy(),

        // ---- Info compte ----
        // GET /compte/{uq}/cle — clé publique enregistrée (admin uniquement).
        // La plateforme UQ s'en sert pour vérifier les signatures compte
        // (ex. appairage device 2FA) : uq_index ne stocke qu'un placeholder.
        ("GET", ["compte", uq, "cle"]) => {
            if !admin_ok(req) {
                return err(403, "ADMIN_REQUIS");
            }
            match noeud.cle_publique(uq) {
                Some(vk) => ok(json!({
                    "uq": uq,
                    "cle_publique": hex::encode(vk),
                })),
                None => err(404, &format!("CLE_INCONNUE: {}", uq)),
            }
        }
        ("GET", ["compte", uq]) => ok(noeud.compte_info(uq)),

        // ---- Provisionner un compte shell (plateforme UQ uniquement) ----
        // POST /compte/provisionner  {"uq":"UQ-xxx"}  + header X-Admin-Token
        ("POST", ["compte", "provisionner"]) => {
            if !admin_ok(req) {
                return err(403, "ADMIN_REQUIS: provisionnement réservé à la plateforme UQ");
            }
            let mut buf = String::new();
            if req.as_reader().read_to_string(&mut buf).is_err() {
                return err(400, "CORPS_ILLISIBLE");
            }
            let v: serde_json::Value = match serde_json::from_str(&buf) {
                Ok(v) => v,
                Err(e) => return err(400, &format!("JSON_INVALIDE: {}", e)),
            };
            let uq = v.get("uq").and_then(|x| x.as_str()).unwrap_or("");
            if uq.is_empty() {
                return err(400, "UQ_REQUIS");
            }
            match noeud.provisionner_compte(uq) {
                Ok(()) => ok(json!({ "status": "compte_provisionne", "uq": uq })),
                Err(e) => err(422, &e),
            }
        }

        // ---- Ouvrir/rattacher une clé sur un compte provisionné ----
        // Le compte doit exister (provisionné par la plateforme UQ) —
        // sinon le endpoint refuse, sauf avec le token admin.
        ("POST", ["compte", "ouvrir"]) => {
            // Création de compte = cible n°1 des bots : défi humain exigé.
            if !human::pass_ok(req) {
                return err(403, "DEFI_HUMAIN_REQUIS: POST /human/begin puis /human/verify, header X-Human-Pass");
            }
            let mut buf = String::new();
            if req.as_reader().read_to_string(&mut buf).is_err() {
                return err(400, "CORPS_ILLISIBLE");
            }
            let v: serde_json::Value = match serde_json::from_str(&buf) {
                Ok(v) => v,
                Err(e) => return err(400, &format!("JSON_INVALIDE: {}", e)),
            };
            let uq = v.get("uq").and_then(|x| x.as_str()).unwrap_or("");
            if uq.is_empty() {
                return err(400, "UQ_REQUIS");
            }
            // Un compte BORB ne se crée que via la plateforme UQ
            // (/compte/provisionner). L'admin peut forcer pour tests.
            if !noeud.compte_existe(uq) && !admin_ok(req) {
                return err(403, "COMPTE_A_PROVISIONNER: ce compte UQ n'a pas de wallet BORB — inscrivez-vous d'abord sur UQ");
            }
            let vk_hex = v.get("cle_publique").and_then(|x| x.as_str()).unwrap_or("");
            let solde_femto = v
                .get("solde_femto")
                .and_then(|x| x.as_str().map(|s| s.to_string()).or_else(|| x.as_u64().map(|n| n.to_string())))
                .and_then(|s| s.parse::<u128>().ok())
                .unwrap_or(0);
            let vk_bytes = match hex::decode(vk_hex) {
                Ok(b) => b,
                Err(_) => return err(400, "CLE_PUBLIQUE_INVALIDE"),
            };
            let vk: [u8; 32] = match vk_bytes.try_into() {
                Ok(a) => a,
                Err(_) => return err(400, "CLE_PUBLIQUE_32_OCTETS_REQUIS"),
            };
            // Défi-mot : 24 pubkeys dérivées de la phrase (optionnel —
            // les anciens clients sans mots_preuve gardent l'ancien flux).
            let mots_preuve: Vec<[u8; 32]> = v
                .get("mots_preuve")
                .and_then(|x| x.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|h| h.as_str())
                        .filter_map(|h| hex::decode(h).ok())
                        .filter_map(|b| <[u8; 32]>::try_from(b.as_slice()).ok())
                        .collect()
                })
                .unwrap_or_default();
            let a_mots = mots_preuve.len() == 24;
            match noeud.ouvrir_compte(uq, vk, solde_femto) {
                Ok(()) => {
                    if a_mots {
                        noeud.enregistrer_mots_preuve(uq, mots_preuve);
                    }
                    ok(json!({
                        "status": "compte_ouvert",
                        "uq": uq,
                        "solde_femto": solde_femto.to_string(),
                        "defi_mot": a_mots,
                    }))
                }
                Err(e) => err(422, &e),
            }
        }

        // ---- Défi-mot : tire un index de mot non encore utilisé ----
        ("POST", ["tx", "defi-mot"]) => {
            let mut buf = String::new();
            if req.as_reader().read_to_string(&mut buf).is_err() {
                return err(400, "CORPS_ILLISIBLE");
            }
            let v: serde_json::Value = match serde_json::from_str(&buf) {
                Ok(v) => v,
                Err(e) => return err(400, &format!("JSON_INVALIDE: {}", e)),
            };
            let uq = v.get("uq").and_then(|x| x.as_str()).unwrap_or("");
            if uq.is_empty() {
                return err(400, "UQ_REQUIS");
            }
            match noeud.defi_mot(uq) {
                Some((index, message)) => ok(json!({
                    "status": "success",
                    "requis": true,
                    "index": index,
                    "message": message,
                })),
                None => ok(json!({ "status": "success", "requis": false })),
            }
        }

        // ---- Préparer une tx à signer côté client ----
        ("POST", ["tx", "preparer"]) => {
            // Création de tx = route sensible : défi humain exigé
            // (la transformation wallet offline passe par ici).
            if !human::pass_ok(req) {
                return err(403, "DEFI_HUMAIN_REQUIS: POST /human/begin puis /human/verify, header X-Human-Pass");
            }
            let mut buf = String::new();
            if req.as_reader().read_to_string(&mut buf).is_err() {
                return err(400, "CORPS_ILLISIBLE");
            }
            let v: serde_json::Value = match serde_json::from_str(&buf) {
                Ok(v) => v,
                Err(e) => return err(400, &format!("JSON_INVALIDE: {}", e)),
            };
            let from = v.get("from").and_then(|x| x.as_str()).unwrap_or("");
            let to = v.get("to").and_then(|x| x.as_str()).unwrap_or("");
            let montant_str = v.get("montant_femto").and_then(|x| x.as_str()).unwrap_or("0");
            let montant_femto: u128 = montant_str.parse().unwrap_or(0);
            let frais_femto: u128 = v
                .get("frais_femto")
                .and_then(|x| x.as_str())
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
            if from.is_empty() || to.is_empty() || montant_femto == 0 {
                return err(400, "CHAMPS_MANQUANTS: from, to, montant_femto");
            }
            let tx = noeud.preparer_tx(from, to, crate::montant::MontantBorb(montant_femto), frais_femto);
            // Message canonique à signer — identique à cles::message_tx
            let message = format!(
                "UQ_BORB_TX_V1|{}|{}|{}|{}|{}|{}|{}",
                tx.borb_id, tx.from_uq, tx.to_uq, tx.amount, tx.fee, tx.seq, tx.timestamp
            );
            ok(json!({
                "tx": tx,
                "message": message,
            }))
        }

        // ---- Import d'une tx signée ----
        ("POST", ["tx", "import"]) => {
            // Écriture ledger = double verrou : défi humain PUIS
            // défi-mot 24 mots (si le compte a déclaré ses preuves).
            if !human::pass_ok(req) {
                return err(403, "DEFI_HUMAIN_REQUIS: POST /human/begin puis /human/verify, header X-Human-Pass");
            }
            let mut buf = String::new();
            if req.as_reader().read_to_string(&mut buf).is_err() {
                return err(400, "CORPS_ILLISIBLE");
            }
            let tx: TxBorb = match serde_json::from_str(&buf) {
                Ok(t) => t,
                Err(e) => return err(400, &format!("TX_INVALIDE: {}", e)),
            };
            // Défi-mot : si le compte a déclaré ses 24 preuves, la tx exige
            // une signature du défi en cours (header X-Mot-Signature).
            if noeud.a_defi_mot(&tx.from_uq) {
                let sig = req
                    .headers()
                    .iter()
                    .find(|h| h.field.equiv("X-Mot-Signature"))
                    .map(|h| h.value.as_str().to_string())
                    .unwrap_or_default();
                if sig.is_empty() {
                    return err(403, "DEFI_MOT_REQUIS: POST /tx/defi-mot puis header X-Mot-Signature");
                }
                if let Err(e) = noeud.verifier_defi_mot(&tx.from_uq, &sig) {
                    return err(403, &e);
                }
            }
            match noeud.importer_tx(&tx) {
                Ok(evincee) => ok(json!({
                    "status": "appliquee",
                    "borb_id": tx.borb_id,
                    "evincee": evincee.map(|t| t.borb_id),
                    "hauteur": noeud.hauteur(),
                })),
                Err(e) => err(422, &e),
            }
        }

        // ---- Carnet d'ordre : pays africains ----
        ("GET", ["pays"]) => ok(noeud.carnet_pays()),

        // ---- Carnet d'ordre : consultation ----
        // GET /ordres?cote=achat|vente&pays=CI&uq=UQ-xxx
        ("GET", ["ordres"]) => {
            let params: std::collections::HashMap<&str, &str> = query
                .split('&')
                .filter_map(|kv| kv.split_once('='))
                .collect();
            if let Some(uq) = params.get("uq") {
                let ordres = noeud.carnet_de(uq);
                return ok(json!({ "uq": uq, "count": ordres.len(), "ordres": ordres }));
            }
            let cote = params.get("cote").copied();
            let pays = params.get("pays").copied();
            let ordres = noeud.carnet_list(cote, pays);
            ok(json!({ "count": ordres.len(), "ordres": ordres }))
        }

        // ---- Carnet d'ordre : création ----
        ("POST", ["ordres"]) => {
            // Publication d'offre = création : défi humain exigé.
            if !human::pass_ok(req) {
                return err(403, "DEFI_HUMAIN_REQUIS: POST /human/begin puis /human/verify, header X-Human-Pass");
            }
            let mut buf = String::new();
            if req.as_reader().read_to_string(&mut buf).is_err() {
                return err(400, "CORPS_ILLISIBLE");
            }
            let v: serde_json::Value = match serde_json::from_str(&buf) {
                Ok(v) => v,
                Err(e) => return err(400, &format!("JSON_INVALIDE: {}", e)),
            };
            let get_str = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("");
            let uq = get_str("uq");
            let cote = get_str("cote");
            let devise = get_str("devise");
            let pays = get_str("pays");
            let montant_femto: u128 = get_str("montant_femto")
                .parse()
                .or_else(|_| {
                    v.get("montant_femto")
                        .and_then(|x| x.as_u64())
                        .map(|n| n as u128)
                        .ok_or(())
                })
                .unwrap_or(0);
            let montant_especes: u128 = get_str("montant_especes")
                .parse()
                .unwrap_or(0);
            if uq.is_empty() || cote.is_empty() || montant_femto == 0 || montant_especes == 0 {
                return err(400, "CHAMPS_MANQUANTS: uq, cote, montant_femto, montant_especes");
            }
            match noeud.creer_ordre(uq, cote, montant_femto, montant_especes, devise, pays) {
                Ok(o) => ok(json!({ "status": "ordre_cree", "ordre": o })),
                Err(e) => err(422, &e),
            }
        }

        // ---- Carnet d'ordre : pourvoi par un agent ----
        ("POST", ["ordre", "pourvoir"]) => {
            if !human::pass_ok(req) {
                return err(403, "DEFI_HUMAIN_REQUIS: POST /human/begin puis /human/verify, header X-Human-Pass");
            }
            let mut buf = String::new();
            if req.as_reader().read_to_string(&mut buf).is_err() {
                return err(400, "CORPS_ILLISIBLE");
            }
            let v: serde_json::Value = match serde_json::from_str(&buf) {
                Ok(v) => v,
                Err(e) => return err(400, &format!("JSON_INVALIDE: {}", e)),
            };
            let id = v.get("ordre_id").and_then(|x| x.as_str()).unwrap_or("");
            let code = v.get("code").and_then(|x| x.as_str()).unwrap_or("");
            let agent = v.get("agent_uq").and_then(|x| x.as_str()).unwrap_or("");
            if id.is_empty() || code.is_empty() || agent.is_empty() {
                return err(400, "CHAMPS_MANQUANTS: ordre_id, code, agent_uq");
            }
            match noeud.pourvoir_ordre(id, code, agent) {
                Ok(o) => ok(json!({ "status": "pourvu", "ordre": o })),
                Err(e) => err(422, &e),
            }
        }

        // ---- Carnet d'ordre : annulation par le propriétaire ----
        ("POST", ["ordre", "annuler"]) => {
            if !human::pass_ok(req) {
                return err(403, "DEFI_HUMAIN_REQUIS: POST /human/begin puis /human/verify, header X-Human-Pass");
            }
            let mut buf = String::new();
            if req.as_reader().read_to_string(&mut buf).is_err() {
                return err(400, "CORPS_ILLISIBLE");
            }
            let v: serde_json::Value = match serde_json::from_str(&buf) {
                Ok(v) => v,
                Err(e) => return err(400, &format!("JSON_INVALIDE: {}", e)),
            };
            let id = v.get("ordre_id").and_then(|x| x.as_str()).unwrap_or("");
            let uq = v.get("uq").and_then(|x| x.as_str()).unwrap_or("");
            if id.is_empty() || uq.is_empty() {
                return err(400, "CHAMPS_MANQUANTS: ordre_id, uq");
            }
            match noeud.annuler_ordre(id, uq) {
                Ok(o) => ok(json!({ "status": "annule", "ordre": o })),
                Err(e) => err(422, &e),
            }
        }

        // ---- 404 ----
        _ => {
            let _ = query;
            err(404, &format!("ROUTE_INCONNUE: {} {}", method, chemin))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::montant::MontantBorb;
    use crate::noeud::UQ_OWNER;
    use std::io::{Read, Write};
    use std::net::TcpStream;

    fn requete(brut: &str, port: u16) -> String {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.write_all(brut.as_bytes()).unwrap();
        let mut buf = String::new();
        s.read_to_string(&mut buf).unwrap();
        buf
    }

    #[test]
    fn test_api_sante_et_taux() {
        let noeud = Arc::new(Mutex::new(BorbNode::nouveau()));
        noeud.lock().unwrap().amorcer(UQ_OWNER, 1000, "c").unwrap();
        // Port éphémère : on bind manuellement pour récupérer le port
        let server = Server::http("127.0.0.1:0").unwrap();
        let addr = server.server_addr().to_ip().unwrap().to_string();
        let port: u16 = addr.rsplit(':').next().unwrap().parse().unwrap();
        let n2 = Arc::clone(&noeud);
        let _h = thread::spawn(move || {
            for mut req in server.incoming_requests() {
                let mut n = n2.lock().unwrap();
                let (m, u) = (req.method().to_string(), req.url().to_string());
                let mut req = req; let r = router(&mut n, &m, &u, &mut req);
                let _ = req.respond(r);
            }
        });
        thread::sleep(std::time::Duration::from_millis(100));

        let r = requete("GET /sante HTTP/1.0\r\nHost: x\r\n\r\n", port);
        assert!(r.contains("200"), "sante: {}", r);
        assert!(r.contains("invariant_40md"));

        let r = requete("GET /taux/live HTTP/1.0\r\nHost: x\r\n\r\n", port);
        assert!(r.contains("taux_usd"));

        let r = requete(&format!("GET /solde/{} HTTP/1.0\r\nHost: x\r\n\r\n", UQ_OWNER), port);
        assert!(r.contains("solde_femto"));

        let r = requete("GET /bande/0/txs HTTP/1.0\r\nHost: x\r\n\r\n", port);
        assert!(r.contains("\"bande\":0"));

        let r = requete("GET /inconnu HTTP/1.0\r\nHost: x\r\n\r\n", port);
        assert!(r.contains("404"));
    }

    #[test]
    fn test_api_import_tx() {
        let noeud = Arc::new(Mutex::new(BorbNode::nouveau()));
        {
            let mut n = noeud.lock().unwrap();
            n.amorcer(UQ_OWNER, 1_000_000, "c").unwrap();
            n.rattacher_wallet("UQ-00000002", 1000, "c").unwrap();
            // tx signée locale
            n.transferer_signee(
                UQ_OWNER,
                "UQ-00000002",
                MontantBorb::from_borb(10),
                0,
                "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
            )
            .ok();
        }
        let server = Server::http("127.0.0.1:0").unwrap();
        let addr = server.server_addr().to_ip().unwrap().to_string();
        let port: u16 = addr.rsplit(':').next().unwrap().parse().unwrap();
        let n2 = Arc::clone(&noeud);
        let _h = thread::spawn(move || {
            for mut req in server.incoming_requests() {
                let mut n = n2.lock().unwrap();
                let (m, u) = (req.method().to_string(), req.url().to_string());
                let mut req = req; let r = router(&mut n, &m, &u, &mut req);
                let _ = req.respond(r);
            }
        });
        thread::sleep(std::time::Duration::from_millis(100));

        // Exporter une tx du journal et la réimporter → DOUBLE_DEPENSE
        let bande = noeud.lock().unwrap().bande_de(UQ_OWNER);
        let txs = noeud.lock().unwrap().exporter_bande(bande);
        if let Some(tx) = txs.last() {
            let body = serde_json::to_string(tx).unwrap();
            let requete_str = format!(
                "POST /tx/import HTTP/1.0\r\nHost: x\r\nContent-Length: {}\r\n\r\n{}",
                body.len(),
                body
            );
            let r = requete(&requete_str, port);
            assert!(r.contains("DOUBLE_DEPENSE") || r.contains("422"), "import: {}", r);
        }
    }
}
