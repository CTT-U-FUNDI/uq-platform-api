// ====================
// DECOUVERTE BOT —heartbeat, pairs, rencontre, échange 4G
// ====================
// Tourne sur chaque APK-esclave. Rôle :
//   1. Heartbeat : s'annonce au maître (Render) toutes les N secondes
//      avec son URL tunnel → reste "éternellement" visible en 4G.
//   2. Découverte : liste les autres esclaves, les trie par proximité.
//   3. Rencontre : demande au maître un point de rencontre commun
//      entre deux esclaves (mesh_directory::rendezvous).
//   4. Échange : appelle les endpoints des pairs DIRECTEMENT en 4G
//      (jamais via le maître) avec signature device.
//
// Le maître ne voit que les annonces (URL, position, capacités).
// Le contenu des échanges est E2E chiffré entre esclaves.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::time::Duration;

/// Annonce d'un pair-esclave renvoyée par le maître
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairAnnonce {
    pub uq: String,
    pub endpoint_url: String,
    #[serde(default)]
    pub capabilities: serde_json::Value,
    #[serde(default)]
    pub stake_borb: f64,
    #[serde(default)]
    pub distance_km: Option<f64>,
    #[serde(default)]
    pub updated_at: i64,
}

/// Candidat point de rencontre (un esclave relais)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidatRencontre {
    pub uq: String,
    pub endpoint_url: String,
    #[serde(default)]
    pub stake_borb: f64,
}

pub struct BotDecouverte {
    /// URL du maître (Render) — ex: https://uq-api.onrender.com
    master: String,
    /// Identité du compte (UQ-XXXXXX)
    uq: String,
    /// Secret device pour signer les requêtes (jamais envoyé)
    secret: String,
    /// JWT pour s'authentifier auprès du maître
    jwt: String,
    /// Position courante ( Option — peut être inconnue)
    position: std::sync::Mutex<Option<(f64, f64)>>,
    /// Capacités annoncées
    capabilities: Vec<String>,
    /// Stake BORB (poids dans l'élection/rencontre)
    stake_borb: f64,
}

impl BotDecouverte {
    pub fn new(
        master: &str,
        uq: &str,
        secret: &str,
        jwt: &str,
        capabilities: Vec<String>,
        stake_borb: f64,
    ) -> Self {
        Self {
            master: master.trim_end_matches('/').to_string(),
            uq: uq.to_string(),
            secret: secret.to_string(),
            jwt: jwt.to_string(),
            position: std::sync::Mutex::new(None),
            capabilities,
            stake_borb,
        }
    }

    pub fn set_position(&self, lat: f64, lon: f64) {
        if let Ok(mut p) = self.position.lock() {
            *p = Some((lat, lon));
        }
    }

    /// Signature device d'un message : SHA-256(secret | message)
    /// Même convention que history_recovery::signature_par_defaut.
    fn signer(&self, message: &str) -> String {
        let mut h = Sha256::new();
        h.update(self.secret.as_bytes());
        h.update(b"|");
        h.update(message.as_bytes());
        hex::encode(h.finalize())
    }

