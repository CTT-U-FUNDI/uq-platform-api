// src/geo_lock/lesotho.rs — Données Lesotho
// 10 districts + villes.
// Indicatif +266, Loti (LSL) — zone rand (pas FCFA).
// TODO : completer CITIES avec les villes/communes officielles
// (source : bos.gov.ls / census).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn lesotho() -> Self {
        Self {
            country_iso3: "LSO",
            country_iso2: "LS",
            name_fr: "Lesotho",
            region_level: "region",
            region_label_fr: "District",
            phone_prefix: "+266",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::lesotho();

/// Les 10 districts du Lesotho
pub const REGIONS: &[(&str, &str)] = &[
    ("LS-BER", "Bere"),
    ("LS-BUT", "Butha-Buthe"),
    ("LS-LER", "Leribe"),
    ("LS-MAH", "Mafeteng"),
    ("LS-MAS", "Maseru"),
    ("LS-MOH", "Mohale's Hoek"),
    ("LS-QUT", "Qacha's Nek"),
    ("LS-QUT2", "Quthing"),
    ("LS-THA", "Thaba-Tseka"),
    ("LS-MOR", "Mokhotlong"),
];

/// Villes par district — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("LS-MAS", "LS-MAS-MAS", "Maseru"),
    ("LS-MAS", "LS-MAS-MOR", "Morija"),
    ("LS-MAH", "LS-MAH-MAH", "Mafeteng"),
    ("LS-LER", "LS-LER-LER", "Leribe"),
    ("LS-LER", "LS-LER-KHA", "Khakhea"),
    ("LS-BUT", "LS-BUT-BUT", "Butha-Buthe"),
    ("LS-MOH", "LS-MOH-MOH", "Mohale's Hoek"),
    ("LS-MOH", "LS-MOH-MOR", "Morija"),
    ("LS-BER", "LS-BER-BER", "Teyateyaneng"),
    ("LS-BER", "LS-BER-HOB", "Hobhouse"),
    ("LS-QUT", "LS-QUT-QUT", "Qacha's Nek"),
    ("LS-QUT2", "LS-QUT2-QUT", "Quthing"),
    ("LS-THA", "LS-THA-THA", "Thaba-Tseka"),
    ("LS-THA", "LS-THA-LEN", "Lentsweletau"),
    ("LS-MOR", "LS-MOR-MOR", "Mokhotlong"),
    ("LS-MOR", "LS-MOR-LEK", "Lekhalalong"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
