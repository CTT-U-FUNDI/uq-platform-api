// src/geo_lock/congo.rs — Données Congo-Brazzaville
// 12 départements + villes.
// Indicatif +242, Franc CFA BEAC (XAF) — zone CEMAC.
// TODO : completer CITIES avec les villes/communes officielles
// (source : congo-site.cg / ins-congo).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn congo() -> Self {
        Self {
            country_iso3: "COG",
            country_iso2: "CG",
            name_fr: "Congo-Brazzaville",
            region_level: "region",
            region_label_fr: "Département",
            phone_prefix: "+242",
            is_fcfa: true,
            fcfa_zone: Some("XAF"),
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::congo();

/// Les 12 départements du Congo-Brazzaville
pub const REGIONS: &[(&str, &str)] = &[
    ("CG-BOU", "Bouenza"),
    ("CG-CUV", "Cuvette"),
    ("CG-CUV2", "Cuvette-Ouest"),
    ("CG-KOU", "Kouilou"),
    ("CG-LEK", "Lékoumou"),
    ("CG-LIK", "Likouala"),
    ("CG-NIA", "Niari"),
    ("CG-PLA", "Plateaux"),
    ("CG-PND", "Pointe-Noire"),
    ("CG-POO", "Pool"),
    ("CG-SAN", "Sangha"),
    ("CG-BRA", "Brazzaville"),
];

/// Villes par département — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("CG-BRA", "CG-BRA-BRA", "Brazzaville"),
    ("CG-PND", "CG-PND-PND", "Pointe-Noire"),
    ("CG-NIA", "CG-NIA-DOL", "Dolisie"),
    ("CG-NIA", "CG-NIA-MOSS", "Mossendjo"),
    ("CG-BOU", "CG-BOU-NKA", "Nkayi"),
    ("CG-BOU", "CG-BOU-MOU", "Mouyondzi"),
    ("CG-CUV", "CG-CUV-OWA", "Owando"),
    ("CG-CUV", "CG-CUV-MAC", "Makoua"),
    ("CG-CUV2", "CG-CUV2-EWO", "Ewo"),
    ("CG-CUV2", "CG-CUV2-OKO", "Okoko"),
    ("CG-KOU", "CG-KOU-HIND", "Hinda"),
    ("CG-KOU", "CG-KOU-MVOU", "Mvouti"),
    ("CG-LEK", "CG-LEK-SIB", "Sibiti"),
    ("CG-LEK", "CG-LEK-LEK", "Lékoumou"),
    ("CG-LIK", "CG-LIK-IMPFZ", "Impfondo"),
    ("CG-LIK", "CG-LIK-BET", "Betou"),
    ("CG-PLA", "CG-PLA-JOUB", "Joubert"),
    ("CG-PLA", "CG-PLA-OLMB", "Ollombo"),
    ("CG-POO", "CG-POO-KIN", "Kinkala"),
    ("CG-POO", "CG-POO-DJA", "Djambala"),
    ("CG-SAN", "CG-SAN-OUESSO", "Ouesso"),
    ("CG-SAN", "CG-SAN-SANTA", "Sangha"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