    fn agent() -> ureq::Agent {
        ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(15))
            .build()
    }

    // ====================
    // 1. ANNONCE / HEARTBEAT
    // ====================

    /// S'annonce au maître avec son URL tunnel.
    /// À appeler toutes les ~60s (ttl serveur = 300s par défaut).
    pub fn announce(&self, endpoint_url: &str, ttl_secs: i64) -> Result<serde_json::Value, String> {
        let (lat, lon) = self.position.lock().ok().and_then(|p| *p).unzip();
        let body = serde_json::json!({
            "uq": self.uq,
            "endpoint_url": endpoint_url,
            "capabilities": self.capabilities,
            "stake_borb": self.stake_borb,
            "lat": lat,
            "lon": lon,
            "ttl_secs": ttl_secs,
        });
        let signature = self.signer(&format!("announce:{}:{}", self.uq, endpoint_url));

        let resp = Self::agent()
            .post(&format!("{}/api/mesh/annonce", self.master))
            .set("Authorization", &format!("Bearer {}", self.jwt))
            .set("X-UQ-Signature", &signature)
            .set("Content-Type", "application/json")
            .send_string(&body.to_string())
            .map_err(|e| format!("announce: {}", e))?;

        let json: serde_json::Value = resp.into_json().map_err(|e| e.to_string())?;
        Ok(json)
    }

    /// Se retire proprement (shutdown, batterie faible)
    pub fn quitter(&self) -> Result<(), String> {
        Self::agent()
            .post(&format!("{}/api/mesh/quitter", self.master))
            .set("Authorization", &format!("Bearer {}", self.jwt))
            .set("Content-Type", "application/json")
            .send_string(&serde_json::json!({"uq": self.uq}).to_string())
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    // ====================
    // 2. DÉCOUVERTE DES PAIRS
    // ====================

    /// Liste les esclaves en ligne, triés par proximité (si position connue)
    /// ou par stake. Exclut soi-même (le maître le fait déjà).
    pub fn pairs(&self, limit: u32) -> Result<Vec<PairAnnonce>, String> {
        let (lat, lon) = self.position.lock().ok().and_then(|p| *p).unzip();
        let mut url = format!("{}/api/mesh/annonces?limit={}", self.master, limit);
        if let (Some(la), Some(lo)) = (lat, lon) {
            url.push_str(&format!("&lat={}&lon={}", la, lo));
        }

        let resp = Self::agent()
            .get(&url)
            .set("Authorization", &format!("Bearer {}", self.jwt))
            .call()
            .map_err(|e| format!("pairs: {}", e))?;

        let json: serde_json::Value = resp.into_json().map_err(|e| e.to_string())?;
        let pairs: Vec<PairAnnonce> = serde_json::from_value(
            json.get("pairs").cloned().unwrap_or(serde_json::json!([])),
        )
        .map_err(|e| e.to_string())?;
        Ok(pairs)
    }

    /// Pairs dans un rayon (km) — pour le mesh de proximité
    pub fn pairs_proches(&self, rayon_km: f64) -> Result<Vec<PairAnnonce>, String> {
        Ok(self
            .pairs(200)?
            .into_iter()
            .filter(|p| p.distance_km.map(|d| d <= rayon_km).unwrap_or(false))
            .collect())
    }

    // ====================
    // 3. POINT DE RENCONTRE
    // ====================

    /// Demande au maître les points de rencontre entre deux esclaves.
    /// `a` et `b` sont les UQ des deux participants.
    /// Retourne les candidats triés par stake (le client choisit).
    pub fn rencontre(&self, a: &str, b: &str) -> Result<Vec<CandidatRencontre>, String> {
        let url = format!(
            "{}/api/mesh/rendezvous?a={}&b={}",
            self.master, a, b
        );
        let resp = Self::agent()
            .get(&url)
            .set("Authorization", &format!("Bearer {}", self.jwt))
            .call()
            .map_err(|e| format!("rendezvous: {}", e))?;

        let json: serde_json::Value = resp.into_json().map_err(|e| e.to_string())?;
        let candidats: Vec<CandidatRencontre> = serde_json::from_value(
            json.get("candidats").cloned().unwrap_or(serde_json::json!([])),
        )
        .map_err(|e| e.to_string())?;
        Ok(candidats)
    }

    /// Choisit un point de rencontre au hasard pondéré par stake.
    /// Plus le stake est élevé, plus le nœud a "droit" d'être relais.
    pub fn choisir_rencontre(&self, candidats: &[CandidatRencontre]) -> Option<CandidatRencontre> {
        if candidats.is_empty() {
            return None;
        }
        let total_stake: f64 = candidats.iter().map(|c| c.stake_borb.max(0.01)).sum();
        let mut tirage = rand::random::<f64>() * total_stake;
        for c in candidats {
            tirage -= c.stake_borb.max(0.01);
            if tirage <= 0.0 {
                return Some(c.clone());
            }
        }
        candidats.last().cloned()
    }

    // ====================
    // 4. ÉCHANGE DIRECT 4G (E2E chiffré)
    // ====================

    /// Envoie un fragment/blob chiffré à un pair via son URL tunnel.
    /// Le payload DOIT déjà être chiffré par l'appelant — on ne fait
    /// que transporter. Signature device dans les headers, au format
    /// canonique attendu par mini_server : sha256(secret | "POST:{path}:{ts}:{sha256(body)}").
    /// Si le serveur a UQ_VAULT_SECRET = même secret → vérification OK.
    pub fn envoyer_blob(
        &self,
        pair: &PairAnnonce,
        chemin: &str,
        blob_chiffre: &[u8],
    ) -> Result<serde_json::Value, String> {
        let ts = chrono::Utc::now().timestamp();
        let corps_sha = hex::encode(Sha256::digest(blob_chiffre));
        let canonique = format!("POST:{}:{}:{}", chemin, ts, corps_sha);
        let signature = self.signer(&canonique);

        let url = format!("{}{}", pair.endpoint_url.trim_end_matches('/'), chemin);
        let resp = Self::agent()
            .post(&url)
            .set("X-UQ-UQ", &self.uq)
            .set("X-UQ-Signature", &signature)
            .set("X-UQ-TS", &ts.to_string())
            .set("Content-Type", "application/octet-stream")
            .send_bytes(blob_chiffre)
            .map_err(|e| format!("envoi vers {} : {}", pair.uq, e))?;

        resp.into_json().map_err(|e| e.to_string())
    }

    /// Récupère un fragment/blob chiffré depuis un pair.
    /// Le blob retourné est chiffré — le déchiffrement est à la charge
    /// de l'appelant (il a la DEK ou la clé de session).
    pub fn recuperer_blob(
        &self,
        pair: &PairAnnonce,
        chemin: &str,
    ) -> Result<Vec<u8>, String> {
        let ts = chrono::Utc::now().timestamp();
        // GET : corps vide → sha256("")
        let corps_sha = hex::encode(Sha256::digest(b""));
        let canonique = format!("GET:{}:{}:{}", chemin, ts, corps_sha);
        let signature = self.signer(&canonique);

        let url = format!("{}{}", pair.endpoint_url.trim_end_matches('/'), chemin);
        let resp = Self::agent()
            .get(&url)
            .set("X-UQ-UQ", &self.uq)
            .set("X-UQ-Signature", &signature)
            .set("X-UQ-TS", &ts.to_string())
            .call()
            .map_err(|e| format!("recupération {} : {}", pair.uq, e))?;

        let mut buf = Vec::new();
        resp.into_reader()
            .read_to_end(&mut buf)
            .map_err(|e| e.to_string())?;
        Ok(buf)
    }

    /// Heartbeat complet : annonce + retourne les pairs proches.
    /// À appeler périodiquement depuis un thread/foreground service.
    pub fn heartbeat(
        &self,
        endpoint_url: &str,
        rayon_km: f64,
    ) -> Result<(serde_json::Value, Vec<PairAnnonce>), String> {
        let annonce = self.announce(endpoint_url, 300)?;
        let pairs = self.pairs_proches(rayon_km).unwrap_or_default();
        Ok((annonce, pairs))
    }
}
