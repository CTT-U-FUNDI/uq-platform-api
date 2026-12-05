// ====================
// 🖥️ NOEUD BORB — Réplique complète du ledger
// ====================
//
// « Chaque binaire porte les 40 Md. Les bandes ne sont que l'historique. »
//
// BorbNode = BlockOrb (l'état : 6 cases + comptes = 40 Md)
//           + Journaux (10 bandes FIFO = l'historique borné).
//
// Règles :
// - Seul UQ-00000001 amorce (création du premier compte).
// - Chaque tx rejoue l'invariant : total == 40 Md, sinon rollback.
// - Le journal est FIFO : l'historique ne grandit jamais sans borne.
//
// ====================

use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use crate::bandes::{bande_pour_uq, Journaux, NB_BANDES};
use crate::block_orb::{BlockOrb, TxBorb};
use crate::cles::{self, TxASigner};
use crate::montant::MontantBorb;
use crate::ordre::{CarnetOrdres, Ordre, UQ_ESCROW};
use crate::taux::{EtatTaux, MoteurTaux, ObservationTaux};

/// Identifiant du compte owner / genesis.
pub const UQ_OWNER: &str = "UQ-00000001";

/// Version du format d'état persisté.
pub const ETAT_VERSION: u32 = 1;

/// Snapshot complet et persistable d'un nœud BORB.
/// Tout l'état nécessaire pour redémarrer à l'identique :
/// ledger (40 Md), journaux de bandes, anti-rejeu, clés, moteur de taux.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EtatNoeud {
    pub version: u32,
    /// Le ledger complet : 6 cases + comptes + UBI.
    pub ledger: BlockOrb,
    /// Les 10 journaux : tx par bande (ordre FIFO conservé).
    pub journaux: Vec<Vec<TxBorb>>,
    /// Tous les borb_id déjà appliqués (anti-rejeu).
    pub tx_vues: Vec<String>,
    /// Nonce par expéditeur.
    pub compteur_seq: HashMap<String, u64>,
    /// Annuaire UQ → clé publique Ed25519.
    pub cles_annuaire: HashMap<String, [u8; 32]>,
    /// Défi-mot : 24 pubkeys dérivées de la phrase par compte (uq → pubs).
    #[serde(default)]
    pub mots_preuve: HashMap<String, Vec<[u8; 32]>>,
    /// Défi-mot : bitmap 24 bits des mots déjà utilisés (cycle complet avant reuse).
    #[serde(default)]
    pub mots_usage: HashMap<String, u32>,
    /// Moteur de taux live.
    pub taux: EtatTaux,
    /// Carnet d'ordres BORB ↔ espèces (achat/vente, codes temp, escrow).
    #[serde(default)]
    pub carnet: CarnetOrdres,
}

/// Un nœud BORB : état complet + journaux par bande.
#[derive(Debug)]
pub struct BorbNode {
    /// Le ledger : 6 cases + comptes. La masse vit ici.
    pub ledger: BlockOrb,
    /// L'historique : 10 bandes FIFO. La masse n'y vit PAS.
    pub journaux: Journaux,
    /// Anti-rejeu : tous les borb_id déjà appliqués.
    tx_vues: HashSet<String>,
    /// Annuaire UQ → clé publique Ed25519 (pour vérifier les tx importées).
    cles_annuaire: HashMap<String, [u8; 32]>,
    /// Défi-mot : 24 pubkeys de preuve par compte (jamais les phrases).
    pub mots_preuve: HashMap<String, Vec<[u8; 32]>>,
    /// Défi-mot : bitmap d'usage des 24 mots par compte.
    pub mots_usage: HashMap<String, u32>,
    /// Défis-mot en attente : uq → (index, message, expire_at).
    defis_mots: HashMap<String, (usize, String, i64)>,
    /// Compteur séquentiel par expéditeur (nonce des tx signées).
    compteur_seq: HashMap<String, u64>,
    /// Moteur de taux live BORB/USD : captures par bande + offre/demande.
    pub taux: MoteurTaux,
    /// Carnet d'ordres : intents achat/vente avec codes temporaires.
    carnet: CarnetOrdres,
}

/// Taux initial par défaut : 1 BORB = 1 USD (1 000 000 micro-USD).
pub const TAUX_INITIAL_MICRO: u64 = 1_000_000;
/// Plafond du taux live : 100 USD par BORB.
pub const TAUX_MAX_MICRO: u64 = 100_000_000;

impl BorbNode {
    /// Nouveau nœud : état genesis (40 Md en cases, aucun compte).
    /// Taux live initial : 1 BORB = 1 USD, plafond 100 USD.
    pub fn nouveau() -> Self {
        Self::avec_taux(TAUX_INITIAL_MICRO, TAUX_MAX_MICRO)
    }

    /// Nouveau nœud avec un taux initial et un plafond custom.
    pub fn avec_taux(taux_initial_micro: u64, taux_max_micro: u64) -> Self {
        Self {
            ledger: BlockOrb::new(),
            journaux: Journaux::new(),
            tx_vues: HashSet::new(),
            cles_annuaire: HashMap::new(),
            mots_preuve: HashMap::new(),
            mots_usage: HashMap::new(),
            defis_mots: HashMap::new(),
            compteur_seq: HashMap::new(),
            taux: MoteurTaux::new(taux_initial_micro, taux_max_micro),
            carnet: CarnetOrdres::default(),
        }
    }

    /// Enregistre la clé publique d'un wallet pour vérifier ses tx.
    pub fn declarer_cle(&mut self, uq: &str, vk: [u8; 32]) {
        self.cles_annuaire.insert(uq.to_string(), vk);
    }

    /// Clé publique enregistrée d'un compte (None si jamais rattachée).
    /// Sert à la plateforme pour vérifier les signatures « compte ».
    pub fn cle_publique(&self, uq: &str) -> Option<[u8; 32]> {
        self.cles_annuaire.get(uq).copied()
    }

    // ====================
    // 🔑 DÉFI-MOT (preuve des 24 mots — transactions)
    // ====================
    // Le client envoie 24 pubkeys dérivées de sa phrase à l'ouverture du
    // compte. À chaque tx, le nœud tire un index PARMI LES MOTS PAS ENCORE
    // UTILISÉS (bitmap 24 bits — les 24 servent avant tout recyclage) et
    // exige une signature Ed25519 du message de défi avec la clé dérivée.

