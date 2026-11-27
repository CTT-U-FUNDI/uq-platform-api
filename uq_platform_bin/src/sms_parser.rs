// ==========================================================
// SMS PARSER — extraction structurée des SMS mobile money
// ==========================================================
// Les opérateurs (M-Pesa, Airtel, Wave, Orange) envoient des
// SMS de confirmation avec des formats prévisibles. Ce parseur
// extrait : montant, devise, destinataire, référence, date/heure.
// Zéro dépendance, zéro coût — du regex sur du texte déjà OCRisé.

use serde_json::json;
use regex::Regex;

#[derive(Debug, Clone)]
pub struct PreuveSms {
    pub operateur: String,
    pub montant: f64,
    pub devise: String,
    pub destinataire: String,
    pub reference: String,
    pub horodatage: String,
    pub confiance: f64, // 0.0-1.0
}

/// Parse un SMS de confirmation mobile money.
/// Retourne None si le format n'est pas reconnu.
pub fn parser_sms(texte: &str) -> Option<PreuveSms> {
    let t = texte.to_lowercase();

    // Tous les parseurs opérateurs — on essaie chacun,
    // le premier qui matche gagne (un SMS peut ne pas
    // contenir le nom de l'opérateur).
    let operateurs: Vec<(&str, Vec<&str>)> = vec![
        ("mpesa", vec![
            r"(?i)kutuma\s+([\d,\.\s]+)\s*([A-Z]{2,3})?\s*kwa\s+([A-ZÀ-Ý][A-ZÀ-Ýa-zà-ÿ\s\.]+?)[\.\s]+(?:Reference|Rejista|Code)[:\s]*([A-Z0-9]+)",
            r"(?i)sent\s+([\d,\.\s]+)\s*([A-Z]{2,3})?\s*to\s+([A-ZÀ-Ý][A-ZÀ-Ýa-zà-ÿ\s\.]+?)[\.\s]+(?:Reference|Code|Ref)[:\s]*([A-Z0-9]+)",
        ]),
        ("airtel", vec![
            r"(?i)envoy[ée]\s+([\d\s\.]+)\s*([A-Z]{2,3})?\s*[aà]\s+([A-ZÀ-Ý][A-ZÀ-Ýa-zà-ÿ\s\.]+?)[\.\s]+(?:Ref|R[ée]f[ée]rence|Code)[:\s]*([A-Z0-9]+)",
            r"(?i)sent\s+([\d\s\.]+)\s*([A-Z]{2,3})?\s*to\s+([A-ZÀ-Ý][A-ZÀ-Ýa-zà-ÿ\s\.]+?)[\.\s]+(?:Ref|Reference|Code)[:\s]*([A-Z0-9]+)",
        ]),
        ("wave", vec![
            r"(?i)transfer[ée]s?\s+([\d\s\.]+)\s*([A-Z]{2,3})?\s*[aà]\s+([A-ZÀ-Ý][A-ZÀ-Ýa-zà-ÿ\s\.]+?)[\.\s]+(?:Code|Ref|R[ée]f)[:\s]*([A-Z0-9]+)",
            r"(?i)sent\s+([\d\s\.]+)\s*([A-Z]{2,3})?\s*to\s+([A-ZÀ-Ý][A-ZÀ-Ýa-zà-ÿ\s\.]+?)[\.\s]+(?:Code|Ref)[:\s]*([A-Z0-9]+)",
        ]),
        ("orange", vec![
            r"(?i)paiement\s+de\s+([\d\s\.]+)\s*([A-Z]{2,3})?\s*[aà]\s+([A-ZÀ-Ý][A-ZÀ-Ýa-zà-ÿ\s\.]+?)[\.\s]+(?:Ref|R[ée]f|Code)[:\s]*([A-Z0-9]+)",
            r"(?i)payment\s+of\s+([\d\s\.]+)\s*([A-Z]{2,3})?\s*to\s+([A-ZÀ-Ý][A-ZÀ-Ýa-zà-ÿ\s\.]+?)[\.\s]+(?:Ref|Code)[:\s]*([A-Z0-9]+)",
        ]),
    ];

    // Si le texte mentionne un opérateur, on le tente en premier
    let ordre: Vec<usize> = if t.contains("mpesa") || t.contains("m-pesa") {
        vec![0, 1, 2, 3]
    } else if t.contains("airtel") {
        vec![1, 0, 2, 3]
    } else if t.contains("wave") {
        vec![2, 0, 1, 3]
    } else if t.contains("orange") {
        vec![3, 0, 1, 2]
    } else {
        vec![0, 1, 2, 3]
    };

    for idx in ordre {
        let (operateur, patterns) = &operateurs[idx];
        for pat in patterns {
            if let Ok(re) = Regex::new(pat) {
                if let Some(caps) = re.captures(texte) {
                    if let (Some(m), Some(dest), Some(reference)) =
                        (caps.get(1), caps.get(3), caps.get(4))
                    {
                        let montant_str = m.as_str().replace([',', ' '], "");
                        if let Ok(montant) = montant_str.parse::<f64>() {
                            let devise = caps.get(2).map(|x| x.as_str().to_string()).unwrap_or_default();
                            let destinataire = dest.as_str().trim().to_string();
                            let reference = reference.as_str().to_string();
                            let horodatage = extraire_horodatage(texte).unwrap_or_default();
                            let mut confiance = 0.0;
                            if montant > 0.0 { confiance += 0.3; }
                            if !devise.is_empty() { confiance += 0.2; }
                            if !destinataire.is_empty() { confiance += 0.3; }
                            if !reference.is_empty() { confiance += 0.2; }
                            return Some(PreuveSms {
                                operateur: operateur.to_string(),
                                montant, devise, destinataire, reference,
                                horodatage, confiance,
                            });
                        }
                    }
                }
            }
        }
    }
    None
}

