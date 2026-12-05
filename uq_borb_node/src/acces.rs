// ====================
// 🔐 ACCÈS — Wallet BORB standalone
// ====================
//
// « Sans compte UQ, pas de wallet BORB. Le wallet exige le KYC
//  vérifié. Sur PC : PIN + 24 mots. Sur smartphone via OTG :
//  biométrie + PIN. »
//
// Le wallet fonctionne INDÉPENDAMMENT de l'app UQ complète :
// il ne demande que son propre déverrouillage.
//
// ====================

use crate::cles::{self, TxASigner};
use ed25519_dalek::SigningKey;

/// Comment le wallet est déverrouillé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Appareil {
    /// PC / poste fixe : PIN + phrase de 24 mots.
    Pc,
    /// Smartphone connecté en OTG : biométrie + PIN.
    /// La phrase reste sur le gadget, jamais sur le téléphone.
    MobileOtg,
}

/// État d'un wallet BORB rattaché à un compte UQ.
#[derive(Debug, Clone)]
pub struct WalletAcces {
    /// Compte UQ propriétaire (liaison unique).
    pub uq: String,
    /// KYC UQ vérifié : obligatoire pour utiliser le wallet.
    pub kyc_verifie: bool,
    /// Mode de déverrouillage selon l'appareil.
    pub appareil: Appareil,
    /// Empreinte PIN stockée : "sel:hash" — jamais le PIN en clair.
    pub pin_stocke: Option<String>,
    /// Clé publique Ed25519 déclarée au réseau (annuaire).
    pub cle_publique: Option<[u8; 32]>,
}

/// Erreurs de déverrouillage, explicites pour l'UI.
#[derive(Debug, PartialEq)]
pub enum ErreurAcces {
    /// Pas de compte UQ → pas de wallet.
    SansCompteUq,
    /// KYC UQ non vérifié → wallet inutilisable.
    KycNonVerifie,
    /// PIN absent ou invalide.
    PinInvalide,
    /// Biométrie requise mais non fournie (OTG).
    BiometrieRequise,
    /// Phrase de 24 mots absente ou invalide.
    SeedInvalide,
}

impl WalletAcces {
    /// Crée l'accès au moment du rattachement UQ → wallet BORB.
    /// Exige un UQ valide et le statut KYC.
    pub fn lier(uq: &str, kyc_verifie: bool, appareil: Appareil) -> Result<Self, ErreurAcces> {
        if uq.trim().is_empty() {
            return Err(ErreurAcces::SansCompteUq);
        }
        if !kyc_verifie {
            return Err(ErreurAcces::KycNonVerifie);
        }
        Ok(Self {
            uq: uq.to_string(),
            kyc_verifie,
            appareil,
            pin_stocke: None,
            cle_publique: None,
        })
    }

    /// Définit le PIN wallet (4-6 chiffres). Retourne l'empreinte à stocker.
    pub fn definir_pin(&mut self, pin: &str) -> Result<(), ErreurAcces> {
        match cles::definir_pin(pin) {
            Some(stocke) => {
                self.pin_stocke = Some(stocke);
                Ok(())
            }
            None => Err(ErreurAcces::PinInvalide),
        }
    }

    /// Déverrouille le wallet et rend la clé de signature.
    ///
    /// - `pin` : code PIN wallet 4-6 chiffres.
    /// - `phrase_seed` : les 24 mots (requis sur PC ; sur OTG la phrase
    ///   reste sur le gadget et n'est pas redemandée au téléphone).
    /// - `biometrie_ok` : résultat de la vérification biométrique (OTG).
    pub fn deverrouiller(
        &self,
        pin: &str,
        phrase_seed: Option<&str>,
        biometrie_ok: bool,
    ) -> Result<SigningKey, ErreurAcces> {
        if !self.kyc_verifie {
            return Err(ErreurAcces::KycNonVerifie);
        }
        match self.appareil {
            Appareil::Pc => {
                // PC : PIN + 24 mots obligatoires.
                self.verifier_pin(pin)?;
                let phrase = phrase_seed.ok_or(ErreurAcces::SeedInvalide)?;
                if !cles::seed_valide(phrase) {
                    return Err(ErreurAcces::SeedInvalide);
                }
                cles::cle_depuis_seed(phrase).ok_or(ErreurAcces::SeedInvalide)
            }
            Appareil::MobileOtg => {
                // OTG : biométrie d'abord, puis PIN. La phrase ne quitte pas le gadget.
                if !biometrie_ok {
                    return Err(ErreurAcces::BiometrieRequise);
                }
                self.verifier_pin(pin)?;
                // Sur OTG, la clé est fournie par le gadget (session déjà ouverte).
                // Ici on exige quand même la phrase si le gadget la détient ;
                // le mode OTG pur passerait par une clé de session — voir plus bas.
                let phrase = phrase_seed.ok_or(ErreurAcces::SeedInvalide)?;
                if !cles::seed_valide(phrase) {
                    return Err(ErreurAcces::SeedInvalide);
                }
                cles::cle_depuis_seed(phrase).ok_or(ErreurAcces::SeedInvalide)
            }
        }
    }