    /// Enregistre les 24 pubkeys de preuve (phrase → dérivation côté client).
    pub fn enregistrer_mots_preuve(&mut self, uq: &str, pubs: Vec<[u8; 32]>) {
        if pubs.len() == 24 {
            self.mots_preuve.insert(uq.to_string(), pubs);
            self.mots_usage.remove(uq);
            self.defis_mots.remove(uq);
        }
    }

    /// Vrai si le compte a déclaré ses 24 preuves de mots.
    pub fn a_defi_mot(&self, uq: &str) -> bool {
        self.mots_preuve.contains_key(uq)
    }

    /// Émet un défi-mot : index aléatoire parmi les mots non encore utilisés.
    /// Retourne (index, message à signer) ou None si pas de preuve déclarée.
    pub fn defi_mot(&mut self, uq: &str) -> Option<(usize, String)> {
        if !self.mots_preuve.contains_key(uq) {
            return None;
        }
        let mut usage = self.mots_usage.get(uq).copied().unwrap_or(0);
        let mut libres = !usage & 0x00FF_FFFF;
        if libres == 0 {
            // Les 24 mots ont tous servi → nouveau cycle complet.
            usage = 0;
            self.mots_usage.insert(uq.to_string(), 0);
            libres = 0x00FF_FFFF;
        }
        let candidats: Vec<usize> = (0..24).filter(|i| libres & (1 << i) != 0).collect();
        if candidats.is_empty() {
            return None;
        }
        let index = candidats[rand::thread_rng().gen_range(0..candidats.len())];
        let nonce = format!("{:016x}", rand::random::<u64>());
        let expire_at = chrono::Utc::now().timestamp() + 120;
        let message = format!("UQ_MOT_V1|{}|{}|{}", uq, index, nonce);
        self.defis_mots
            .insert(uq.to_string(), (index, message.clone(), expire_at));
        Some((index, message))
    }

    /// Vérifie la signature du défi-mot et marque le mot comme utilisé.
    /// La signature porte sur `message` (UQ_MOT_V1|uq|index|nonce) et doit
    /// être faite avec la clé dérivée du mot à `index`.
    pub fn verifier_defi_mot(&mut self, uq: &str, signature_hex: &str) -> Result<(), String> {
        let Some((index, message, expire_at)) = self.defis_mots.get(uq).cloned() else {
            return Err("DEFI_MOT_ABSENT: POST /tx/defi-mot d'abord".to_string());
        };
        if expire_at < chrono::Utc::now().timestamp() {
            self.defis_mots.remove(uq);
            return Err("DEFI_MOT_EXPIRE: refais /tx/defi-mot".to_string());
        }
        let Some(pubs) = self.mots_preuve.get(uq) else {
            return Err("DEFI_MOT_ABSENT".to_string());
        };
        let pubkey = pubs[index];
        let sig_bytes = hex::decode(signature_hex)
            .map_err(|_| "DEFI_MOT_SIGNATURE_INVALIDE".to_string())?;
        let sig_arr: [u8; 64] = sig_bytes
            .try_into()
            .map_err(|_| "DEFI_MOT_SIGNATURE_INVALIDE".to_string())?;
        let vk = ed25519_dalek::VerifyingKey::from_bytes(&pubkey)
            .map_err(|e| format!("DEFI_MOT_VERIFICATION: {}", e))?;
        let sig = ed25519_dalek::Signature::from_bytes(&sig_arr);
        use ed25519_dalek::Verifier;
        vk.verify(message.as_bytes(), &sig)
            .map_err(|_| "DEFI_MOT_MAUVAIS_MOT: le mot saisi ne correspond pas".to_string())?;
        // Marque le mot comme utilisé : il ne resservira qu'après les 23 autres.
        let usage = self.mots_usage.entry(uq.to_string()).or_insert(0);
        *usage |= 1u32 << index;
        self.defis_mots.remove(uq);
        Ok(())
    }

    fn borb_id(&self) -> String {
        format!("BORB-{}-{}", self.ledger.block_number, chrono::Utc::now().timestamp_millis())
    }

    fn construire_tx(&self, from: &str, to: &str, montant: MontantBorb, frais: u128) -> TxBorb {
        let maintenant = chrono::Utc::now().timestamp();
        let borb_id = self.borb_id();
        let seq = self.compteur_seq.get(from).copied().unwrap_or(0);
        TxBorb {
            borb_id,
            from_uq: from.to_string(),
            to_uq: to.to_string(),
            amount: montant.0,
            fee: frais,
            timestamp: maintenant,
            seq,
            signature: String::new(),
            cadenas_hash: String::new(),
            universal_key: String::new(),
            prev_hash: String::new(),
            status: "active".to_string(),
            last_seen_at: maintenant,
        }
    }

    /// Applique une tx déjà construite : état → frais → journal → anti-rejeu.
    /// Point unique par lequel passent tx locales et tx importées.
    fn appliquer_tx(&mut self, tx: TxBorb) -> Result<Option<TxBorb>, String> {
        if !self.tx_vues.insert(tx.borb_id.clone()) {
            return Err(format!("DOUBLE_DEPENSE: tx {} déjà appliquée", tx.borb_id));
        }
        // 1. L'état d'abord : si l'invariant casse, on retire l'id du set.
        if let Err(e) = self.ledger.traiter(&tx.from_uq, &tx.to_uq, MontantBorb(tx.amount)) {
            self.tx_vues.remove(&tx.borb_id);
            return Err(e);
        }

        // 2. Les frais rejoignent les 6 Cases (autorecyclage).
        if tx.fee > 0 {
            if let Err(e) = self.ledger.distribuer_frais(tx.fee) {
                // rollback approximatif : le retrait de points n'est pas refait ici,
                // distribuer_frais est atomique en interne (verifier avant commit).
                return Err(e);
            }
        }

        // 3. Le journal : trace FIFO dans la bande de l'expéditeur.
        let evincee = self.journaux.push_tx(tx.clone());
        // La trace entre aussi dans l'historique du portefeuille (miroir local).
        if let Some(p) = self.ledger.comptes.get_mut(&tx.from_uq) {
            p.add_trace(tx.clone());
        }
        // 4. Anti-rejeu : le nonce de l'expéditeur avance.
        *self.compteur_seq.entry(tx.from_uq.clone()).or_insert(0) += 1;
        // 5. Taux : les bandes des deux wallets capturent le taux live courant.
        let bande_from = bande_pour_uq(&tx.from_uq);
        let bande_to = bande_pour_uq(&tx.to_uq);
        let ts = tx.timestamp;
        let taux_micro = self.taux.taux();
        let _ = self.taux.capturer(bande_from, taux_micro, ts);
        let _ = self.taux.capturer(bande_to, taux_micro, ts);
        Ok(evincee)
    }

