// ====================
// 🎛️ BANDES — Sharding du ledger BORB
// ====================
//
// « Chaque bande porte 50 000 wallets. L'ID dit la bande. »
//
// - 10 bandes × 50 000 wallets = 500 000 wallets online
// - Le journal d'une bande est borné (~5 Mo ≈ 65 000 tx) : FIFO.
// - Les UQ dans la plage 1..=500 000 suivent la règle numérique.
//   Les UQ réels hors plage sont répartis par hachage stable —
//   jamais de renumbering, jamais de collision non déterministe.
//
// ====================

use std::collections::{HashMap, VecDeque};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::block_orb::TxBorb;

/// Nombre de bandes du binaire online.
pub const NB_BANDES: usize = 10;

/// Wallets maximum par bande.
pub const WALLETS_PAR_BANDE: u64 = 50_000;

/// Transactions maximum par bande (~5 Mo à ~80 octets/tx compressée).
pub const TX_PAR_BANDE: usize = 65_000;

/// Extrait le numéro d'un identifiant `UQ-XXXXXXXX`.
pub fn numero_uq(uq: &str) -> Option<u64> {
    let digits: String = uq
        .trim()
        .strip_prefix("UQ-")
        .unwrap_or(uq.trim())
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse::<u64>().ok()
}

/// Bande (0..10) d'un wallet.
///
/// Règle officielle : UQ-00000001..UQ-00050000 → bande 0,
/// UQ-00050001..UQ-00100000 → bande 1, … UQ-00450001..UQ-00500000 → bande 9.
/// Les identifiants hors de cette plage (comptes réels à grand numéro)
/// sont répartis par hachage stable : même UQ → même bande, toujours.
pub fn bande_pour_uq(uq: &str) -> usize {
    const FIN_PORTEES: u64 = WALLETS_PAR_BANDE * NB_BANDES as u64; // 500 000
    if let Some(n) = numero_uq(uq) {
        if (1..=FIN_PORTEES).contains(&n) {
            return ((n - 1) / WALLETS_PAR_BANDE) as usize;
        }
    }
    let mut h = DefaultHasher::new();
    uq.hash(&mut h);
    (h.finish() % NB_BANDES as u64) as usize
}

/// Journal FIFO d'une bande : les plus anciennes tx sont purgées au plafond.
#[derive(Debug, Clone)]
pub struct JournalBande {
    pub bande: usize,
    txs: VecDeque<TxBorb>,
    max_tx: usize,
}

impl JournalBande {
    pub fn new(bande: usize) -> Self {
        Self::with_capacite(bande, TX_PAR_BANDE)
    }

    pub fn with_capacite(bande: usize, max_tx: usize) -> Self {
        Self {
            bande,
            txs: VecDeque::with_capacity(max_tx.min(1024)),
            max_tx,
        }
    }

    /// Reconstruit un journal depuis une liste de tx (restauration d'état).
    /// Le FIFO est respecté : un excédent purge les plus anciennes.
    pub fn depuis_txs(bande: usize, txs: Vec<TxBorb>) -> Self {
        let mut j = Self::new(bande);
        for tx in txs {
            j.push(tx);
        }
        j
    }

    /// Ajoute une tx ; purge la plus ancienne si le plafond est atteint.
    /// Retourne la tx évincée, s'il y en a une.
    pub fn push(&mut self, tx: TxBorb) -> Option<TxBorb> {
        let evincee = if self.txs.len() >= self.max_tx {
            self.txs.pop_front()
        } else {
            None
        };
        self.txs.push_back(tx);
        evincee
    }

    pub fn len(&self) -> usize {
        self.txs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.txs.is_empty()
    }

    /// La plus ancienne tx encore retenue (prochaine à purger).
    pub fn plus_ancienne(&self) -> Option<&TxBorb> {
        self.txs.front()
    }

    /// La plus récente.
    pub fn plus_recente(&self) -> Option<&TxBorb> {
        self.txs.back()
    }

    pub fn iter(&self) -> impl Iterator<Item = &TxBorb> {
        self.txs.iter()
    }

    /// Retrouve une tx par son identifiant (scan borné au journal courant).
    pub fn trouver(&self, borb_id: &str) -> Option<&TxBorb> {
        self.txs.iter().find(|t| t.borb_id == borb_id)
    }
}

/// Les 10 journaux d'un binaire online.
#[derive(Debug)]
pub struct Journaux {
    pub bandes: Vec<JournalBande>,
}

impl Journaux {
    pub fn new() -> Self {
        Self {
            bandes: (0..NB_BANDES).map(JournalBande::new).collect(),
        }
    }

    pub fn bande_mut(&mut self, bande: usize) -> Option<&mut JournalBande> {
        self.bandes.get_mut(bande)
    }

    pub fn bande(&self, bande: usize) -> Option<&JournalBande> {
        self.bandes.get(bande)
    }

    /// Journal de la bande d'un wallet donné.
    pub fn pour_uq(&self, uq: &str) -> &JournalBande {
        let b = bande_pour_uq(uq);
        &self.bandes[b]
    }

    /// Ajoute une tx dans la bande de son expéditeur.
    pub fn push_tx(&mut self, tx: TxBorb) -> Option<TxBorb> {
        let b = bande_pour_uq(&tx.from_uq);
        self.bandes[b].push(tx)
    }

    /// Reconstruit les journaux depuis un snapshot (10 vecteurs de tx).
    pub fn depuis_snapshot(bandes_txs: Vec<Vec<TxBorb>>) -> Self {
        Self {
            bandes: bandes_txs
                .into_iter()
                .enumerate()
                .map(|(b, txs)| JournalBande::depuis_txs(b, txs))
                .collect(),
        }
    }

    /// Nombre total de tx retenues sur les 10 bandes.
    pub fn total_tx(&self) -> usize {
        self.bandes.iter().map(|b| b.len()).sum()
    }
}

/// Table UQ → bande pour inspection (debug/tests).
pub fn table_bandes(uqs: &[&str]) -> HashMap<String, usize> {
    uqs.iter().map(|u| (u.to_string(), bande_pour_uq(u))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plages_officielles() {
        assert_eq!(bande_pour_uq("UQ-00000001"), 0);
        assert_eq!(bande_pour_uq("UQ-00050000"), 0);
        assert_eq!(bande_pour_uq("UQ-00050001"), 1);
        assert_eq!(bande_pour_uq("UQ-00100000"), 1);
        assert_eq!(bande_pour_uq("UQ-00450001"), 9);
        assert_eq!(bande_pour_uq("UQ-00500000"), 9);
    }

    #[test]
    fn test_hors_plage_stable() {
        let a = bande_pour_uq("UQ-732837367");
        let b = bande_pour_uq("UQ-732837367");
        assert_eq!(a, b);
        assert!(a < NB_BANDES);
    }

    #[test]
    fn test_fifo_purge() {
        let mut j = JournalBande::with_capacite(0, 3);
        for i in 0..5 {
            j.push(TxBorb {
                borb_id: format!("tx{}", i),
                from_uq: "UQ-1".into(),
                to_uq: "UQ-2".into(),
                amount: i as u128,
                fee: 0,
                timestamp: i as i64,
                seq: i as u64,
                signature: String::new(),
                cadenas_hash: String::new(),
                universal_key: String::new(),
                prev_hash: String::new(),
                status: "active".into(),
                last_seen_at: i as i64,
            });
        }
        assert_eq!(j.len(), 3);
        assert_eq!(j.plus_ancienne().unwrap().borb_id, "tx2");
        assert_eq!(j.plus_recente().unwrap().borb_id, "tx4");
    }
}
