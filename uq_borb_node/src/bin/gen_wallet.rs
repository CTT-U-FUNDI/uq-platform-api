// Génère une phrase BIP39 24 mots + la clé publique Ed25519 dérivée.
// Usage : cargo run --bin gen_wallet
// La phrase s'affiche UNE SEULE FOIS — la noter sur papier.

use uq_borb_node::cles;

fn main() {
    let (words, phrase) = cles::generer_seed();
    let vk = cles::cle_publique_depuis_seed(&phrase).expect("dérivation Ed25519");
    println!("=== WALLET BORB — NE PAS PERDRE ===");
    println!("Phrase de 24 mots :");
    for (i, w) in words.iter().enumerate() {
        println!("{:2}. {}", i + 1, w);
    }
    println!();
    println!("Phrase complète :");
    println!("{}", phrase);
    println!();
    println!("Clé publique (hex) : {}", hex::encode(vk));
    println!("=====================================");
}