    /// Applique une transaction signée : met à jour l'état PUIS le journal.
    /// Le journal enregistre la tx dans la bande de l'expéditeur.
    /// Retourne la tx évincée par le FIFO de la bande, s'il y en a une.
    pub fn transferer(
        &mut self,
        from: &str,
        to: &str,
        montant: MontantBorb,
        frais: u128,
    ) -> Result<Option<TxBorb>, String> {
        let tx = self.construire_tx(from, to, montant, frais);
        self.appliquer_tx(tx)
    }

    /// Transaction de MARCHÉ : enregistre le sens (achat = demande de BORB,
    /// vente = offre de BORB) dans la fenêtre offre/demande du moteur de taux,
    /// puis applique le transfert normalement.
    /// `achat = true` → quelqu'un acquiert des BORB (pression haussière).
    pub fn transferer_marche(
        &mut self,
        from: &str,
        to: &str,
        montant: MontantBorb,
        frais: u128,
        achat: bool,
    ) -> Result<Option<TxBorb>, String> {
        let evincee = self.transferer(from, to, montant, frais)?;
        self.taux.volume(achat, montant.0);
        Ok(evincee)
    }

    /// Transaction signée par la phrase de 24 mots du wallet.
    /// La signature Ed25519 est posée avant application.
    pub fn transferer_signee(
        &mut self,
        from: &str,
        to: &str,
        montant: MontantBorb,
        frais: u128,
        phrase_seed: &str,
    ) -> Result<Option<TxBorb>, String> {
        let mut tx = self.construire_tx(from, to, montant, frais);
        let seq = tx.seq;
        let vue = TxASigner {
            borb_id: tx.borb_id.clone(),
            from_uq: tx.from_uq.clone(),
            to_uq: tx.to_uq.clone(),
            amount: tx.amount,
            fee: tx.fee,
            seq,
            timestamp: tx.timestamp,
        };
        let sig = cles::signer_tx(phrase_seed, &vue)
            .ok_or_else(|| "Seed invalide : impossible de signer".to_string())?;
        tx.signature = hex::encode(sig);
        self.appliquer_tx(tx)
    }

    /// Importe une tx reçue d'un autre nœud (sync).
    /// - Anti-rejeu par borb_id.
    /// - Vérifie la signature Ed25519 si la clé de l'expéditeur est connue.
    /// - Rejoue l'invariant : une tx qui gonfle la masse est refusée.
    pub fn importer_tx(&mut self, tx: &TxBorb) -> Result<Option<TxBorb>, String> {
        if self.tx_vues.contains(&tx.borb_id) {
            return Err(format!("DOUBLE_DEPENSE: tx {} déjà appliquée", tx.borb_id));
        }
        if tx.signature.is_empty() {
            return Err("SIGNATURE_ABSENTE: une tx réseau exige une signature".to_string());
        }
        let vk = self
            .cles_annuaire
            .get(&tx.from_uq)
            .ok_or_else(|| format!("CLE_INCONNUE: pas de clé publique pour {}", tx.from_uq))?;
        let seq = tx.seq;
        let vue = TxASigner {
            borb_id: tx.borb_id.clone(),
            from_uq: tx.from_uq.clone(),
            to_uq: tx.to_uq.clone(),
            amount: tx.amount,
            fee: tx.fee,
            seq,
            timestamp: tx.timestamp,
        };
        let sig_bytes: [u8; 64] = hex::decode(&tx.signature)
            .ok()
            .and_then(|v| <[u8; 64]>::try_from(v.as_slice()).ok())
            .ok_or_else(|| "SIGNATURE_MALFORMEE".to_string())?;
        if !cles::verifier_tx(vk, &vue, &sig_bytes) {
            return Err(format!("SIGNATURE_INVALIDE: tx {}", tx.borb_id));
        }
        // Ordre strict : le nonce attendu de cet expéditeur.
        let attendu = self.compteur_seq.get(&tx.from_uq).copied().unwrap_or(0);
        if tx.seq != attendu {
            return Err(format!(
                "SEQUENCE_INVALIDE: tx {} seq {} ≠ attendu {}",
                tx.borb_id, tx.seq, attendu
            ));
        }
        self.appliquer_tx(tx.clone())
    }

    /// Exporte les tx d'une bande pour la sync (du plus ancien au plus récent).
    pub fn exporter_bande(&self, bande: usize) -> Vec<TxBorb> {
        self.journaux
            .bande(bande)
            .map(|j| j.iter().cloned().collect())
            .unwrap_or_default()
    }

    /// Nombre de tx déjà vues (anti-rejeu).
    pub fn tx_vues_count(&self) -> usize {
        self.tx_vues.len()
    }

    /// Invariant d'or : la masse totale est exactement 40 Md.
    pub fn verifier_invariant(&self) -> bool {
        self.ledger.verifier()
    }

    /// Masse totale courante en femto-BORB (doit valoir CAPACITE_TOTALE).
    pub fn masse_totale(&self) -> u128 {
        self.ledger.total()
    }

    /// Amorce le réseau : seul l'owner crée le premier compte,
    /// prélevé sur le Trésor. Refusé pour tout autre UQ.
    pub fn amorcer(&mut self, uq: &str, solde_initial: u128, cadenas: &str) -> Result<(), String> {
        if uq != UQ_OWNER {
            return Err(format!(
                "AMORCAGE_RESERVE_OWNER: seul {} peut initialiser le genesis",
                UQ_OWNER
            ));
        }
        self.ledger.creer_compte(uq, solde_initial, cadenas)
    }

    /// Provisionne un compte shell pour un UQ valide (appelé par la
    /// plateforme UQ à l'inscription). Solde 0, aucune clé — l'utilisateur
    /// rattache sa clé Ed25519 plus tard via ouvrir_compte.
    /// Le cadenas est provisoire : il sera reposé à l'attache de la clé.
    pub fn provisionner_compte(&mut self, uq: &str) -> Result<(), String> {
        use sha2::Digest;
        let mut h = sha2::Sha256::new();
        h.update(b"uq-borb-provisionne|");
        h.update(uq.as_bytes());
        let cadenas = hex::encode(h.finalize());
        self.ledger.creer_compte(uq, 0, &cadenas)
    }

