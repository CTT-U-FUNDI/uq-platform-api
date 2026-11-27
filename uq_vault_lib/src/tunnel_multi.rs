// ====================
// TUNNEL MULTI — tous les providers gratuits + failover auto
// ====================
// Lance PLUSIEURS tunnels en parallèle (cloudflare, localhost.run,
// pinggy, localtunnel, bore, + ceux du registre). Un health-check
// périodique sonde chaque URL et `meilleure_url()` retourne
// TOUJOURS le tunnel le plus rapide et vivant → migration
// automatique dès qu'un provider est lent, saturé ou mort.
//
// Registre extensible : `data/tunnel_registry.json`
//   { "providers": [ { "nom", "gabarit", "motifs_url": [...], "enabled": true } ] }
// → ajoute un nouveau service gratuit SANS recompiler.
//
// Découverte IA : `decouvrir_ia()` interroge une API LLM gratuite
// (UQ_AI_ENDPOINT + UQ_AI_KEY, ex: OpenRouter/Gemini free tier)
// pour proposer de nouveaux providers → ajoutés au registre.

use crate::tunnel::{SpecTunnel, TunnelBot};
use crate::tunnel_rust::{ProviderRust, TunnelRust};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::Read;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// Entrée du registre de providers (fichier JSON)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntreeRegistre {
    pub nom: String,
    /// Gabarit avec {port}
    pub gabarit: String,
    #[serde(default)]
    pub motifs_url: Vec<String>,
    #[serde(default = "def_vrai")]
    pub enabled: bool,
}
fn def_vrai() -> bool {
    true
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct Registre {
    #[serde(default)]
    providers: Vec<EntreeRegistre>,
}

/// État santé d'un tunnel
#[derive(Debug, Clone)]
pub struct Sante {
    pub url: String,
    pub vivant: bool,
    pub latence_ms: u64,
    pub echecs: u32,
    pub dernier_check: Instant,
}

/// Handle unifié : tunnel par process (PC) ou in-process (Android-safe)
pub enum HandleTunnel {
    Process(TunnelBot),
    Interne(Arc<Mutex<TunnelRust>>),
}

impl HandleTunnel {
    fn nom(&self) -> String {
        match self {
            HandleTunnel::Process(b) => b.nom(),
            HandleTunnel::Interne(r) => r.lock().map(|t| t.nom().to_string()).unwrap_or_default(),
        }
    }
    fn url(&self) -> Option<String> {
        match self {
            HandleTunnel::Process(b) => b.url(),
            HandleTunnel::Interne(r) => r.lock().ok().and_then(|t| t.url()),
        }
    }
    fn arreter(&self) {
        match self {
            HandleTunnel::Process(b) => b.arreter(),
            HandleTunnel::Interne(r) => {
                if let Ok(mut t) = r.lock() {
                    t.arreter();
                }
            }
        }
    }
}

pub struct TunnelMulti {
    handles: Arc<Vec<HandleTunnel>>,
    specs: Vec<SpecTunnel>,
    santes: Arc<Mutex<HashMap<String, Sante>>>, // nom -> santé
    arreter: Arc<Mutex<bool>>,
}

impl TunnelMulti {
    /// Démarre tous les providers : intégrés gratuits + registre
    /// (par process) ET les providers in-process (bore-rust…) —
    /// ces derniers fonctionnent aussi sur Android.
    /// `port` = port du mini-serveur local.
    pub fn demarrer(port: u16) -> Self {
        let specs = Self::charger_specs();
        let mut handles: Vec<HandleTunnel> = specs
            .iter()
            .cloned()
            .map(|s| HandleTunnel::Process(TunnelBot::demarrer_spec(s, port)))
            .collect();

        // Providers in-process (Android-safe, pas de binaires externes)
        for provider in ProviderRust::disponibles() {
            match TunnelRust::demarrer(&provider, port) {
                Ok(t) => handles.push(HandleTunnel::Interne(Arc::new(Mutex::new(t)))),
                Err(e) => eprintln!("[TUNNEL] provider {:?} ignoré: {}", provider.nom(), e),
            }
        }

        let multi = TunnelMulti {
            handles: Arc::new(handles),
            specs,
            santes: Arc::new(Mutex::new(HashMap::new())),
            arreter: Arc::new(Mutex::new(false)),
        };

        // Thread de health-check : sonde chaque URL toutes les 15s
        {
            let handles = multi.handles.clone();
            let santes = multi.santes.clone();
            let arreter = multi.arreter.clone();
            thread::spawn(move || boucle_sante(handles, santes, arreter));
        }

        multi
    }

    /// Providers actifs (intégrés + registre)
    pub fn specs(&self) -> &[SpecTunnel] {
        &self.specs
    }

    /// URL publique du tunnel LE PLUS RAPIDE et vivant.
    /// C'est LE point d'entrée à annoncer au maître — le failover
    /// est automatique : si ce tunnel meurt ou devient lent,
    /// la prochaine URL la meilleure prend le relais.
    pub fn meilleure_url(&self) -> Option<String> {
        let santes = self.santes.lock().ok()?;
        santes
            .values()
            .filter(|s| s.vivant)
            .min_by_key(|s| s.latence_ms)
            .map(|s| s.url.clone())
    }

    /// État de santé complet (diagnostic / UI)
    pub fn santes(&self) -> Vec<(String, Sante)> {
        self.santes
            .lock()
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
            .unwrap_or_default()
    }

    /// Providers chargés (intégrés + registre)
    pub fn charger_specs() -> Vec<SpecTunnel> {
        let mut specs = SpecTunnel::providers_int(false);
        if let Some(chemin) = chemin_registre() {
            if let Ok(txt) = std::fs::read_to_string(&chemin) {
                if let Ok(reg) = serde_json::from_str::<Registre>(&txt) {
                    for e in reg.providers.into_iter().filter(|e| e.enabled) {
                        specs.push(SpecTunnel {
                            nom: e.nom,
                            gabarit: e.gabarit,
                            motifs_url: e.motifs_url,
                        });
                    }
                }
            }
        }
        specs
    }

    /// Ajoute un provider au registre (persiste dans le JSON)
    pub fn ajouter_registre(entree: EntreeRegistre) -> Result<(), String> {
        let chemin = chemin_registre().ok_or("pas de chemin registre")?;
        if let Some(parent) = chemin.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let mut reg = if chemin.exists() {
            let txt = std::fs::read_to_string(&chemin).map_err(|e| e.to_string())?;
            serde_json::from_str::<Registre>(&txt).unwrap_or_default()
        } else {
            Registre::default()
        };
        reg.providers.retain(|p| p.nom != entree.nom);
        reg.providers.push(entree);
        let txt = serde_json::to_string_pretty(&reg).map_err(|e| e.to_string())?;
        std::fs::write(&chemin, txt).map_err(|e| e.to_string())
    }

    /// Interroge une API LLM gratuite pour découvrir de NOUVEAUX
    /// services de tunnel gratuits, et les ajoute au registre.
    ///
    /// Config : UQ_AI_ENDPOINT (ex: https://openrouter.ai/api/v1/chat/completions
    ///           ou https://generativelanguage.googleapis.com/v1beta/models/gemini-2.0-flash:generateContent)
    ///         UQ_AI_KEY      (clé API gratuite — OpenRouter/Gemini free tier)
    ///         UQ_AI_MODEL    (défaut selon endpoint)
    ///
    /// Retourne les providers ajoutés.
    pub fn decouvrir_ia() -> Result<Vec<String>, String> {
        let endpoint = std::env::var("UQ_AI_ENDPOINT").map_err(|_| {
            "UQ_AI_ENDPOINT non défini (ex: OpenRouter ou Gemini)".to_string()
        })?;
        let cle = std::env::var("UQ_AI_KEY").map_err(|_| "UQ_AI_KEY non défini".to_string())?;
        let modele = std::env::var("UQ_AI_MODEL").unwrap_or_else(|_| "google/gemini-2.0-flash-exp:free".into());

        let prompt = "Liste les services de tunnel NAT-traversal GRATUITS et SANS COMPTE ou avec free tier (2025-2026), similaires à cloudflared trycloudflare, bore.pub, localhost.run, pinggy, localtunnel, zrok, ngrok free, expose, tailscale funnel. Pour chaque service donne: nom, la commande CLI exacte pour exposer un port local HTTP (avec placeholder {port}), et le domaine/sous-chaine qui identifie l'URL publique dans les logs. Réponds UNIQUEMENT en JSON: {\"providers\":[{\"nom\":\"...\",\"gabarit\":\"...\",\"motifs_url\":[\"...\"]}]}. Pas de texte autour.";

        let body = serde_json::json!({
            "model": modele,
            "messages": [{"role":"user","content":prompt}],
            "temperature": 0.2
        });

        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(60))
            .build();

        let resp = agent
            .post(&endpoint)
            .set("Authorization", &format!("Bearer {}", cle))
            .set("Content-Type", "application/json")
            .send_string(&body.to_string())
            .map_err(|e| format!("IA tunnel: {}", e))?;

        let txt = {
            let mut t = String::new();
            resp.into_reader()
                .read_to_string(&mut t)
                .map_err(|e| e.to_string())?;
            t
        };
        let json: serde_json::Value = serde_json::from_str(&txt).map_err(|e| e.to_string())?;

        // OpenRouter/Gemini-compatible : choices[0].message.content
        let contenu = json
            .pointer("/choices/0/message/content")
            .and_then(|c| c.as_str())
            .or_else(|| json.pointer("/candidates/0/content/parts/0/text").and_then(|c| c.as_str()))
            .ok_or("réponse IA illisible")?
            .to_string();

        // Extraire le JSON depuis la réponse (peut contenir du texte autour)
        let debut = contenu.find('{').ok_or("pas de JSON dans la réponse")?;
        let fin = contenu.rfind('}').ok_or("JSON incomplet")?;
        let json_providers: serde_json::Value =
            serde_json::from_str(&contenu[debut..=fin]).map_err(|e| e.to_string())?;

        let mut ajoutes = Vec::new();
        if let Some(arr) = json_providers.get("providers").and_then(|p| p.as_array()) {
            for p in arr {
                let nom = p.get("nom").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let gabarit = p.get("gabarit").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let motifs: Vec<String> = p
                    .get("motifs_url")
                    .and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                    .unwrap_or_default();
                if nom.is_empty() || gabarit.is_empty() || !gabarit.contains("{port}") {
                    continue;
                }
                if Self::ajouter_registre(EntreeRegistre {
                    nom: nom.clone(),
                    gabarit,
                    motifs_url: motifs,
                    enabled: true,
                })
                .is_ok()
                {
                    ajoutes.push(nom);
                }
            }
        }
        Ok(ajoutes)
    }

    pub fn arreter(&self) {
        if let Ok(mut a) = self.arreter.lock() {
            *a = true;
        }
        for h in self.handles.iter() {
            h.arreter();
        }
    }
}

