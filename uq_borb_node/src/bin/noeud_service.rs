// ====================
// 🖥️ SERVICE NŒUD BORB — daemon persistant + API HTTP
// ====================
//
// Boucle principale du futur binaire BORB hébergé :
// - Charge l'état sauvegardé au démarrage (ou crée un genesis owner).
// - API HTTP (api.rs) : /sante /taux /solde /bande /tx/import
//   → les wallets mobiles et PC parlent au « réel » par HTTP.
// - Périodiquement : réconcilie le taux (offre/demande + propagation
//   aux 10 bandes), publie taux.json pour la plateforme, sauvegarde
//   l'état complet (atomique).
//
// Variables d'environnement :
//   BORB_ETAT       chemin de l'état     (défaut: data/borb_node/etat.json)
//   BORB_TAUX       chemin du taux JSON  (défaut: data/borb_node/taux.json)
//   BORB_API        adresse API HTTP     (défaut: 0.0.0.0:8787 ; "off" = désactivée)
//   BORB_INTERVALLE secondes entre cycles (défaut: 60)
//   BORB_AMORCER    "1" = créer le genesis owner si aucun état
//
// Quand le protocole P2P existera, la boucle appellera
// importer_tx/exporter_bande ici — l'état est déjà persistant.
//
// ====================

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use uq_borb_node::noeud::{BorbNode, UQ_OWNER};

fn env_var(nom: &str, defaut: &str) -> String {
    std::env::var(nom).unwrap_or_else(|_| defaut.to_string())
}

fn main() {
    let etat_path = env_var("BORB_ETAT", "data/borb_node/etat.json");
    let taux_path = env_var("BORB_TAUX", "data/borb_node/taux.json");
    let api_addr = env_var("BORB_API", "0.0.0.0:8787");
    let intervalle = env_var("BORB_INTERVALLE", "60")
        .parse::<u64>()
        .unwrap_or(60)
        .max(5);
    let amorcer = env_var("BORB_AMORCER", "0") == "1";

    // 1. Chargement ou genesis
    let noeud_init = match BorbNode::charger(&etat_path) {
        Ok(Some(n)) => {
            println!("[borb-node] état chargé : hauteur {}, invariant OK", n.hauteur());
            n
        }
        Ok(None) => {
            let mut n = BorbNode::nouveau();
            if amorcer {
                let un_million = 1_000_000u128 * uq_borb_node::montant::FEMTO_PAR_BORB;
                if let Err(e) = n.amorcer(UQ_OWNER, un_million, "cadenas-genesis") {
                    eprintln!("[borb-node] amorçage refusé : {}", e);
                }
            }
            println!("[borb-node] nouveau nœud (genesis, invariant 40 Md)");
            n
        }
        Err(e) => {
            eprintln!("[borb-node] ÉTAT ILLISIBLE : {} — démarrage genesis", e);
            BorbNode::nouveau()
        }
    };

    // 2. API HTTP dans un thread dédié (partage Arc<Mutex>)
    let noeud = Arc::new(Mutex::new(noeud_init));
    if api_addr != "off" && !api_addr.is_empty() {
        match uq_borb_node::api::demarrer(Arc::clone(&noeud), &api_addr) {
            Ok(_) => println!("[borb-node] API HTTP active sur {}", api_addr),
            Err(e) => eprintln!("[borb-node] API désactivée : {}", e),
        }
    }

    // Sauvegarde initiale pour que le fichier existe vite
    {
        let n = noeud.lock().unwrap();
        if let Err(e) = n.sauvegarder(&etat_path) {
            eprintln!("[borb-node] sauvegarde initiale échouée : {}", e);
        }
    }

    println!(
        "[borb-node] service démarré — état: {}, taux: {}, api: {}, cycle: {}s",
        etat_path, taux_path, api_addr, intervalle
    );

    // 3. Boucle de service
    loop {
        let mut n = noeud.lock().unwrap();

        // a) Réconcilier le taux : equilibrer + propager aux 10 bandes
        let taux_micro = n.reconcilier_taux();

        // b) Publier le taux pour la plateforme (elle le lit dans
        //    taux_live_borb() si le fichier a moins de 10 min)
        if let Err(e) = n.exporter_taux_vers_fichier(&taux_path) {
            eprintln!("[borb-node] export taux échoué : {}", e);
        }

        // c) Auto-régulation des cases (toutes les 60s ou si case > 40%)
        if n.regulation_requise() || true { // true = cycle périodique
            match n.auto_regulation() {
                Ok(resultat) => {
                    let actions = resultat["actions"].as_array().map(|a| a.len()).unwrap_or(0);
                    if actions > 0 {
                        println!("[borb-node] auto-régulation : {} actions", actions);
                    }
                }
                Err(e) => eprintln!("[borb-node] auto-régulation échouée : {}", e),
            }
        }

        // d) Sauvegarder l'état complet (atomique)
        if let Err(e) = n.sauvegarder(&etat_path) {
            eprintln!("[borb-node] sauvegarde échouée : {}", e);
        }

        println!(
            "[borb-node] cycle ok — hauteur {}, masse invariant: {}, taux {:.4} USD",
            n.hauteur(),
            n.verifier_invariant(),
            taux_micro as f64 / 1_000_000.0
        );
        drop(n);

        thread::sleep(Duration::from_secs(intervalle));
    }
}