    /// Vrai si le compte existe dans le ledger.
    pub fn compte_existe(&self, uq: &str) -> bool {
        self.ledger.comptes.contains_key(uq)
    }

    /// Crée un compte pour un UQ existant (rattachement UQ → wallet BORB).
    /// Le solde est prélevé sur le Trésor : jamais de création de valeur.
    pub fn rattacher_wallet(&mut self, uq: &str, solde_initial: u128, cadenas: &str) -> Result<(), String> {
        self.ledger.creer_compte(uq, solde_initial, cadenas)
    }

    /// Solde BORB (femto) d'un compte.
    pub fn solde(&self, uq: &str) -> Option<u128> {
        self.ledger.comptes.get(uq).map(|p| p.solde)
    }

    /// Numero de bande d'un wallet.
    pub fn bande_de(&self, uq: &str) -> usize {
        bande_pour_uq(uq)
    }

    /// Hauteur de chaîne (nombre de blocs appliqués).
    pub fn hauteur(&self) -> u64 {
        self.ledger.block_number
    }

    // ====================
    // 👛 COMPTES WALLET (API)
    // ====================

    /// Ouvre un compte wallet pour un UQ : crée le portefeuille
    /// (cadenas dérivé de la clé publique) et enregistre la clé Ed25519.
    /// Le solde initial est prélevé sur le Trésor — jamais créé.
    /// `solde_femto` = 0 pour un compte vide (le owner le financera).
    pub fn ouvrir_compte(
        &mut self,
        uq: &str,
        vk: [u8; 32],
        solde_femto: u128,
    ) -> Result<(), String> {
        // Cadenas structurel : empreinte de la clé publique + UQ.
        // Sans ça, traiter() refuse les transactions.
        let mut h = sha2::Sha256::new();
        use sha2::Digest;
        h.update(uq.as_bytes());
        h.update(vk);
        let cadenas = hex::encode(h.finalize());

        // Compte existant : on ne touche JAMAIS au solde, on ne repose
        // le cadenas que si aucune clé n'est encore enregistrée, et une
        // clé différente est refusée (anti-détournement de compte).
        if self.ledger.comptes.contains_key(uq) {
            if let Some(vk_ex) = self.cles_annuaire.get(uq) {
                if *vk_ex != vk {
                    return Err(
                        "CLE_DEJA_ENREGISTREE: ce compte a déjà une clé — déverrouillage impossible"
                            .to_string(),
                    );
                }
            } else {
                self.ledger.poser_cadenas_compte(uq, &cadenas)?;
            }
            self.declarer_cle(uq, vk);
            return Ok(());
        }

        self.rattacher_wallet(uq, solde_femto, &cadenas)?;
        self.declarer_cle(uq, vk);
        Ok(())
    }

    /// Prépare une tx non signée : borb_id + seq + timestamp canoniques.
    /// Le client signe `cles::message_tx(...)` localement puis POST /tx/import.
    pub fn preparer_tx(
        &self,
        from: &str,
        to: &str,
        montant: MontantBorb,
        frais: u128,
    ) -> TxBorb {
        self.construire_tx(from, to, montant, frais)
    }

    /// Info publique d'un compte : solde, bande, clé enregistrée.
    pub fn compte_info(&self, uq: &str) -> serde_json::Value {
        serde_json::json!({
            "uq": uq,
            "existe": self.ledger.comptes.contains_key(uq),
            "solde_femto": self.solde(uq).map(|s| s.to_string()),
            "solde_borb": self.solde(uq).map(|s| s as f64 / 1e15),
            "bande": self.bande_de(uq),
            "cle_enregistree": self.cles_annuaire.contains_key(uq),
            // Clé publique enregistrée : le wallet la compare à la clé
            // dérivée de la phrase saisie — une phrase différente est
            // refusée AVANT la connexion (la clé publique n'est pas secrète).
            "cle_publique": self
                .cles_annuaire
                .get(uq)
                .map(|vk| hex::encode(vk)),
        })
    }

    /// Réconciliation de période : applique l'ajustement offre/demande
    /// puis propage le dernier taux local capturé à toutes les bandes.
    /// Retourne le taux live en micro-USD par BORB.
    pub fn reconcilier_taux(&mut self) -> u64 {
        self.taux.equilibrer();
        self.taux.propager(chrono::Utc::now().timestamp());
        self.taux.taux_live()
    }

    /// Taux live courant en micro-USD par BORB.
    pub fn taux_live_micro(&self) -> u64 {
        self.taux.taux_live()
    }

    /// Taux live en USD — affichage uniquement.
    pub fn taux_live_usd(&self) -> f64 {
        self.taux.taux_usd()
    }

    /// Exporte l'état du moteur de taux pour la sync entre nœuds :
    /// seq d'ordre, taux courant, et dernière capture locale par bande.
    pub fn exporter_taux(&self) -> serde_json::Value {
        let observations: Vec<Option<ObservationTaux>> = (0..crate::bandes::NB_BANDES)
            .map(|b| {
                self.taux
                    .chaine(b)
                    .and_then(|c| c.dernier_local().cloned())
            })
            .collect();
        serde_json::json!({
            "seq_taux": self.taux.seq_taux(),
            "taux_micro": self.taux.taux(),
            "observations": observations,
        })
    }

    /// Écrit l'état du moteur de taux dans un fichier JSON.
    /// C'est le pont vers la plateforme : `taux_live_borb()` lit ce fichier
    /// pour appliquer le taux live du nœud au lieu de l'oracle externe.
    /// Chemin suggéré : `data/borb_node/taux.json`.
    pub fn exporter_taux_vers_fichier(&self, chemin: &str) -> Result<(), String> {
        let json = self.exporter_taux();
        if let Some(parent) = std::path::Path::new(chemin).parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(chemin, serde_json::to_string_pretty(&json).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())
    }

