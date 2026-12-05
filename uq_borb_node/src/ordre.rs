// ====================
// 📒 CARNET D'ORDRE — carnet d'ordres BORB ↔ espèces (USD/CDF)
// ====================
//
// « Le dépôt direct se fait avec quelqu'un : il envoie l'argent
//  sur mon compte BORB, puis son code temporaire et le montant
//  exact. Pas plus de 100 USD ou 100 000 CDF par envoi/retrait. »
//
// Deux sens :
//  - "vente" : le propriétaire vend ses BORB contre du cash.
//    Ses BORB sont bloqués dans le compte escrow jusqu'à ce
//    qu'un agent confirme avoir payé le cash exact (code temp).
//  - "achat"  : le propriétaire achète des BORB avec du cash.
//    Il paie l'agent hors-ligne ; à la confirmation (code temp),
//    l'agent livre ses BORB au propriétaire.
//
// Le code temporaire à 6 chiffres lie l'ordre au montant exact :
// l'agent doit le communiquer, le propriétaire le restitue.
//
// ====================

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Compte escrow du carnet d'ordre (trésor interne, pas un wallet user).
pub const UQ_ESCROW: &str = "UQ-00000000";

/// Plafond par ordre : 100 USD équivalent.
pub const MAX_USD_MICRO: u128 = 100_000_000; // 100 USD en micro-USD
/// Plafond CDF : 100 000 francs par ordre.
pub const MAX_CDF: u128 = 100_000;
/// Taux de référence CDF→USD (micro-USD par CDF). 1 USD ≈ 2 800 CDF.
pub const CDF_MICRO_PAR_CDF: u64 = 357; // 1 CDF ≈ 0.000357 USD
/// Durée de vie d'un ordre : 1 heure.
pub const DUREE_VIE_ORDRE: i64 = 3600;
/// Nombre max d'ordres conservés (FIFO).
pub const MAX_ORDRES: usize = 512;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ordre {
    pub id: String,
    /// Propriétaire du wallet.
    pub uq: String,
    /// "achat" ou "vente".
    pub cote: String,
    /// Montant en BORB (femto).
    pub montant_femto: u128,
    /// Montant en espèces : cents pour USD, francs pour CDF.
    pub montant_especes: u128,
    /// "USD" ou "CDF".
    pub devise: String,
    /// Pays ISO alpha-2 (Afrique).
    pub pays: String,
    /// Taux USD/BORB figé à la création (micro-USD).
    pub taux_fige_micro: u64,
    /// Code temporaire à 6 chiffres (liant montant exact).
    pub code: String,
    /// "en_attente" | "pourvu" | "annule" | "expire"
    pub statut: String,
    pub created_at: i64,
    pub expire_at: i64,
    /// Agent qui a pourvu l'ordre.
    pub agent: Option<String>,
    pub pourvu_at: Option<i64>,
}

/// Carnet d'ordres : liste bornée + index par id.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CarnetOrdres {
    pub ordres: Vec<Ordre>,
    /// Prochain numéro d'ordre.
    pub seq: u64,
}