/// Extrait la date/heure d'un SMS (formats variés)
fn extraire_horodatage(texte: &str) -> Option<String> {
    // "25/11/2026 14:32" ou "2026-11-25 14:32" ou "14:32"
    let patterns = [
        r"\d{2}/\d{2}/\d{4}\s+\d{2}:\d{2}",
        r"\d{4}-\d{2}-\d{2}\s+\d{2}:\d{2}",
        r"\d{2}:\d{2}",
    ];
    for pat in patterns {
        if let Ok(re) = Regex::new(pat) {
            if let Some(m) = re.find(texte) {
                return Some(m.as_str().to_string());
            }
        }
    }
    None
}

/// Vérifie qu'une preuve SMS correspond à une commande
pub fn verifier_contre_commande(
    preuve: &PreuveSms,
    montant_attendu: f64,
    nom_vendeur: &str,
    tolerance_montant: f64,
) -> serde_json::Value {
    let montant_ok = (preuve.montant - montant_attendu).abs() <= tolerance_montant;
    let nom_ok = preuve.destinataire.to_lowercase().contains(&nom_vendeur.to_lowercase())
        || nom_vendeur.to_lowercase().contains(&preuve.destinataire.to_lowercase());

    json!({
        "operateur": preuve.operateur,
        "montant": preuve.montant,
        "montant_ok": montant_ok,
        "destinataire": preuve.destinataire,
        "nom_ok": nom_ok,
        "reference": preuve.reference,
        "horodatage": preuve.horodatage,
        "confiance": preuve.confiance,
        "verdict": if montant_ok && nom_ok && preuve.confiance >= 0.7 { "valide" } else { "doute" }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_mpesa() {
        let sms = "Umefanikiwa kutuma 5,000.00 TZS kwa JUMA KADOGO. Reference: UGX2H7K9P4. Tarehe: 25/11/2026 14:32";
        let p = parser_sms(sms).expect("devrait parser");
        assert_eq!(p.operateur, "mpesa");
        assert_eq!(p.montant, 5000.0);
        assert!(p.reference.contains("UGX"));
    }

    #[test]
    fn parse_airtel() {
        let sms = "Vous avez envoye 5000 FC a BULONZA N. Ref: AIR123456. Le 25/11/2026 a 14:32";
        let p = parser_sms(sms).expect("devrait parser");
        assert_eq!(p.operateur, "airtel");
        assert_eq!(p.montant, 5000.0);
    }

    #[test]
    fn rejet_inconnu() {
        let sms = "Votre code OTP est 123456";
        assert!(parser_sms(sms).is_none());
    }
}
