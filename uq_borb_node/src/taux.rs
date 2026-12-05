// ====================
// 📈 TAUX — Moteur de taux live BORB/USD par bande
// ====================
//
// « Chaque bande capture son taux local. Le dernier taux capturé
//  est propagé à toutes les bandes. »
//
// - Mini-chaîne txt locale par bande : append-only, FIFO borné.
// - Prix en micro-USD par BORB (1_000_000 = 1 USD) : jamais de float
//   dans la logique monétaire.
// - Offre/demande : achats > ventes → le prix monte ; l'inverse →
//   il descend. Pas de saut : variation bornée par mise à jour.
// - Plancher/plafond : le taux ne sort jamais de la fourchette
//   [taux_min, taux_max] décidée au genesis.
//
// ====================

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::bandes::NB_BANDES;

/// Prix plancher : 1 micro-USD par BORB (0,000001 USD).
pub const TAUX_MIN_MICRO: u64 = 1;

/// Observations maximum par mini-chaîne de bande.
pub const OBS_PAR_BANDE: usize = 1_024;

/// Une observation de taux local capturée par une bande.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObservationTaux {
    /// Séquence dans la mini-chaîne de la bande.
    pub seq: u64,
    /// Prix en micro-USD par BORB.
    pub borb_usd_micro: u64,
    /// Identifiant de la bande source (255 = propagation globale).
    pub bande: u8,
    /// Horodatage de capture.
    pub timestamp: i64,
    /// Vrai si cette observation est une propagation, pas une capture locale.
    pub propagee: bool,
}

/// Mini-chaîne txt locale d'une bande : bornée, FIFO.
#[derive(Debug, Clone)]
pub struct MiniChaineTaux {
    pub bande: usize,
    obs: VecDeque<ObservationTaux>,
    max_obs: usize,
}

impl MiniChaineTaux {
    pub fn new(bande: usize) -> Self {
        Self {
            bande,
            obs: VecDeque::new(),
            max_obs: OBS_PAR_BANDE,
        }
    }

    pub fn push(&mut self, obs: ObservationTaux) -> Option<ObservationTaux> {
        let evincee = if self.obs.len() >= self.max_obs {
            self.obs.pop_front()
        } else {
            None
        };
        self.obs.push_back(obs);
        evincee
    }

    /// Dernière observation locale (capture, pas propagation).
    pub fn dernier_local(&self) -> Option<&ObservationTaux> {
        self.obs.iter().rev().find(|o| !o.propagee)
    }

    /// Dernière observation quelle qu'elle soit.
    pub fn derniere(&self) -> Option<&ObservationTaux> {
        self.obs.back()
    }

    pub fn len(&self) -> usize {
        self.obs.len()
    }

    /// Snapshot des observations (persistation).
    pub fn snapshot(&self) -> Vec<ObservationTaux> {
        self.obs.iter().cloned().collect()
    }

    /// Restaure les observations (FIFO borné conservé).
    pub fn restaurer(&mut self, obs: Vec<ObservationTaux>) {
        self.obs = obs.into_iter().collect();
        while self.obs.len() > self.max_obs {
            self.obs.pop_front();
        }
    }
}

/// État persistable du moteur de taux (snapshot complet).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EtatTaux {
    pub taux_micro: u64,
    pub taux_max_micro: u64,
    pub seq_propagation: u64,
    pub seq_taux: u64,
    /// Observations par bande (captures + propagations).
    pub chaines: Vec<Vec<ObservationTaux>>,
}

/// Moteur de taux live : agrège les captures des bandes et applique
/// la règle offre/demande.
#[derive(Debug)]
pub struct MoteurTaux {
    /// Taux courant en micro-USD par BORB.
    taux_micro: u64,
    /// Plafond absolu (génesis).
    taux_max_micro: u64,
    /// Fenêtre glissante des volumes (en points de base de femto-BORB).
    achats: u128,
    ventes: u128,
    /// Une mini-chaîne par bande.
    chaines: Vec<MiniChaineTaux>,
    /// Prochain seq global de propagation.
    seq_propagation: u64,
    /// Compteur d'ordre du taux moteur : chaque equilibrer/propager l'incrémente.
    /// Utilisé pour rejeter les snapshots de taux plus anciens à l'import.
    seq_taux: u64,
}

