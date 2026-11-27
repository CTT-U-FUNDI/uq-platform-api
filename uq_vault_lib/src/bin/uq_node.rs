// ====================
// UQ NODE — nœud-esclave UQ (testable sur PC)
// ====================
// Assemble TOUTES les briques du cloud communautaire :
//
//   ┌─ MiniServer   → serveur local 127.0.0.1:PORT (fragments chiffrés)
//   ├─ TunnelMulti  → exposition 4G via TOUS les providers gratuits
//   │                 + failover auto (cloudflare, localhost.run, pinggy…)
//   ├─ BotDecouverte→ heartbeat au maître + découverte pairs + rencontre
//   └─ UqBlackKey   → identité crypto du nœud (persistée chiffrée)
//
// Usage :
//   cargo run --bin uq_node
//
//   UQ_MASTER=http://127.0.0.1:9090   maître (uq_master ou Render)
//   UQ_PORT=8080                      port mini-serveur local
//   UQ_UQ=UQ-XXXXXX                   identité affichée (défaut: hash clé)
//   UQ_SECRET=...                     secret device (signature E2E)
//   UQ_JWT=...                        JWT si le maître l'exige (optionnel)
//   UQ_STAKE=100.0                    stake BORB (poids rencontre/élection)
//   UQ_NODE_PASSPHRASE=...            passphrase clé persistée
//   UQ_SANS_TUNNEL=1                  mode local only (pas de tunnel)
//   UQ_SANS_SERVEUR=1                 pas de mini-serveur (discovery only)

use std::thread;
use std::time::Duration;
use uq_black_key_standalone::UqBlackKey;
use uq_vault::decouverte::BotDecouverte;
use uq_vault::mini_server::MiniServer;
use uq_vault::tunnel_multi::TunnelMulti;

fn charger_ou_creer_cle() -> UqBlackKey {
    let chemin = std::path::PathBuf::from("data/node.key");
    let passphrase = std::env::var("UQ_NODE_PASSPHRASE")
        .unwrap_or_else(|_| "uq-node".into());

    if chemin.exists() {
        if let Ok(data) = std::fs::read(&chemin) {
            if let Ok(k) = UqBlackKey::deserialize_secure(&data, passphrase.as_bytes()) {
                eprintln!("[NODE] clé chargée depuis {}", chemin.display());
                return k;
            }
        }
    }

    let mut k = UqBlackKey::generate();
    k.activate();
    k.compute_integrity();
    if let Ok(data) = k.serialize_secure(passphrase.as_bytes()) {
        if let Some(p) = chemin.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let _ = std::fs::write(&chemin, data);
        eprintln!("[NODE] nouvelle clé générée → {}", chemin.display());
    }
    k
}

fn env_or(defaut: &str, var: &str) -> String {
    std::env::var(var).unwrap_or_else(|_| defaut.to_string())
}

fn main() {
    let port: u16 = env_or("8080", "UQ_PORT").parse().unwrap_or(8080);
    let master = env_or("http://127.0.0.1:9090", "UQ_MASTER");
    let uq = env_or("", "UQ_UQ");
    let secret = env_or("", "UQ_SECRET");
    let jwt = env_or("anonymous", "UQ_JWT");
    let stake: f64 = env_or("0", "UQ_STAKE").parse().unwrap_or(0.0);
    let rayon_km: f64 = env_or("50", "UQ_RAYON_KM").parse().unwrap_or(50.0);
    let sans_tunnel = std::env::var("UQ_SANS_TUNNEL").is_ok();
    let sans_serveur = std::env::var("UQ_SANS_SERVEUR").is_ok();

    println!("╔══════════════════════════════════════════════════╗");
    println!("║          UQ NODE — esclave communautaire         ║");
    println!("╚══════════════════════════════════════════════════╝");

    // 1. Identité crypto
    let cle = charger_ou_creer_cle();
    let adresse = hex::encode(cle.address);
    let uq_effectif = if uq.is_empty() {
        format!("UQ-{}", &adresse[..12].to_uppercase())
    } else {
        uq
    };
    println!("🆔 Identité : {} (addr {})", uq_effectif, &adresse[..16]);

    // 2. Mini-serveur local (fragments chiffrés)
    if !sans_serveur {
        let serveur = MiniServer::new(&cle);
        let url_locale = format!("http://127.0.0.1:{}", port);
        println!("🖥️  Mini-serveur → {}", url_locale);
        thread::spawn(move || {
            if let Err(e) = serveur.servir(port) {
                eprintln!("[NODE] serveur mort : {}", e);
            }
        });
        thread::sleep(Duration::from_millis(500)); // laisser le bind se faire
    }

    // 3. Tunnels multi-providers (exposition 4G + failover)
    let tunnel = if sans_tunnel {
        println!("🚇 Tunnels désactivés (UQ_SANS_TUNNEL)");
        None
    } else {
        println!("🌐 Lancement des tunnels (multi-providers + failover)…");
        Some(TunnelMulti::demarrer(port))
    };

    // 4. Bot de découverte — heartbeat permanent vers le maître
    let capabilities = vec![
        "storage".to_string(),
        "relay".to_string(),
        "compute".to_string(),
    ];
    let bot = BotDecouverte::new(
        &master,
        &uq_effectif,
        &secret,
        &jwt,
        capabilities,
        stake,
    );

    println!("📡 Découverte → maître {} (heartbeat 60s, rayon {}km)", master, rayon_km);
    println!("💓 Ctrl+C pour arrêter\n");

    // Boucle heartbeat : annonce l'URL tunnel la meilleure + liste pairs
    let mut tour = 0u64;
    loop {
        tour += 1;
        // Attendre que les tunnels obtiennent leurs URLs (~20s premier tour)
        let url_publique = tunnel
            .as_ref()
            .and_then(|t| t.meilleure_url());

        match url_publique {
            Some(url) => {
                match bot.heartbeat(&url, rayon_km) {
                    Ok((_ann, pairs)) => {
                        println!(
                            "💓 #{} url={} pairs_proches={}",
                            tour,
                            url,
                            pairs.len()
                        );
                        for p in pairs.iter().take(5) {
                            println!(
                                "   🤝 {} stake={:.0} dist={:?}km → {}",
                                p.uq,
                                p.stake_borb,
                                p.distance_km.map(|d| (d * 10.0).round() / 10.0),
                                p.endpoint_url
                            );
                        }
                    }
                    Err(e) => println!("⚠️  heartbeat: {}", e),
                }
            }
            None => {
                // Pas encore d'URL tunnel — log santé des providers
                if let Some(t) = tunnel.as_ref() {
                    let santes = t.santes();
                    if !santes.is_empty() {
                        let resumes: Vec<String> = santes
                            .iter()
                            .map(|(n, s)| format!("{}:{}ms", n, s.latence_ms))
                            .collect();
                        println!("⏳ en attente d'URL tunnel — santé: {}", resumes.join(", "));
                    } else {
                        println!("⏳ tunnels en démarrage…");
                    }
                } else {
                    println!("⏳ pas de tunnel — mode local uniquement");
                }
            }
        }

        // Santé tunnels périodique
        if let Some(t) = tunnel.as_ref() {
            let actifs = t.specs().len();
            let vivants = t.santes().iter().filter(|(_, s)| s.vivant).count();
            if tour % 10 == 0 {
                println!("🔧 {} providers configurés, {} vivants", actifs, vivants);
            }
        }

        thread::sleep(Duration::from_secs(60));
    }
}