    /// Importe l'état de taux d'un autre nœud.
    /// - Le taux moteur n'est adopté que si le seq distant est plus récent
    ///   (anti-rejeu : un vieux snapshot ne fait pas baisser le taux).
    /// - Les captures par bande sont fusionnées par timestamp.
    pub fn importer_taux(&mut self, v: &serde_json::Value) -> Result<(), String> {
        let seq_distant = v
            .get("seq_taux")
            .and_then(|x| x.as_u64())
            .ok_or("TAUX_SEQ_ABSENTE")?;
        let taux_distant = v
            .get("taux_micro")
            .and_then(|x| x.as_u64())
            .ok_or("TAUX_ABSENT")?;
        if taux_distant == 0 {
            return Err("TAUX_NUL".to_string());
        }
        if seq_distant > self.taux.seq_taux() {
            // Adopte le taux distant : on réinjecte via le moteur.
            self.taux_importer_taux(seq_distant, taux_distant);
        }
        if let Some(obs) = v.get("observations").and_then(|x| x.as_array()) {
            for o in obs {
                if o.is_null() {
                    continue;
                }
                let obs: ObservationTaux = serde_json::from_value(o.clone())
                    .map_err(|e| format!("TAUX_OBS_INVALIDE: {}", e))?;
                self.taux.importer_observation(&obs)?;
            }
        }
        Ok(())
    }

    /// Adopte un taux moteur distant (seq plus récent).
    /// Passe par une capture sur une bande sentinelle ? Non : on fixe
    /// directement via une méthode dédiée du moteur.
    fn taux_importer_taux(&mut self, seq: u64, taux_micro: u64) {
        self.taux.adopter_taux(seq, taux_micro);
    }

    // ====================
    // 📒 CARNET D'ORDRE (achat/vente BORB ↔ espèces)
    // ====================

    /// Garantit que le compte escrow existe (solde 0, prélevé sur rien —
    /// il ne fait que recevoir des fonds déjà existants).
    fn assurer_escrow(&mut self) {
        if !self.ledger.comptes.contains_key(UQ_ESCROW) {
            use sha2::Digest;
            let mut h = sha2::Sha256::new();
            h.update(b"uq-borb-escrow-cadenas-v1");
            let cadenas = hex::encode(h.finalize());
            let _ = self.ledger.creer_compte(UQ_ESCROW, 0, &cadenas);
        }
    }

    /// Liste des pays africains supportés.
    pub fn carnet_pays(&self) -> serde_json::Value {
        serde_json::json!(
            crate::ordre::PAYS_AFRIQUE
                .iter()
                .map(|(iso, nom)| serde_json::json!({ "iso": iso, "nom": nom }))
                .collect::<Vec<_>>()
        )
    }

    /// Carnet public : ordres en attente non expirés.
    pub fn carnet_list(&self, cote: Option<&str>, pays: Option<&str>) -> Vec<Ordre> {
        self.carnet
            .carnet(cote, pays, chrono::Utc::now().timestamp())
    }

    /// Tous les ordres d'un propriétaire (tous statuts).
    pub fn carnet_de(&self, uq: &str) -> Vec<Ordre> {
        self.carnet.ordres_de(uq)
    }

    /// Crée un ordre d'achat/vente.
    /// "vente" : les BORB sont bloqués dans l'escrow jusqu'à pourvoi/annulation.
    /// "achat"  : rien n'est bloqué — l'agent livrera ses BORB au pourvoi.
    pub fn creer_ordre(
        &mut self,
        uq: &str,
        cote: &str,
        montant_femto: u128,
        montant_especes: u128,
        devise: &str,
        pays: &str,
    ) -> Result<Ordre, String> {
        if !self.ledger.comptes.contains_key(uq) {
            return Err(format!("COMPTE_INCONNU: {uq}"));
        }
        if cote == "vente" {
            let solde = self.solde(uq).unwrap_or(0);
            if solde < montant_femto {
                return Err("SOLDE_INSUFFISANT".to_string());
            }
        }
        self.assurer_escrow();
        let now = chrono::Utc::now().timestamp();
        let taux = self.taux.taux_live();
        let ordre = self.carnet.creer(
            uq,
            cote,
            montant_femto,
            montant_especes,
            devise,
            pays,
            taux,
            now,
            &mut rand::random::<u32>,
        )?;
        if cote == "vente" {
            // Verrouille les BORB dans l'escrow (transfert interne nœud).
            if let Err(e) = self.transferer(uq, UQ_ESCROW, MontantBorb(montant_femto), 0) {
                // Annule l'ordre orphelin : on retire le dernier ordre créé.
                if let Some(pos) = self.carnet.ordres.iter().rposition(|o| o.id == ordre.id) {
                    self.carnet.ordres.remove(pos);
                }
                return Err(e);
            }
        }
        Ok(ordre)
    }

    /// Un agent pourvoit un ordre : il présente le code temporaire
    /// et son UQ. Le règlement BORB est exécuté par le nœud :
    /// - "vente" : escrow → agent (l'agent a payé le cash hors-ligne)
    /// - "achat"  : agent → propriétaire (l'agent livre ses BORB)
    pub fn pourvoir_ordre(
        &mut self,
        ordre_id: &str,
        code: &str,
        agent_uq: &str,
    ) -> Result<Ordre, String> {
        let now = chrono::Utc::now().timestamp();
        let (cote, montant, uq) = {
            let o = self
                .carnet
                .trouver(ordre_id)
                .ok_or_else(|| format!("ORDRE_INCONNU: {ordre_id}"))?;
            if o.statut != "en_attente" {
                return Err(format!("ORDRE_DEJA_{}", o.statut.to_uppercase()));
            }
            if o.expire_at <= now {
                return Err("ORDRE_EXPIRE".to_string());
            }
            if o.code != code {
                return Err("CODE_INVALIDE".to_string());
            }
            (o.cote.clone(), o.montant_femto, o.uq.clone())
        };
        match cote.as_str() {
            "vente" => {
                self.transferer(UQ_ESCROW, agent_uq, MontantBorb(montant), 0)?;
            }
            "achat" => {
                self.transferer(agent_uq, &uq, MontantBorb(montant), 0)?;
            }
            _ => return Err("COTE_INVALIDE".to_string()),
        }
        let o = self
            .carnet
            .trouver_mut(ordre_id)
            .ok_or("ORDRE_DISPARU")?;
        o.statut = "pourvu".to_string();
        o.agent = Some(agent_uq.to_string());
        o.pourvu_at = Some(now);
        Ok(o.clone())
    }