    fn verifier_pin(&self, pin: &str) -> Result<(), ErreurAcces> {
        let stocke = self.pin_stocke.as_deref().ok_or(ErreurAcces::PinInvalide)?;
        if cles::verifier_pin(pin, stocke) {
            Ok(())
        } else {
            Err(ErreurAcces::PinInvalide)
        }
    }

    /// Enregistre la clé publique dans l'annuaire du wallet.
    pub fn declarer_cle_publique(&mut self, vk: [u8; 32]) {
        self.cle_publique = Some(vk);
    }

    /// Signe une tx wallet (message canonique UQ_BORB_TX_V1).
    pub fn signer_transaction(
        &self,
        pin: &str,
        phrase_seed: &str,
        biometrie_ok: bool,
        tx: &TxASigner,
    ) -> Result<[u8; 64], ErreurAcces> {
        let _sk = self.deverrouiller(pin, Some(phrase_seed), biometrie_ok)?;
        cles::signer_tx(phrase_seed, tx).ok_or(ErreurAcces::SeedInvalide)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cles::generer_seed;

    #[test]
    fn test_liaison_exige_uq_et_kyc() {
        assert_eq!(WalletAcces::lier("", true, Appareil::Pc).unwrap_err(), ErreurAcces::SansCompteUq);
        assert_eq!(WalletAcces::lier("UQ-1", false, Appareil::Pc).unwrap_err(), ErreurAcces::KycNonVerifie);
        assert!(WalletAcces::lier("UQ-1", true, Appareil::Pc).is_ok());
    }

    #[test]
    fn test_deverrouillage_pc() {
        let (_, phrase) = generer_seed();
        let mut w = WalletAcces::lier("UQ-1", true, Appareil::Pc).unwrap();
        w.definir_pin("246810").unwrap();

        // PIN seul ne suffit pas sur PC : il faut la phrase
        assert_eq!(w.deverrouiller("246810", None, false), Err(ErreurAcces::SeedInvalide));
        // PIN faux
        assert_eq!(
            w.deverrouiller("000000", Some(&phrase), false),
            Err(ErreurAcces::PinInvalide)
        );
        // PIN + phrase OK
        assert!(w.deverrouiller("246810", Some(&phrase), false).is_ok());
    }

    #[test]
    fn test_deverrouillage_otg_biometrie() {
        let (_, phrase) = generer_seed();
        let mut w = WalletAcces::lier("UQ-1", true, Appareil::MobileOtg).unwrap();
        w.definir_pin("135790").unwrap();

        // Sans biométrie : refusé même avec PIN + phrase
        assert_eq!(
            w.deverrouiller("135790", Some(&phrase), false),
            Err(ErreurAcces::BiometrieRequise)
        );
        // Biométrie + PIN + phrase : OK
        assert!(w.deverrouiller("135790", Some(&phrase), true).is_ok());
    }

    #[test]
    fn test_kyc_retire_le_wallet() {
        let mut w = WalletAcces::lier("UQ-1", true, Appareil::Pc).unwrap();
        w.kyc_verifie = false;
        w.definir_pin("1111").unwrap();
        let (_, phrase) = generer_seed();
        assert_eq!(
            w.deverrouiller("1111", Some(&phrase), false),
            Err(ErreurAcces::KycNonVerifie)
        );
    }
}
