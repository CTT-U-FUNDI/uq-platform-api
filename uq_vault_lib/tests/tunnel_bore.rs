// Test d'intégration réseau — nécessite internet sortant.
// Vérifie que le client bore in-process obtient une URL publique.
use std::time::{Duration, Instant};
use uq_vault::tunnel_bore::TunnelBore;

#[test]
fn bore_obtient_url_publique() {
    // Pas de serveur local nécessaire : le handshake bore suffit
    // pour obtenir le port assigné (les proxys échoueront sans
    // serveur local mais l'URL est déjà valide).
    let mut t = TunnelBore::demarrer("bore.pub", 1, None);
    let depart = Instant::now();
    let mut url = None;
    while depart.elapsed() < Duration::from_secs(20) {
        if let Some(u) = t.url() {
            url = Some(u);
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    t.arreter();
    let url = url.expect("bore.pub n'a pas répondu en 20s");
    assert!(url.starts_with("http://bore.pub:"), "URL inattendue: {}", url);
    println!("bore OK → {}", url);
}