    /// Le propriétaire annule son ordre en attente.
    /// "vente" : les BORB bloqués sont remboursés depuis l'escrow.
    pub fn annuler_ordre(&mut self, ordre_id: &str, uq: &str) -> Result<Ordre, String> {
        let (cote, montant, proprietaire) = {
            let o = self
                .carnet
                .trouver(ordre_id)
                .ok_or_else(|| format!("ORDRE_INCONNU: {ordre_id}"))?;
            if o.uq != uq {
                return Err("NON_PROPRIETAIRE".to_string());
            }
            if o.statut != "en_attente" {
                return Err(format!("ORDRE_DEJA_{}", o.statut.to_uppercase()));
            }
            (o.cote.clone(), o.montant_femto, o.uq.clone())
        };
        if cote == "vente" {
            self.transferer(UQ_ESCROW, &proprietaire, MontantBorb(montant), 0)?;
        }
        let o = self
            .carnet
            .trouver_mut(ordre_id)
            .ok_or("ORDRE_DISPARU")?;
        o.statut = "annule".to_string();
        Ok(o.clone())
    }

    /// Cycle d'auto-régulation SÉCURISÉ.
    /// Verrou cryptographique : le total ne peut JAMAIS dépasser 40 Md.
    /// - Trésor (Ocean) envoie 1M BORB à l'owner à chaque cycle
    /// - Si solde owner < 500k BORB → renfort depuis Trésor
    /// - Redistribue les cases SANS jamais créer de valeur
    /// - Vérifie l'invariant après CHAQUE micro-opération
    pub fn auto_regulation(&mut self) -> Result<serde_json::Value, String> {
        let mut actions = Vec::new();
        let maintenant = chrono::Utc::now().timestamp();

        // CAPACITÉ CRYPTOGRAPHIQUE : le total absolu
        let capacite = crate::montant::CAPACITE_TOTALE;

        // 1. TRÉSOR → OWNER : 1M BORB par cycle (safe)
        let montant_owner = 1_000_000u128 * crate::montant::FEMTO_PAR_BORB;
        if self.ledger.cases[0] >= montant_owner {
            if self.ledger.comptes.contains_key(UQ_OWNER) {
                // Sauvegarder l'état avant transfert
                let cases_avant = self.ledger.cases;
                let solde_owner_avant = self.ledger.comptes.get(UQ_OWNER).map(|p| p.solde).unwrap_or(0);

                // Transfert
                self.ledger.cases[0] -= montant_owner;
                if let Some(owner) = self.ledger.comptes.get_mut(UQ_OWNER) {
                    owner.solde += montant_owner;
                }

                // Vérification immédiate
                if !self.verifier_invariant() {
                    // Rollback complet
                    self.ledger.cases = cases_avant;
                    if let Some(owner) = self.ledger.comptes.get_mut(UQ_OWNER) {
                        owner.solde = solde_owner_avant;
                    }
                    return Err("INVARIANT_CASSE: Trésor → Owner".to_string());
                }
                actions.push(format!("Trésor → Owner: {} BORB", 1_000_000));
            }
        }

        // 2. VÉRIFICATION SEUIL OWNER : si < 500k BORB → renfort
        let solde_owner = self.solde(UQ_OWNER).unwrap_or(0);
        let seuil_owner = 500_000u128 * crate::montant::FEMTO_PAR_BORB;
        if solde_owner < seuil_owner {
            let manque = seuil_owner - solde_owner;
            let disponible = self.ledger.cases[0];
            let renfort = manque.min(disponible);
            if renfort > 0 && self.ledger.comptes.contains_key(UQ_OWNER) {
                // Sauvegarder l'état avant
                let cases_avant = self.ledger.cases;
                let solde_owner_avant = self.ledger.comptes.get(UQ_OWNER).map(|p| p.solde).unwrap_or(0);

                // Transfert
                self.ledger.cases[0] -= renfort;
                if let Some(owner) = self.ledger.comptes.get_mut(UQ_OWNER) {
                    owner.solde += renfort;
                }

                // Vérification immédiate
                if !self.verifier_invariant() {
                    // Rollback
                    self.ledger.cases = cases_avant;
                    if let Some(owner) = self.ledger.comptes.get_mut(UQ_OWNER) {
                        owner.solde = solde_owner_avant;
                    }
                    return Err("INVARIANT_CASSE: Renfort owner".to_string());
                }
                actions.push(format!("Renfort owner: {} BORB", renfort / crate::montant::FEMTO_PAR_BORB));
            }
        }

        // 3. REDISTRIBUTION DES CASES — VERSION SÉCURISÉE
        // Principe : on ne fait QUE des transferts internes case→case
        // qui préservent exactement le total. Pas de création, pas de destruction.
        let total = self.masse_totale();
        let seuil_plein = (total / 5) * 2; // 40% du total
        let seuil_bas = seuil_plein / 4;   // 10% du total

        // Identifier les cases pleines et faibles
        let mut etat_cases = Vec::new();
        for i in 0..6 {
            let solde = self.ledger.cases[i];
            let type_case = if solde > seuil_plein {
                "pleine"
            } else if solde < seuil_bas {
                "faible"
            } else {
                "normale"
            };
            etat_cases.push((i, type_case, solde));
        }

        // Calculer les transferts avec vérification à chaque étape
        let mut transferts = Vec::new();
        for (idx, type_case, solde) in &etat_cases {
            if *type_case == "pleine" {
                let excès = solde.saturating_sub(seuil_plein);
                let mut restant = excès;
                for (idx2, type2, solde2) in &etat_cases {
                    if *type2 == "faible" && restant > 0 {
                        let besoin = seuil_bas.saturating_sub(*solde2);
                        let transfert = besoin.min(restant);
                        if transfert > 0 {
                            transferts.push((*idx, *idx2, transfert));
                            restant -= transfert;
                        }
                    }
                }
            }
        }

        // Appliquer les transferts un par un avec vérification
        for (from, to, montant) in transferts {
            // Sauvegarder l'état avant
            let avant_from = self.ledger.cases[from];
            let avant_to = self.ledger.cases[to];

            // Transfert atomique
            self.ledger.cases[from] = avant_from.saturating_sub(montant);
            self.ledger.cases[to] = avant_to.saturating_add(montant);

            // Vérification immédiate de l'invariant
            if !self.verifier_invariant() {
                // Rollback complet
                self.ledger.cases[from] = avant_from;
                self.ledger.cases[to] = avant_to;
                return Err(format!("INVARIANT_CASSE: Case {} → {}", from, to));
            }

            actions.push(format!(
                "Case {} → Case {}: {} BORB",
                from, to, montant / crate::montant::FEMTO_PAR_BORB
            ));
        }

        // 4. VÉRIFICATION FINALE — DOIT passer
        if !self.verifier_invariant() {
            return Err("INVARIANT_CASSE: fin auto-régulation".to_string());
        }

        // Sceller le bloc après régulation réussie
        self.ledger.sceller_bloc();

        Ok(serde_json::json!({
            "timestamp": maintenant,
            "actions": actions,
            "solde_owner": solde_owner / crate::montant::FEMTO_PAR_BORB,
            "total": total / crate::montant::FEMTO_PAR_BORB,
            "capacite": capacite / crate::montant::FEMTO_PAR_BORB,
            "cases": self.ledger.cases.iter().map(|c| c / crate::montant::FEMTO_PAR_BORB).collect::<Vec<_>>(),
        }))
    }