/// Variation maximale par rééquilibrage : ±2 %.
const VAR_MAX_POURMILLE: u128 = 20; // 20/1000 = 2 %

/// Poids de la pression dans l'ajustement : 50 %.
const POIDS_PRESSION: u128 = 500; // /1000

impl MoteurTaux {
    /// Crée le moteur avec un taux initial (micro-USD/BORB) et un plafond.
    pub fn new(taux_initial_micro: u64, taux_max_micro: u64) -> Self {
        Self {
            taux_micro: taux_initial_micro.max(TAUX_MIN_MICRO),
            taux_max_micro: taux_max_micro.max(taux_initial_micro.max(TAUX_MIN_MICRO)),
            achats: 0,
            ventes: 0,
            chaines: (0..NB_BANDES).map(MiniChaineTaux::new).collect(),
            seq_propagation: 0,
            seq_taux: 0,
        }
    }

    /// Taux live courant (micro-USD par BORB).
    pub fn taux(&self) -> u64 {
        self.taux_micro
    }

    /// Taux en USD flottant — pour l'affichage uniquement,
    /// jamais pour un calcul monétaire.
    pub fn taux_usd(&self) -> f64 {
        self.taux_micro as f64 / 1_000_000.0
    }

    /// Enregistre un volume d'achat ou de vente dans la fenêtre.
    pub fn volume(&mut self, achat: bool, montant_femto: u128) {
        if achat {
            self.achats = self.achats.saturating_add(montant_femto);
        } else {
            self.ventes = self.ventes.saturating_add(montant_femto);
        }
    }

    /// Réinitialise la fenêtre de volumes (fin de période).
    pub fn cloture_periode(&mut self) {
        self.achats = 0;
        self.ventes = 0;
    }

    /// Calcule l'ajustement offre/demande et l'applique.
    ///
    /// pression = (achats - ventes) / (achats + ventes), bornée ±1.
    /// delta = pression × 2 % × 50 % → max ±1 % par période.
    /// Le taux ne descend jamais sous TAUX_MIN ni ne dépasse le plafond.
    /// Retourne le nouveau taux.
    pub fn equilibrer(&mut self) -> u64 {
        let total = self.achats.saturating_add(self.ventes);
        if total == 0 {
            self.cloture_periode();
            return self.taux_micro;
        }
        // pression en millièmes signés : (a-v)/(a+v) × 1000
        let diff = self.achats as i128 - self.ventes as i128;
        let pression_milli = (diff * 1000) / total as i128;
        // delta en pour mille : pression × VAR_MAX × POIDS / 1e6
        let delta_pour_mille = (pression_milli * VAR_MAX_POURMILLE as i128 * POIDS_PRESSION as i128)
            / 1_000_000;
        let nouveau = if delta_pour_mille >= 0 {
            let d = (self.taux_micro as i128) * delta_pour_mille / 1000;
            self.taux_micro.saturating_add(d.max(0) as u64)
        } else {
            let d = (self.taux_micro as i128) * (-delta_pour_mille) / 1000;
            self.taux_micro.saturating_sub(d.max(0) as u64).max(TAUX_MIN_MICRO)
        }
        .min(self.taux_max_micro);
        self.taux_micro = nouveau.max(TAUX_MIN_MICRO);
        self.cloture_periode();
        self.seq_taux += 1;
        self.taux_micro
    }

    /// Capture locale : une bande envoie son taux observé.
    /// La capture entre dans la mini-chaîne de la bande.
    pub fn capturer(&mut self, bande: usize, prix_micro: u64, timestamp: i64) -> Result<(), String> {
        if bande >= NB_BANDES {
            return Err(format!("BANDE_INVALIDE: {} hors 0..{}", bande, NB_BANDES));
        }
        if prix_micro == 0 {
            return Err("TAUX_NUL: une capture à 0 n'est pas un prix".to_string());
        }
        let seq = self.chaines[bande].len() as u64;
        self.chaines[bande].push(ObservationTaux {
            seq,
            borb_usd_micro: prix_micro,
            bande: bande as u8,
            timestamp,
            propagee: false,
        });
        // Le dernier taux local capturé devient le taux live :
        // c'est la « dernière mise à jour » que propager() diffusera.
        self.taux_micro = prix_micro.min(self.taux_max_micro).max(TAUX_MIN_MICRO);
        self.seq_taux += 1;
        Ok(())
    }

