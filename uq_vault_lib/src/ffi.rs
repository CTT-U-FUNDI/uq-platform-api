// ====================
// FFI — ABI C pour Android/JNI (et tout langage)
// ====================
// Expose le noeud-esclave complet a travers une interface C stable,
// appelable depuis Kotlin via JNI (System.loadLibrary("uq_vault")).
//
//   uq_node_start(master, uq, secret, jwt, stake, port, rayon_km,
//                 sans_tunnel, sans_serveur) -> i32
//   uq_node_stop()
//   uq_node_tunnel_url()      -> char* (liberer via uq_free_string)
//   uq_node_health_json()     -> char* JSON
//   uq_node_pairs_json(rayon) -> char* JSON
//   uq_free_string(ptr)
//
// Pas de dependance UniFFI : JNI direct, zero codegen.
// Android : cargo ndk -o android/src/main/jniLibs build --release

use crate::decouverte::BotDecouverte;
use crate::mini_server::MiniServer;
use crate::tunnel_multi::TunnelMulti;
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

struct EtatNoeud {
    tunnel: Option<Arc<TunnelMulti>>,
    bot: BotDecouverte,
    stop: Arc<AtomicBool>,
}

static NOEUD: OnceLock<Mutex<Option<EtatNoeud>>> = OnceLock::new();

fn etat() -> &'static Mutex<Option<EtatNoeud>> {
    NOEUD.get_or_init(|| Mutex::new(None))
}

fn lire_cstr(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned()
}

fn vers_cstring(s: String) -> *mut c_char {
    match CString::new(s) {
        Ok(c) => c.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Demarre le noeud complet : serveur local + tunnels + heartbeat.
/// Retourne 0 si OK. Idempotent : stop d'abord.
#[no_mangle]
pub extern "C" fn uq_node_start(
    master: *const c_char,
    uq: *const c_char,
    secret: *const c_char,
    jwt: *const c_char,
    stake: f64,
    port: u16,
    rayon_km: f64,
    sans_tunnel: i32,
    sans_serveur: i32,
) -> i32 {
    uq_node_stop();

    let master_s = lire_cstr(master);
    let uq_s = lire_cstr(uq);
    let secret_s = lire_cstr(secret);
    let jwt_s = lire_cstr(jwt);
    if master_s.is_empty() || uq_s.is_empty() {
        return 1;
    }
    let jwt_ref = if jwt_s.is_empty() { "anonymous" } else { jwt_s.as_str() };

    let stop = Arc::new(AtomicBool::new(false));

    // 1. Mini-serveur local (servir() bloque → thread dedie)
    if sans_serveur == 0 {
        let mut cle = uq_black_key_standalone::UqBlackKey::generate();
        cle.activate();
        cle.compute_integrity();
        let serveur = MiniServer::new(&cle);
        thread::spawn(move || {
            let _ = serveur.servir(port);
        });
        thread::sleep(Duration::from_millis(300));
    }

    // 2. Tunnels multi-providers (partages Arc pour heartbeat + FFI)
    let tunnel: Option<Arc<TunnelMulti>> = if sans_tunnel != 0 {
        None
    } else {
        Some(Arc::new(TunnelMulti::demarrer(port)))
    };

    // 3. Bot de decouverte
    let bot = BotDecouverte::new(
        &master_s,
        &uq_s,
        &secret_s,
        jwt_ref,
        vec!["storage".into(), "relay".into(), "compute".into()],
        stake,
    );

    // 4. Thread heartbeat : toutes les 60s, annonce la meilleure URL
    {
        let bot_hb = BotDecouverte::new(
            &master_s, &uq_s, &secret_s, jwt_ref,
            vec!["storage".into(), "relay".into(), "compute".into()],
            stake,
        );
        let tunnel_hb = tunnel.clone();
        let stop2 = stop.clone();
        thread::spawn(move || boucle_heartbeat(bot_hb, tunnel_hb, rayon_km, stop2));
    }

    *etat().lock().unwrap() = Some(EtatNoeud {
        tunnel,
        bot,
        stop,
    });
    0
}

fn boucle_heartbeat(
    bot: BotDecouverte,
    tunnel: Option<Arc<TunnelMulti>>,
    rayon_km: f64,
    stop: Arc<AtomicBool>,
) {
    loop {
        if stop.load(Ordering::SeqCst) {
            return;
        }
        let url = tunnel.as_ref().and_then(|t| t.meilleure_url());
        match url {
            Some(u) => {
                if let Err(e) = bot.heartbeat(&u, rayon_km) {
                    eprintln!("[UQ-FI] heartbeat: {}", e);
                }
            }
            None => {
                // Pas encore d'URL — heartbeat decouverte seule
                let _ = bot.pairs(50);
            }
        }
        // Sleep interruptible par tranches de 1s
        for _ in 0..60 {
            if stop.load(Ordering::SeqCst) {
                return;
            }
            thread::sleep(Duration::from_secs(1));
        }
    }
}

/// Arrete le noeud : tunnels + heartbeat. Le serveur HTTP
/// n'a pas de handle d'arret — il meurt avec le process.
#[no_mangle]
pub extern "C" fn uq_node_stop() {
    let mut guard = etat().lock().unwrap();
    if let Some(e) = guard.take() {
        e.stop.store(true, Ordering::SeqCst);
        if let Some(t) = e.tunnel {
            t.arreter();
        }
    }
}

/// URL publique du meilleur tunnel vivant (null si aucun).
#[no_mangle]
pub extern "C" fn uq_node_tunnel_url() -> *mut c_char {
    let guard = etat().lock().unwrap();
    match guard
        .as_ref()
        .and_then(|e| e.tunnel.as_ref())
        .and_then(|t| t.meilleure_url())
    {
        Some(url) => vers_cstring(url),
        None => std::ptr::null_mut(),
    }
}

/// Santé de tous les providers tunnel au format JSON.
#[no_mangle]
pub extern "C" fn uq_node_health_json() -> *mut c_char {
    let guard = etat().lock().unwrap();
    let json = match guard.as_ref().and_then(|e| e.tunnel.as_ref()) {
        Some(t) => {
            let santes: Vec<serde_json::Value> = t
                .santes()
                .iter()
                .map(|(nom, s)| {
                    serde_json::json!({
                        "nom": nom, "url": s.url, "vivant": s.vivant,
                        "latence_ms": s.latence_ms, "echecs": s.echecs,
                    })
                })
                .collect();
            serde_json::json!({"santes": santes}).to_string()
        }
        None => "{\"santes\":[]}".to_string(),
    };
    vers_cstring(json)
}

/// Liste des pairs proches au format JSON (appel HTTP bloquant —
/// à invoquer depuis un thread Java, pas le main thread).
#[no_mangle]
pub extern "C" fn uq_node_pairs_json(rayon_km: f64) -> *mut c_char {
    let guard = etat().lock().unwrap();
    let Some(e) = guard.as_ref() else {
        return vers_cstring("{\"pairs\":[]}".into());
    };
    match e.bot.pairs_proches(rayon_km) {
        Ok(pairs) => vers_cstring(serde_json::to_string(&pairs).unwrap_or_else(|_| "[]".into())),
        Err(err) => vers_cstring(format!("{{\"erreur\":\"{}\"}}", err)),
    }
}

/// Libere une chaine retournee par l'API FFI.
#[no_mangle]
pub unsafe extern "C" fn uq_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        let _ = CString::from_raw(ptr);
    }
}

