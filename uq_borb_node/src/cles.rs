// ====================
// 🔑 CLES — Seed 24 mots, Ed25519, PIN wallet
// ====================
//
// « Sans compte UQ, pas de wallet BORB. Le wallet a sa propre
//  clé : PIN 4-6 chiffres + phrase de 24 mots. »
//
// - Seed : BIP39, 24 mots, passphrase vide.
// - Clé : Ed25519 dérivée du seed (SHA-512 → 32 octets).
// - PIN : jamais stocké — sel + 2 000 itérations SHA-256.
//
// ====================

use bip39::{Language, Mnemonic};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use sha2::{Digest, Sha256, Sha512};

/// Nombre de mots de la phrase de sécurité wallet.
pub const MOTS_SEED: usize = 24;

/// Longueur valide du PIN wallet : 4 à 6 chiffres.
pub fn pin_valide(pin: &str) -> bool {
    let n = pin.len();
    (4..=6).contains(&n) && pin.chars().all(|c| c.is_ascii_digit())
}

// ---------- Seed 24 mots (BIP39) ----------

/// Génère une phrase de 24 mots. Retourne (mots, phrase complète).
/// La phrase n'est JAMAIS stockée ni loguée par le nœud.
pub fn generer_seed() -> (Vec<String>, String) {
    let m = Mnemonic::generate_in(Language::English, MOTS_SEED)
        .expect("generation BIP39 24 mots");
    let words: Vec<String> = m.words().map(|w| w.to_string()).collect();
    let phrase = words.join(" ");
    (words, phrase)
}
/// Vérifie qu'une phrase saisie est un BIP39 valide de 24 mots.
pub fn seed_valide(phrase: &str) -> bool {
    let m = match Mnemonic::parse_in(Language::English, phrase.trim()) {
        Ok(m) => m,
        Err(_) => return false,
    };
    m.words().count() == MOTS_SEED
}

/// Dérive la graine binaire BIP39 (64 octets, passphrase vide).
fn graine_bip39(phrase: &str) -> Option<[u8; 64]> {
    let m = Mnemonic::parse_in(Language::English, phrase.trim()).ok()?;
    let mut out = [0u8; 64];
    out.copy_from_slice(&m.to_seed(""));
    Some(out)
}

// ---------- Clé Ed25519 ----------

/// Clé de signature dérivée de la phrase de 24 mots.
pub fn cle_depuis_seed(phrase: &str) -> Option<SigningKey> {
    let graine = graine_bip39(phrase)?;
    // Domaine séparé : le wallet BORB n'est pas la clé UQ.
    let mut h = Sha512::new();
    h.update(b"uq-borb-wallet/ed25519/v1");
    h.update(graine);
    let digest = h.finalize();
    let mut sk = [0u8; 32];
    sk.copy_from_slice(&digest[..32]);
    Some(SigningKey::from_bytes(&sk))
}

/// Clé publique Ed25519 (32 octets) dérivée de la phrase.
pub fn cle_publique_depuis_seed(phrase: &str) -> Option<[u8; 32]> {
    cle_depuis_seed(phrase).map(|sk| sk.verifying_key().to_bytes())
}

// ---------- Signature de transaction ----------

/// Message canonique signé pour une tx BORB.
/// Toute modification d'un champ invalide la signature.
pub fn message_tx(
    borb_id: &str,
    from_uq: &str,
    to_uq: &str,
    amount: u128,
    fee: u128,
    seq: u64,
    timestamp: i64,
) -> Vec<u8> {
    let mut m = Vec::with_capacity(256);
    m.extend_from_slice(b"UQ_BORB_TX_V1|");
    m.extend_from_slice(borb_id.as_bytes());
    m.push(b'|');
    m.extend_from_slice(from_uq.as_bytes());
    m.push(b'|');
    m.extend_from_slice(to_uq.as_bytes());
    m.push(b'|');
    m.extend_from_slice(amount.to_string().as_bytes());
    m.push(b'|');
    m.extend_from_slice(fee.to_string().as_bytes());
    m.push(b'|');
    m.extend_from_slice(seq.to_string().as_bytes());
    m.push(b'|');
    m.extend_from_slice(timestamp.to_string().as_bytes());
    m
}

/// Signe le message canonique d'une tx.
pub fn signer_tx(phrase_seed: &str, tx: &TxASigner) -> Option<[u8; 64]> {
    let sk = cle_depuis_seed(phrase_seed)?;
    let msg = message_tx(&tx.borb_id, &tx.from_uq, &tx.to_uq, tx.amount, tx.fee, tx.seq, tx.timestamp);
    Some(sk.sign(&msg).to_bytes())
}