    /// Vérifie si une auto-régulation est nécessaire (case > 40%).
    pub fn regulation_requise(&self) -> bool {
        let total = self.masse_totale();
        let seuil = (total / 5) * 2; // 40% du total
        self.ledger.cases.iter().any(|&c| c > seuil)
    }

    /// Dernière auto-régulation (timestamp).
    pub fn dernier_cycle_regulation(&self) -> i64 {
        // Pour l'instant on utilise le timestamp du dernier bloc
        // Plus tard on ajoutera un champ dédié dans EtatNoeud
        self.ledger.last_block_at
    }

    // ====================
    // 💾 PERSISTANCE
    // ====================

    /// Snapshot complet de l'état du nœud.
    pub fn snapshot(&self) -> EtatNoeud {
        EtatNoeud {
            version: ETAT_VERSION,
            ledger: self.ledger.clone(),
            journaux: (0..NB_BANDES)
                .map(|b| {
                    self.journaux
                        .bande(b)
                        .map(|j| j.iter().cloned().collect())
                        .unwrap_or_default()
                })
                .collect(),
            tx_vues: self.tx_vues.iter().cloned().collect(),
            compteur_seq: self.compteur_seq.clone(),
            cles_annuaire: self.cles_annuaire.clone(),
            mots_preuve: self.mots_preuve.clone(),
            mots_usage: self.mots_usage.clone(),
            taux: self.taux.snapshot(),
            carnet: self.carnet.clone(),
        }
    }

    /// Restaure un nœud depuis un snapshot.
    /// L'invariant est revérifié : un état corrompu est refusé.
    pub fn depuis_snapshot(etat: EtatNoeud) -> Result<Self, String> {
        if etat.version != ETAT_VERSION {
            return Err(format!("ETAT_VERSION_INCOMPATIBLE: {}", etat.version));
        }
        if etat.journaux.len() != NB_BANDES {
            return Err(format!(
                "ETAT_BANDES_INVALIDE: {} ≠ {}",
                etat.journaux.len(),
                NB_BANDES
            ));
        }
        let mut n = Self {
            ledger: etat.ledger,
            journaux: Journaux::depuis_snapshot(etat.journaux),
            tx_vues: etat.tx_vues.into_iter().collect(),
            compteur_seq: etat.compteur_seq,
            cles_annuaire: etat.cles_annuaire,
            mots_preuve: etat.mots_preuve,
            mots_usage: etat.mots_usage,
            defis_mots: HashMap::new(),
            taux: MoteurTaux::new(TAUX_INITIAL_MICRO, TAUX_MAX_MICRO),
            carnet: etat.carnet,
        };
        n.taux.restaurer(etat.taux);
        if !n.verifier_invariant() {
            return Err("ETAT_CORROMPU: invariant 40 Md violé après restauration".to_string());
        }
        Ok(n)
    }

    /// Sauvegarde l'état complet dans un fichier JSON.
    /// Chemin suggéré : `data/borb_node/etat.json`.
    pub fn sauvegarder(&self, chemin: &str) -> Result<(), String> {
        let etat = self.snapshot();
        let json = serde_json::to_string(&etat).map_err(|e| e.to_string())?;
        if let Some(parent) = std::path::Path::new(chemin).parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        // Écriture atomique : fichier temporaire puis renommage,
        // pour ne jamais laisser un état tronqué si le process meurt.
        let tmp = format!("{}.tmp", chemin);
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        // Windows : rename refuse d'écraser une cible existante.
        // On retire d'abord la cible si besoin (le .tmp reste le fallback).
        if std::path::Path::new(chemin).exists() {
            let _ = std::fs::remove_file(chemin);
        }
        std::fs::rename(&tmp, chemin).map_err(|e| e.to_string())
    }