/// Moteur de recommandation partagé — trie un cache local avec
/// EXACTEMENT la même formule que le serveur.
///
/// Entrée JSON :
///   {
///     "items": [...],                          // cache local
///     "criteres": {...} | "recherche": "...",  // critères
///     "options": {"user_lat":..,"user_lon":..,
///                 "interet_par_item":{..},"interet_par_shop":{..}},
///     "limite": 30
///   }
/// Sortie JSON : {"items":[...annotés reco...],"elargi":"...",
///                "nb_exacts":N,"criteres":{...}}
/// Appel bloquant pur CPU — safe depuis un thread worker.
#[no_mangle]
pub extern "C" fn uq_reco_json(input_json: *const c_char) -> *mut c_char {
    use crate::moteur_reco::{analyser_texte, depuis_json, fusionner, recommander, Criteres, Options};

    if input_json.is_null() {
        return vers_cstring("{\"erreur\":\"input null\"}".into());
    }
    let input = unsafe { std::ffi::CStr::from_ptr(input_json) }
        .to_str()
        .unwrap_or("{}");
    let v: serde_json::Value = match serde_json::from_str(input) {
        Ok(v) => v,
        Err(e) => return vers_cstring(format!("{{\"erreur\":\"json invalide: {}\"}}", e)),
    };

    let items = v
        .get("items")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();

    // Critères : JSON structuré prioritaire, texte en appoint.
    let mut criteres = Criteres::default();
    if let Some(cj) = v.get("criteres") {
        criteres = fusionner(criteres, depuis_json(cj));
    }
    if let Some(r) = v.get("recherche").and_then(|x| x.as_str()) {
        criteres = fusionner(criteres, analyser_texte(r));
    }
    if let Some(kw) = v.get("mots_cles").and_then(|x| x.as_str()) {
        criteres = fusionner(criteres, analyser_texte(kw));
    }

    let mut opts = Options::default();
    if let Some(o) = v.get("options") {
        opts = serde_json::from_value(o.clone()).unwrap_or_default();
    }
    // Position à plat aussi acceptée.
    if opts.user_lat.is_none() {
        opts.user_lat = v.get("lat").and_then(|x| x.as_f64());
    }
    if opts.user_lon.is_none() {
        opts.user_lon = v.get("lon").and_then(|x| x.as_f64());
    }

    let limite = v.get("limite").and_then(|x| x.as_u64()).unwrap_or(50) as usize;

    let resultat = recommander(&items, &criteres, &opts);
    let mut items_out = resultat.items;
    items_out.truncate(limite);

    vers_cstring(
        serde_json::json!({
            "items": items_out,
            "elargi": resultat.elargi,
            "nb_exacts": resultat.nb_exacts,
            "criteres": resultat.criteres,
        })
        .to_string(),
    )
}
