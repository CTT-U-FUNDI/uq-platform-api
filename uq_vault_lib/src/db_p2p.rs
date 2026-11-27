use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// Métadonnées d'un fragment stocké
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaFragment {
    /// ID opaque = SHA-256 du contenu (le gardien ne sait pas à qui
    /// appartient le fragment sans le mapping du maître)
    pub id: String,
    pub taille: u64,
    pub cree_le: i64,
    /// UQ du déposant (optionnel — traçabilité locale)
    #[serde(default)]
    pub deposant: Option<String>,
    /// Signature device du déposant (audit, pas de vérification ici)
    #[serde(default)]
    pub signature: Option<String>,
    /// Nombre de fois récupéré (réputation du fragment)
    #[serde(default)]
    pub acces: u64,
}

/// Database P2P persistante — fragments chiffrés chez le gardien.
/// Chaque fragment = fichier .bin + entrée dans index.json.
/// Quota par défaut : 50 Mo (réglable — les téléphones ont plus
/// que 10 Mo mais on reste raisonnable pour la batterie/stockage).
pub struct DbP2p {
    pub meta: HashMap<String, MetaFragment>,
    pub storage_used: u64,
    pub storage_max: u64,
    dir: PathBuf,
}

impl DbP2p {
    /// Ouvre (ou crée) le store dans `dir` — ex: "data/vault_store"
    pub fn ouvrir(dir: impl Into<PathBuf>) -> Result<Self, String> {
        let dir = dir.into();
        fs::create_dir_all(&dir).map_err(|e| format!("mkdir {}: {}", dir.display(), e))?;

        let index_path = dir.join("index.json");
        let meta: HashMap<String, MetaFragment> = if index_path.exists() {
            let txt = fs::read_to_string(&index_path).map_err(|e| e.to_string())?;
            serde_json::from_str(&txt).unwrap_or_default()
        } else {
            HashMap::new()
        };

        let mut storage_used = 0u64;
        // Recalculer l'usage réel depuis le disque (index peut dériver)
        for (id, m) in &meta {
            let p = dir.join(format!("{}.bin", id));
            match fs::metadata(&p) {
                Ok(md) => {
                    storage_used += md.len();
                    let _ = m;
                }
                Err(_) => {
                    // fragment orphelin dans l'index → on le garde,
                    // le fichier sera recréé au prochain store
                }
            }
        }

        Ok(Self {
            meta,
            storage_used,
            storage_max: 50 * 1024 * 1024, // 50 Mo
            dir,
        })
    }

    /// Compat : dossier par défaut data/vault_store
    pub fn new() -> Self {
        let dir = PathBuf::from("data/vault_store");
        let _ = fs::create_dir_all(&dir);
        Self {
            meta: HashMap::new(),
            storage_used: 0,
            storage_max: 50 * 1024 * 1024,
            dir,
        }
    }

    /// ID d'un fragment = SHA-256 hex du contenu
    pub fn id_de(fragment: &[u8]) -> String {
        hex::encode(Sha256::digest(fragment))
    }

    /// Stocke un fragment chiffré. Idempotent : même contenu = même ID,
    /// réécriture = même taille (pas de double comptage).
    /// Retourne l'ID.
    pub fn store(
        &mut self,
        fragment: Vec<u8>,
        deposant: Option<String>,
        signature: Option<String>,
    ) -> Result<String, String> {
        if fragment.is_empty() {
            return Err("fragment vide".into());
        }
        if fragment.len() as u64 > self.storage_max {
            return Err("fragment plus gros que le quota total".into());
        }

        let id = Self::id_de(&fragment);
        let chemin = self.dir.join(format!("{}.bin", id));

        let deja_la = self.meta.contains_key(&id);
        if !deja_la && self.storage_used + fragment.len() as u64 > self.storage_max {
            return Err(format!(
                "stockage plein ({:.1} Mo / {:.1} Mo)",
                self.storage_used as f64 / 1e6,
                self.storage_max as f64 / 1e6
            ));
        }

        fs::write(&chemin, &fragment).map_err(|e| format!("write {}: {}", chemin.display(), e))?;

        if !deja_la {
            self.storage_used += fragment.len() as u64;
        }
        let entrees = self.meta.entry(id.clone()).or_insert(MetaFragment {
            id: id.clone(),
            taille: fragment.len() as u64,
            cree_le: chrono::Utc::now().timestamp(),
            deposant: None,
            signature: None,
            acces: 0,
        });
        entrees.taille = fragment.len() as u64;
        entrees.deposant = deposant.or_else(|| entrees.deposant.clone());
        entrees.signature = signature.or_else(|| entrees.signature.clone());

        self.sauver_index()?;
        Ok(id)
    }

    /// Récupère un fragment par ID hex (SHA-256 du contenu)
    pub fn retrieve(&self, id: &str) -> Result<Vec<u8>, String> {
        let chemin = self.dir.join(format!("{}.bin", id));
        fs::read(&chemin).map_err(|e| format!("fragment {}: {}", id, e))
    }

    /// Incrémente le compteur d'accès (appelé après retrieve réussi)
    pub fn marquer_acces(&mut self, id: &str) {
        if let Some(m) = self.meta.get_mut(id) {
            m.acces += 1;
        }
        let _ = self.sauver_index();
    }

    /// Supprime un fragment
    pub fn delete(&mut self, id: &str) -> Result<(), String> {
        let chemin = self.dir.join(format!("{}.bin", id));
        if chemin.exists() {
            fs::remove_file(&chemin).map_err(|e| e.to_string())?;
        }
        if let Some(m) = self.meta.remove(id) {
            self.storage_used = self.storage_used.saturating_sub(m.taille);
        }
        self.sauver_index()
    }

    /// Liste les IDs (opaque) — pour GET /blobs
    pub fn liste_ids(&self) -> Vec<String> {
        self.meta.keys().cloned().collect()
    }

    /// Métadonnées d'un fragment
    pub fn meta_de(&self, id: &str) -> Option<&MetaFragment> {
        self.meta.get(id)
    }

    /// Pourcentage de stockage utilisé
    pub fn usage_pct(&self) -> f64 {
        (self.storage_used as f64 / self.storage_max as f64) * 100.0
    }

    pub fn is_full(&self) -> bool {
        self.storage_used >= self.storage_max
    }

    fn sauver_index(&self) -> Result<(), String> {
        let txt = serde_json::to_string_pretty(&self.meta).map_err(|e| e.to_string())?;
        fs::write(self.dir.join("index.json"), txt).map_err(|e| e.to_string())
    }
}