/// Pays africains supportés (ISO alpha-2).
pub const PAYS_AFRIQUE: &[(&str, &str)] = &[
    ("DZ", "Algérie"), ("AO", "Angola"), ("BJ", "Bénin"), ("BW", "Botswana"),
    ("BF", "Burkina Faso"), ("BI", "Burundi"), ("CV", "Cap-Vert"),
    ("CM", "Cameroun"), ("CF", "Centrafrique"), ("TD", "Tchad"),
    ("KM", "Comores"), ("CG", "Congo"), ("CD", "RD Congo"), ("CI", "Côte d'Ivoire"),
    ("DJ", "Djibouti"), ("EG", "Égypte"), ("GQ", "Guinée équatoriale"), ("ER", "Érythrée"),
    ("SZ", "Eswatini"), ("ET", "Éthiopie"), ("GA", "Gabon"), ("GM", "Gambie"),
    ("GH", "Ghana"), ("GN", "Guinée"), ("GW", "Guinée-Bissau"), ("KE", "Kenya"),
    ("LS", "Lesotho"), ("LR", "Libéria"), ("LY", "Libye"), ("MG", "Madagascar"),
    ("MW", "Malawi"), ("ML", "Mali"), ("MR", "Mauritanie"), ("MU", "Maurice"),
    ("MA", "Maroc"), ("MZ", "Mozambique"), ("NA", "Namibie"), ("NE", "Niger"),
    ("NG", "Nigeria"), ("RW", "Rwanda"), ("ST", "Sao Tomé"), ("SN", "Sénégal"),
    ("SC", "Seychelles"), ("SL", "Sierra Leone"), ("SO", "Somalie"),
    ("ZA", "Afrique du Sud"), ("SS", "Soudan du Sud"), ("SD", "Soudan"),
    ("TZ", "Tanzanie"), ("TG", "Togo"), ("TN", "Tunisie"), ("UG", "Ouganda"),
    ("ZM", "Zambie"), ("ZW", "Zimbabwe"),
];

/// Devise supportée ?
pub fn devise_valide(d: &str) -> bool {
    matches!(d, "USD" | "CDF")
}

/// Pays supporté ?
pub fn pays_valide(p: &str) -> bool {
    PAYS_AFRIQUE.iter().any(|(iso, _)| *iso == p)
}

/// Vérifie les plafonds : ≤ 100 USD équivalent ET plafond devise.
/// `montant_femto` en femto-BORB, `taux_micro` = micro-USD/BORB,
/// `montant_especes` en cents (USD) ou francs (CDF).
pub fn limites_ok(
    montant_femto: u128,
    montant_especes: u128,
    devise: &str,
    taux_micro: u64,
) -> Result<(), String> {
    // Équivalent USD du montant BORB : femto/1e15 * taux_usd
    // = femto * taux_micro / 1e15 / 1e6  (en USD)
    // En micro-USD : femto * taux_micro / 1e15
    let borb = montant_femto as u128;
    let usd_micro = borb.saturating_mul(taux_micro as u128) / 1_000_000_000_000_000u128;
    if usd_micro > MAX_USD_MICRO {
        return Err(format!(
            "LIMITE_DEPASSEE: {} USD équivalent > 100 USD max par ordre",
            usd_micro / 1_000_000
        ));
    }
    match devise {
        "USD" => {
            if montant_especes > MAX_USD_MICRO / 10_000 {
                // MAX en cents : 100 USD = 10 000 cents
                return Err("LIMITE_DEPASSEE: 100 USD max en espèces par ordre".to_string());
            }
        }
        "CDF" => {
            if montant_especes > MAX_CDF {
                return Err("LIMITE_DEPASSEE: 100 000 CDF max en espèces par ordre".to_string());
            }
        }
        _ => return Err("DEVISE_INVALIDE: USD ou CDF".to_string()),
    }
    Ok(())
}

/// Code temporaire à 6 chiffres (non prédictible).
pub fn nouveau_code(rng: &mut impl FnMut() -> u32) -> String {
    let n = rng() % 1_000_000;
    format!("{:06}", n)
}