/// Vérifie la signature d'une tx contre la clé publique de l'expéditeur.
pub fn verifier_tx(
    vk_bytes: &[u8; 32],
    tx: &TxASigner,
    signature: &[u8; 64],
) -> bool {
    let vk = match VerifyingKey::from_bytes(vk_bytes) {
        Ok(v) => v,
        Err(_) => return false,
    };
    let msg = message_tx(&tx.borb_id, &tx.from_uq, &tx.to_uq, tx.amount, tx.fee, tx.seq, tx.timestamp);
    let sig = match Signature::from_slice(signature) {
        Ok(s) => s,
        Err(_) => return false,
    };
    vk.verify(&msg, &sig).is_ok()
}

/// Champs nécessaires à la signature (vue allégée de TxBorb).
#[derive(Debug, Clone)]
pub struct TxASigner {
    pub borb_id: String,
    pub from_uq: String,
    pub to_uq: String,
    pub amount: u128,
    pub fee: u128,
    pub seq: u64,
    pub timestamp: i64,
}

// ---------- PIN wallet (4-6 chiffres) ----------

/// Génère un sel aléatoire hex (16 octets).
pub fn nouveau_sel() -> String {
    use rand::RngCore;
    let mut buf = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut buf);
    hex::encode(buf)
}

/// Empreinte du PIN : sel + PIN, 2 000 itérations SHA-256.
/// Le PIN en clair n'est jamais stocké ni journalisé.
pub fn empreinte_pin(pin: &str, sel: &str) -> String {
    let mut h = Sha256::new();
    h.update(sel.as_bytes());
    h.update(pin.as_bytes());
    let mut courant = h.finalize().to_vec();
    for _ in 0..2000 {
        let mut h2 = Sha256::new();
        h2.update(&courant);
        courant = h2.finalize().to_vec();
    }
    hex::encode(courant)
}

/// Format stocké : "sel:empreinte".
pub fn verifier_pin(pin: &str, stocke: &str) -> bool {
    let (sel, hash_attendu) = match stocke.split_once(':') {
        Some((s, h)) => (s, h),
        None => return false,
    };
    empreinte_pin(pin, sel) == hash_attendu
}

/// Enregistre le PIN : retourne la chaîne "sel:empreinte" à stocker.
pub fn definir_pin(pin: &str) -> Option<String> {
    if !pin_valide(pin) {
        return None;
    }
    let sel = nouveau_sel();
    Some(format!("{}:{}", sel, empreinte_pin(pin, &sel)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_seed_24_mots() {
        let (words, phrase) = generer_seed();
        assert_eq!(words.len(), 24);
        assert!(seed_valide(&phrase));
    }

    #[test]
    fn test_seed_invalide() {
        assert!(!seed_valide("mot1 mot2 mot3"));
        assert!(!seed_valide(""));
    }

    #[test]
    fn test_cle_deterministe() {
        let (_, phrase) = generer_seed();
        let k1 = cle_publique_depuis_seed(&phrase).unwrap();
        let k2 = cle_publique_depuis_seed(&phrase).unwrap();
        assert_eq!(k1, k2);
    }

    #[test]
    fn test_signature_tx() {
        let (_, phrase) = generer_seed();
        let tx = TxASigner {
            borb_id: "tx-1".into(),
            from_uq: "UQ-1".into(),
            to_uq: "UQ-2".into(),
            amount: 100,
            fee: 1,
            seq: 1,
            timestamp: 42,
        };
        let sig = signer_tx(&phrase, &tx).unwrap();
        let vk = cle_publique_depuis_seed(&phrase).unwrap();
        assert!(verifier_tx(&vk, &tx, &sig));
        // Toute altération invalide la signature
        let mut tx2 = tx.clone();
        tx2.amount = 999;
        assert!(!verifier_tx(&vk, &tx2, &sig));
    }

    #[test]
    fn test_pin() {
        assert!(pin_valide("1234"));
        assert!(pin_valide("123456"));
        assert!(!pin_valide("123"));
        assert!(!pin_valide("1234567"));
        assert!(!pin_valide("12a4"));

        let stocke = definir_pin("482913").unwrap();
        assert!(verifier_pin("482913", &stocke));
        assert!(!verifier_pin("482914", &stocke));
    }
}