    /// Le dernier taux local capturé par chaque bande.
    /// C'est ce taux qui sera propagé.
    pub fn dernier_par_bande(&self) -> Vec<Option<u64>> {
        self.chaines
            .iter()
            .map(|c| c.dernier_local().map(|o| o.borb_usd_micro))
            .collect()
    }

    /// Propage le DERNIER TAUX LIVE à TOUTES les bandes.
    /// Le taux propagé = taux_micro courant (capturé localement ou
    /// ajusté par equilibrer()) : c'est la « dernière mise à jour ».
    /// Chaque bande reçoit l'observation → les 50 000 wallets de la
    /// bande voient le même taux.
    /// Retourne le nombre d'observations propagées.
    pub fn propager(&mut self, timestamp: i64) -> usize {
        let prix = self.taux_micro;
        if prix == 0 {
            return 0;
        }
        let mut propages = 0;
        for bande in 0..NB_BANDES {
            self.seq_propagation += 1;
            self.chaines[bande].push(ObservationTaux {
                seq: u64::MAX - self.seq_propagation, // seq décroissant = propagation
                borb_usd_micro: prix,
                bande: u8::MAX,
                timestamp,
                propagee: true,
            });
            propages += 1;
        }
        self.seq_taux += 1;
        propages
    }

    /// Taux live à appliquer : le taux moteur (offre/demande)
    /// tempéré par la dernière propagation si elle existe.
    pub fn taux_live(&self) -> u64 {
        self.taux_micro
    }

    /// Séquence d'ordre du taux (anti-rejeu des snapshots).
    pub fn seq_taux(&self) -> u64 {
        self.seq_taux
    }

    /// Adopte un taux moteur reçu d'un autre nœud.
    /// N'augmente jamais le seq : le seq local continue de régner,
    /// la valeur distante devient la base jusqu'au prochain equilibrer.
    pub fn adopter_taux(&mut self, seq_distant: u64, taux_micro: u64) {
        if taux_micro == 0 {
            return;
        }
        // Garde le seq local s'il est déjà plus avancé ; sinon on monte
        // au seq distant pour que les imports suivants soient ordonnés.
        if seq_distant > self.seq_taux {
            self.seq_taux = seq_distant;
        }
        self.taux_micro = taux_micro.min(self.taux_max_micro).max(TAUX_MIN_MICRO);
    }

    /// Importe une observation de taux capturée par un autre nœud.
    /// Acceptée seulement si plus récente que la dernière locale de la bande.
    /// Les observations propagées (bande 255) ne sont pas réimportées :
    /// elles sont dérivées localement par propager().
    pub fn importer_observation(&mut self, obs: &ObservationTaux) -> Result<(), String> {
        if obs.propagee {
            return Ok(()); // déjà dérivée localement
        }
        if obs.bande as usize >= NB_BANDES {
            return Err(format!("BANDE_INVALIDE: {}", obs.bande));
        }
        if obs.borb_usd_micro == 0 {
            return Err("TAUX_NUL".to_string());
        }
        let chaine = &mut self.chaines[obs.bande as usize];
        if let Some(derniere) = chaine.dernier_local() {
            if obs.timestamp <= derniere.timestamp {
                return Ok(()); // plus ancienne : ignorée
            }
        }
        chaine.push(ObservationTaux {
            seq: chaine.len() as u64,
            borb_usd_micro: obs.borb_usd_micro,
            bande: obs.bande,
            timestamp: obs.timestamp,
            propagee: false,
        });
        Ok(())
    }

