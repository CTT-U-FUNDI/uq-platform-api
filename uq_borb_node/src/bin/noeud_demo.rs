// ====================
// 🖥️ DÉMO NŒUD BORB — amorce, tx marché, taux live, export JSON
// ====================
//
// Usage : cargo run --bin noeud_demo
// Produit data/borb_node/taux.json que uq_platform_bin lit dans
// taux_live_borb() pour appliquer le taux live du nœud.
//
// ====================

use uq_borb_node::montant::MontantBorb;
use uq_borb_node::noeud::{BorbNode, UQ_OWNER};

fn main() {
    let mut n = BorbNode::nouveau();

    // Genesis : owner + 2 wallets
    let un_million = 1_000_000u128 * uq_borb_node::montant::FEMTO_PAR_BORB;
    n.amorcer(UQ_OWNER, un_million, "cadenas-demo")
        .expect("amorçage owner");
    n.rattacher_wallet("UQ-00000002", 100_000 * uq_borb_node::montant::FEMTO_PAR_BORB, "cadenas-demo")
        .expect("wallet 2");
    n.rattacher_wallet("UQ-00000003", 50_000 * uq_borb_node::montant::FEMTO_PAR_BORB, "cadenas-demo")
        .expect("wallet 3");

    // Activité marché : forte demande d'achat de BORB
    for _ in 0..50 {
        let _ = n.transferer_marche(
            "UQ-00000002",
            "UQ-00000003",
            MontantBorb::from_borb(10),
            0,
            true,
        );
    }
    let _ = n.transferer_marche(
        UQ_OWNER,
        "UQ-00000002",
        MontantBorb::from_borb(5),
        0,
        false,
    );

    // Réconciliation : equilibrer + propager aux 10 bandes
    let taux = n.reconcilier_taux();

    // Export pour la plateforme
    let chemin = "../uq_platform_bin/data/borb_node/taux.json";
    n.exporter_taux_vers_fichier(chemin)
        .expect("export taux.json");

    println!("=== NŒUD BORB DÉMO ===");
    println!("Hauteur        : {}", n.hauteur());
    println!("Masse totale   : {} femto (invariant: {})", n.masse_totale(), n.verifier_invariant());
    println!("Taux live      : {} micro-USD = {:.4} USD/BORB", taux, n.taux_live_usd());
    println!("Tx vues        : {}", n.tx_vues_count());
    println!("Taux exporté   : {}", chemin);
}
