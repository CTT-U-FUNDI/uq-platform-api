// src/geo_lock/erythree.rs — Données Érythrée
// 6 zobas + villes.
// Indicatif +291, Nakfa (ERN) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : nsom.org / census 2012).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn erythree() -> Self {
        Self {
            country_iso3: "ERI",
            country_iso2: "ER",
            name_fr: "Érythrée",
            region_level: "region",
            region_label_fr: "Zoba",
            phone_prefix: "+291",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::erythree();

/// Les 6 zobas de l'Érythrée
pub const REGIONS: &[(&str, &str)] = &[
    ("ER-ASM", "Asmara"),
    ("ER-DEB", "Debub"),
    ("ER-ANR", "Anseba"),
    ("ER-GAS", "Gash-Barka"),
    ("ER-MAI", "Maekel"),
    ("ER-SNA", "Southern Red Sea"),
];

/// Villes par zoba — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("ER-ASM", "ER-ASM-ASM", "Asmara"),
    ("ER-ASM", "ER-ASM-CLI", "Clihk"),
    ("ER-MAI", "ER-MAI-MAI", "Mai-Mne"),
    ("ER-DEB", "ER-DEB-MEN", "Mendefera"),
    ("ER-DEB", "ER-DEB-DEK", "Dekemhare"),
    ("ER-DEB", "ER-DEB-ADI", "Adi Quala"),
    ("ER-ANR", "ER-ANR-KER", "Keren"),
    ("ER-ANR", "ER-ANR-BAR", "Barentu"),
    ("ER-ANR", "ER-ANR-TES", "Tessenei"),
    ("ER-GAS", "ER-GAS-TES", "Teseney"),
    ("ER-GAS", "ER-GAS-NAK", "Nakfa"),
    ("ER-GAS", "ER-GAS-FIL", "Filfil"),
    ("ER-SNA", "ER-SNA-MAS", "Massawa"),
    ("ER-SNA", "ER-SNA-TIO", "Tio"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
