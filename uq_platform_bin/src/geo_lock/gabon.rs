// src/geo_lock/gabon.rs — Données Gabon
// 9 provinces + villes.
// Indicatif +241, Franc CFA BEAC (XAF) — zone CEMAC.
// TODO : completer CITIES avec les villes/communes officielles
// (source : stat-gabon.ga / dgdst.gouv.ga).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn gabon() -> Self {
        Self {
            country_iso3: "GAB",
            country_iso2: "GA",
            name_fr: "Gabon",
            region_level: "region",
            region_label_fr: "Province",
            phone_prefix: "+241",
            is_fcfa: true,
            fcfa_zone: Some("XAF"),
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::gabon();

/// Les 9 provinces du Gabon
pub const REGIONS: &[(&str, &str)] = &[
    ("GA-EST", "Estuaire"),
    ("GA-HAU", "Haut-Ogooué"),
    ("GA-MOY", "Moyen-Ogooué"),
    ("GA-NGU", "Ngounié"),
    ("GA-NYA", "Nyanga"),
    ("GA-OGI", "Ogooué-Ivindo"),
    ("GA-OGI2", "Ogooué-Lolo"),
    ("GA-OGM", "Ogooué-Maritime"),
    ("GA-WOL", "Woleu-Ntem"),
];

/// Villes par province — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("GA-EST", "GA-EST-LIB", "Libreville"),
    ("GA-EST", "GA-EST-FRA", "Franceville"),
    ("GA-EST", "GA-EST-NKU", "Nkok"),
    ("GA-EST", "GA-EST-OVIN", "Owendo"),
    ("GA-HAU", "GA-HAU-FRA", "Franceville"),
    ("GA-HAU", "GA-HAU-MOANDA", "Moanda"),
    ("GA-HAU", "GA-HAU-MONT", "Bongoville"),
    ("GA-MOY", "GA-MOY-LAM", "Lambaréné"),
    ("GA-MOY", "GA-MOY-BIFO", "Bifoun"),
    ("GA-NGU", "GA-NGU-MOI", "Mouila"),
    ("GA-NGU", "GA-NGU-MOU", "Moungali"),
    ("GA-NYA", "GA-NYA-TCH", "Tchibanga"),
    ("GA-NYA", "GA-NYA-OUAGA", "Onguéné"),
    ("GA-OGI", "GA-OGI-MAK", "Makokou"),
    ("GA-OGI", "GA-OGI-OYEM", "Oyem"),
    ("GA-OGI2", "GA-OGI2-MBI", "Mbigou"),
    ("GA-OGM", "GA-OGM-POG", "Port-Gentil"),
    ("GA-OGM", "GA-OGM-GOM", "Gombe"),
    ("GA-WOL", "GA-WOL-OYE", "Oyem"),
    ("GA-WOL", "GA-WOL-BIT", "Bitam"),
    ("GA-WOL", "GA-WOL-MIN", "Minvoul"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