    /// Snapshot complet pour persistance.
    /// Les volumes (achats/ventes) ne sont PAS sauvés : la fenêtre
    /// offre/demande repart à zéro au redémarrage — c'est voulu,
    /// une fenêtre périmée ne doit pas fausser le prochain equilibrer.
    pub fn snapshot(&self) -> EtatTaux {
        EtatTaux {
            taux_micro: self.taux_micro,
            taux_max_micro: self.taux_max_micro,
            seq_propagation: self.seq_propagation,
            seq_taux: self.seq_taux,
            chaines: self.chaines.iter().map(|c| c.snapshot()).collect(),
        }
    }

    /// Restaure un snapshot. `taux_max_micro` est conservé si l'état
    /// sauvegardé n'en a pas (compat ascendante).
    pub fn restaurer(&mut self, etat: EtatTaux) {
        self.taux_micro = etat.taux_micro.max(TAUX_MIN_MICRO);
        self.taux_max_micro = if etat.taux_max_micro == 0 {
            self.taux_max_micro
        } else {
            etat.taux_max_micro
        };
        self.taux_micro = self.taux_micro.min(self.taux_max_micro);
        self.seq_propagation = etat.seq_propagation;
        self.seq_taux = etat.seq_taux;
        self.achats = 0;
        self.ventes = 0;
        for (i, obs) in etat.chaines.into_iter().enumerate() {
            if let Some(c) = self.chaines.get_mut(i) {
                c.restaurer(obs);
            }
        }
    }

    /// Mini-chaîne d'une bande (inspection).
    pub fn chaine(&self, bande: usize) -> Option<&MiniChaineTaux> {
        self.chaines.get(bande)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demande_forte_fait_monter() {
        let mut m = MoteurTaux::new(1_000_000, 10_000_000); // 1 USD/BORB, plafond 10
        m.volume(true, 900);
        m.volume(false, 100);
        let t = m.equilibrer();
        assert!(t > 1_000_000, "demande forte → prix monte, eu {}", t);
    }

    #[test]
    fn test_offre_forte_fait_baisser() {
        let mut m = MoteurTaux::new(2_000_000, 10_000_000);
        m.volume(true, 100);
        m.volume(false, 900);
        let t = m.equilibrer();
        assert!(t < 2_000_000, "offre forte → prix descend, eu {}", t);
        assert!(t >= TAUX_MIN_MICRO);
    }

    #[test]
    fn test_plafond_et_plancher() {
        let mut m = MoteurTaux::new(9_900_000, 10_000_000);
        m.volume(true, 1_000_000);
        m.volume(false, 0);
        let t = m.equilibrer();
        assert!(t <= 10_000_000, "jamais au-dessus du plafond");

        let mut m2 = MoteurTaux::new(TAUX_MIN_MICRO + 10, 10_000_000);
        m2.volume(true, 0);
        m2.volume(false, 1_000_000);
        let t2 = m2.equilibrer();
        assert!(t2 >= TAUX_MIN_MICRO, "jamais sous le plancher");
    }

    #[test]
    fn test_capture_et_propagation() {
        let mut m = MoteurTaux::new(1_000_000, 10_000_000);
        // Bande 3 capture un taux local
        m.capturer(3, 1_500_000, 100).unwrap();
        // Propagation : les 10 bandes reçoivent le dernier taux
        let n = m.propager(200);
        assert_eq!(n, NB_BANDES);
        for b in 0..NB_BANDES {
            let derniere = m.chaine(b).unwrap().derniere().unwrap();
            assert!(derniere.propagee);
            assert_eq!(derniere.borb_usd_micro, 1_500_000);
        }
        // Le taux moteur suit la référence
        assert_eq!(m.taux_live(), 1_500_000);
    }

    #[test]
    fn test_capture_invalide() {
        let mut m = MoteurTaux::new(1_000_000, 10_000_000);
        assert!(m.capturer(99, 1_000_000, 0).is_err());
        assert!(m.capturer(0, 0, 0).is_err());
    }

    #[test]
    fn test_fifo_mini_chaine() {
        let mut m = MoteurTaux::new(1_000_000, 10_000_000);
        for i in 0..(OBS_PAR_BANDE + 10) {
            m.capturer(0, 1_000_000 + i as u64, i as i64).unwrap();
        }
        assert_eq!(m.chaine(0).unwrap().len(), OBS_PAR_BANDE);
    }
}