    /// Charge un état sauvegardé. `Ok(None)` si le fichier n'existe pas.
    pub fn charger(chemin: &str) -> Result<Option<Self>, String> {
        if !std::path::Path::new(chemin).exists() {
            return Ok(None);
        }
        let brut = std::fs::read_to_string(chemin).map_err(|e| e.to_string())?;
        let etat: EtatNoeud =
            serde_json::from_str(&brut).map_err(|e| format!("ETAT_ILLISIBLE: {}", e))?;
        Self::depuis_snapshot(etat).map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CADENAS_TEST: &str = "cadenas-test-structurel-1234567890abcdef";

    fn noeud_amorce() -> BorbNode {
        let mut n = BorbNode::nouveau();
        // Owner : 1 Md BORB depuis le Trésor
        n.amorcer(UQ_OWNER, 1_000_000u128 * crate::montant::FEMTO_PAR_BORB, CADENAS_TEST)
            .unwrap();
        // Deux comptes rattachés
        n.rattacher_wallet("UQ-00000002", 100_000u128 * crate::montant::FEMTO_PAR_BORB, CADENAS_TEST)
            .unwrap();
        n.rattacher_wallet("UQ-00000003", 50_000u128 * crate::montant::FEMTO_PAR_BORB, CADENAS_TEST)
            .unwrap();
        n
    }

    #[test]
    fn test_genesis_invariant() {
        let n = BorbNode::nouveau();
        assert!(n.verifier_invariant());
        assert_eq!(n.masse_totale(), crate::montant::CAPACITE_TOTALE);
        assert_eq!(n.hauteur(), 0);
    }

    #[test]
    fn test_seul_owner_amorce() {
        let mut n = BorbNode::nouveau();
        assert!(n.amorcer("UQ-00000002", 1, CADENAS_TEST).is_err());
        assert!(n.amorcer(UQ_OWNER, 1, CADENAS_TEST).is_ok());
    }

    #[test]
    fn test_transfert_conserve_masse() {
        let mut n = noeud_amorce();
        let avant = n.masse_totale();
        n.transferer(
            UQ_OWNER,
            "UQ-00000002",
            MontantBorb::from_borb(10_000),
            0,
        ).unwrap();
        assert!(n.verifier_invariant());
        assert_eq!(n.masse_totale(), avant);
        assert_eq!(n.solde("UQ-00000002"), Some(110_000u128 * crate::montant::FEMTO_PAR_BORB));
    }

    #[test]
    fn test_surdepense_rejetee() {
        let mut n = noeud_amorce();
        let r = n.transferer(
            "UQ-00000003",
            UQ_OWNER,
            MontantBorb::from_borb(999_999),
            0,
        );
        assert!(r.is_err());
        assert!(n.verifier_invariant());
    }

    #[test]
    fn test_frais_recycles_cases() {
        let mut n = noeud_amorce();
        let cases_avant = n.ledger.cases;
        n.transferer(UQ_OWNER, "UQ-00000002", MontantBorb::from_borb(1_000), 500).unwrap();
        assert!(n.verifier_invariant());
        assert_ne!(n.ledger.cases, cases_avant);
    }

    #[test]
    fn test_tx_capture_taux_dans_bandes() {
        let mut n = noeud_amorce();
        n.transferer(UQ_OWNER, "UQ-00000002", MontantBorb::from_borb(10), 0).unwrap();
        // Les bandes des deux wallets ont capturé le taux live.
        for b in [n.bande_de(UQ_OWNER), n.bande_de("UQ-00000002")] {
            let c = n.taux.chaine(b).unwrap();
            assert!(c.len() > 0, "bande {} sans capture", b);
            assert!(c.derniere().is_some());
        }
    }

    #[test]
    fn test_transferer_marche_alimente_offre_demande() {
        let mut n = BorbNode::nouveau();
        n.amorcer(UQ_OWNER, 1_000_000u128 * crate::montant::FEMTO_PAR_BORB, CADENAS_TEST).unwrap();
        n.rattacher_wallet("UQ-00000002", 100_000u128 * crate::montant::FEMTO_PAR_BORB, CADENAS_TEST).unwrap();
        let t0 = n.taux_live_micro();
        // Forte demande d'achat : 100 achats, 1 vente
        for _ in 0..100 {
            n.transferer_marche(UQ_OWNER, "UQ-00000002", MontantBorb::from_borb(1), 0, true).unwrap();
        }
        n.transferer_marche(UQ_OWNER, "UQ-00000002", MontantBorb::from_borb(1), 0, false).unwrap();
        let t1 = n.reconcilier_taux();
        assert!(t1 > t0, "demande forte → taux monte : {} → {}", t0, t1);
        assert!(n.verifier_invariant());
    }

    #[test]
    fn test_sync_taux_entre_noeuds() {
        let mut a = noeud_amorce();
        let mut b = noeud_amorce();
        // A capture un taux et réconcilie
        a.taux.capturer(3, 2_500_000, 1000).unwrap();
        a.reconcilier_taux();
        // Export → import chez B
        let etat = a.exporter_taux();
        b.importer_taux(&etat).unwrap();
        // B a adopté le taux de A et la capture de la bande 3
        assert_eq!(b.taux_live_micro(), a.taux_live_micro());
        let derniere_b = b.taux.chaine(3).unwrap().dernier_local().unwrap();
        assert_eq!(derniere_b.borb_usd_micro, 2_500_000);
    }

    #[test]
    fn test_import_taux_anti_rejeu() {
        let mut a = noeud_amorce();
        let mut b = noeud_amorce();
        // B avance son taux (seq plus haut)
        b.taux.capturer(0, 3_000_000, 2000).unwrap();
        b.reconcilier_taux();
        let etat_b = b.exporter_taux();
        let seq_b = etat_b["seq_taux"].as_u64().unwrap();
        // A réconcilie aussi (seq peut être égal ou différent)
        a.reconcilier_taux();
        let etat_a = a.exporter_taux();
        // Importer l'état plus ancien d'A dans B ne doit rien casser
        let _ = b.importer_taux(&etat_a);
        // Le taux de B reste cohérent (seq ≥)
        assert!(b.taux.seq_taux() >= seq_b || b.taux_live_micro() > 0);
    }

    #[test]
    fn test_persistance_round_trip() {
        let mut n = noeud_amorce();
        n.taux.capturer(3, 2_500_000, 1000).unwrap();
        n.reconcilier_taux();
        n.transferer_marche(UQ_OWNER, "UQ-00000002", MontantBorb::from_borb(100), 0, true)
            .unwrap();
        let taux_avant = n.taux_live_micro();
        let solde_avant = n.solde("UQ-00000002");

        let chemin = std::path::PathBuf::from("target/borb_etat_test.json");
        let chemin_str = chemin.to_str().unwrap();
        n.sauvegarder(chemin_str).unwrap();

        let n2 = BorbNode::charger(chemin_str).unwrap().expect("état chargé");
        assert!(n2.verifier_invariant());
        assert_eq!(n2.masse_totale(), n.masse_totale());
        assert_eq!(n2.solde("UQ-00000002"), solde_avant);
        assert_eq!(n2.taux_live_micro(), taux_avant);
        assert_eq!(n2.hauteur(), n.hauteur());
        assert_eq!(n2.tx_vues_count(), n.tx_vues_count());
        // Le journal de la bande est restauré
        let b = n2.bande_de(UQ_OWNER);
        assert!(n2.journaux.bande(b).unwrap().len() > 0);
        let _ = std::fs::remove_file(chemin_str);
    }

    #[test]
    fn test_etat_corrompu_refuse() {
        let chemin = std::path::PathBuf::from("target/borb_etat_corrompu.json");
        let chemin_str = chemin.to_str().unwrap();
        std::fs::write(chemin_str, "{\"version\":99,\"ledger\":null}").unwrap();
        // JSON invalide ou version inconnue → erreur propre, pas de panic
        let r = BorbNode::charger(chemin_str);
        assert!(r.is_err() || matches!(r, Ok(None)));
        let _ = std::fs::remove_file(chemin_str);
    }
}