impl CarnetOrdres {
    /// Crée un ordre. Retourne l'ordre créé.
    pub fn creer(
        &mut self,
        uq: &str,
        cote: &str,
        montant_femto: u128,
        montant_especes: u128,
        devise: &str,
        pays: &str,
        taux_micro: u64,
        now: i64,
        rng: &mut impl FnMut() -> u32,
    ) -> Result<Ordre, String> {
        if !matches!(cote, "achat" | "vente") {
            return Err("COTE_INVALIDE: achat ou vente".to_string());
        }
        if montant_femto == 0 {
            return Err("MONTANT_NUL".to_string());
        }
        if !devise_valide(devise) {
            return Err("DEVISE_INVALIDE: USD ou CDF".to_string());
        }
        if !pays_valide(pays) {
            return Err("PAYS_INVALIDE".to_string());
        }
        limites_ok(montant_femto, montant_especes, devise, taux_micro)?;

        self.seq += 1;
        let ordre = Ordre {
            id: format!("ORD-{:06}", self.seq),
            uq: uq.to_string(),
            cote: cote.to_string(),
            montant_femto,
            montant_especes,
            devise: devise.to_string(),
            pays: pays.to_string(),
            taux_fige_micro: taux_micro,
            code: nouveau_code(rng),
            statut: "en_attente".to_string(),
            created_at: now,
            expire_at: now + DUREE_VIE_ORDRE,
            agent: None,
            pourvu_at: None,
        };
        self.ordres.push(ordre.clone());
        if self.ordres.len() > MAX_ORDRES {
            // FIFO : on ne peut pas retirer les ordres non soldés
            // au milieu ; on retire les plus anciens "en_attente".
            if let Some(pos) = self
                .ordres
                .iter()
                .position(|o| o.statut == "en_attente")
            {
                self.ordres.remove(pos);
            } else {
                self.ordres.remove(0);
            }
        }
        Ok(ordre)
    }

    pub fn trouver(&self, id: &str) -> Option<&Ordre> {
        self.ordres.iter().find(|o| o.id == id)
    }

    pub fn trouver_mut(&mut self, id: &str) -> Option<&mut Ordre> {
        self.ordres.iter_mut().find(|o| o.id == id)
    }

    /// Liste publique du carnet (en_attente par défaut).
    pub fn carnet(&self, cote: Option<&str>, pays: Option<&str>, now: i64) -> Vec<Ordre> {
        self.ordres
            .iter()
            .filter(|o| o.statut == "en_attente" && o.expire_at > now)
            .filter(|o| cote.map(|c| o.cote == c).unwrap_or(true))
            .filter(|o| pays.map(|p| o.pays == p).unwrap_or(true))
            .cloned()
            .collect()
    }

    /// Ordres d'un propriétaire (tous statuts).
    pub fn ordres_de(&self, uq: &str) -> Vec<Ordre> {
        self.ordres.iter().filter(|o| o.uq == uq).cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rng() -> impl FnMut() -> u32 {
        let mut s = 42u32;
        move || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            s >> 8
        }
    }

    #[test]
    fn test_limites() {
        // 1 BORB à 1 USD, 50 BORB = 50 USD < 100 OK
        assert!(limites_ok(50 * 1_000_000_000_000_000, 5000, "USD", 1_000_000).is_ok());
        // 150 BORB = 150 USD > 100 refusé
        assert!(limites_ok(150 * 1_000_000_000_000_000, 15000, "USD", 1_000_000).is_err());
        // 100 000 CDF max
        assert!(limites_ok(30 * 1_000_000_000_000_000, 100_000, "CDF", 1_000_000).is_ok());
        assert!(limites_ok(30 * 1_000_000_000_000_000, 100_001, "CDF", 1_000_000).is_err());
    }

    #[test]
    fn test_creer_ordre() {
        let mut c = CarnetOrdres::default();
        let o = c
            .creer("UQ-A", "vente", 10 * 1_000_000_000_000_000, 1000, "USD", "CI", 1_000_000, 1000, &mut rng())
            .unwrap();
        assert_eq!(o.statut, "en_attente");
        assert_eq!(o.code.len(), 6);
        assert_eq!(o.pays, "CI");
        assert!(c.trouver(&o.id).is_some());
    }

    #[test]
    fn test_pays_valide() {
        assert!(pays_valide("CI"));
        assert!(pays_valide("NG"));
        assert!(!pays_valide("FR"));
        assert!(!pays_valide("XX"));
    }
}