fn chemin_registre() -> Option<PathBuf> {
    // data/tunnel_registry.json à côté de l'exécutable, ou ./data/ en dev
    let cwd = std::env::current_dir().ok()?;
    Some(cwd.join("data").join("tunnel_registry.json"))
}

/// Boucle de santé : sonde chaque URL de tunnel, mesure la latence,
/// marque vivant/mort. `meilleure_url()` pioche toujours le meilleur.
fn boucle_sante(
    handles: Arc<Vec<HandleTunnel>>,
    santes: Arc<Mutex<HashMap<String, Sante>>>,
    arreter: Arc<Mutex<bool>>,
) {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(8))
        .build();

    // Attendre que les tunnels obtiennent leurs URLs (max ~60s)
    thread::sleep(Duration::from_secs(15));

    loop {
        if arreter.lock().map(|a| *a).unwrap_or(true) {
            return;
        }

        let mut nouvelles: Vec<(String, String)> = Vec::new(); // (nom, url)
        for h in handles.iter() {
            if let Some(url) = h.url() {
                nouvelles.push((h.nom(), url));
            }
        }

        for (nom, url) in nouvelles {
            // Sonde /health puis / — mesure la latence
            let depart = Instant::now();
            let resultat = agent.get(&format!("{}/health", url)).call()
                .or_else(|_| agent.get(&url).call());
            let latence = depart.elapsed().as_millis() as u64;
            let vivant = resultat.is_ok();

            if let Ok(mut m) = santes.lock() {
                let entree = m.entry(nom.clone()).or_insert(Sante {
                    url: url.clone(),
                    vivant: false,
                    latence_ms: u64::MAX,
                    echecs: 0,
                    dernier_check: Instant::now(),
                });
                entree.url = url;
                entree.vivant = vivant;
                entree.latence_ms = if vivant { latence } else { u64::MAX };
                entree.echecs = if vivant { 0 } else { entree.echecs + 1 };
                entree.dernier_check = Instant::now();
            }
        }

        thread::sleep(Duration::from_secs(15));
    }
}
