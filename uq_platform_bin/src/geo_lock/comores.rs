// src/geo_lock/comores.rs — Données Comores
// 3 îles + villes.
// Indicatif +269, Franc comorien (KMF) — zone franc (CFP non, KMF).
// TODO : completer CITIES avec les villes/communes officielles
// (source : comores-web.gouv.km / insed).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn comores() -> Self {
        Self {
            country_iso3: "COM",
            country_iso2: "KM",
            name_fr: "Comores",
            region_level: "region",
            region_label_fr: "Île",
            phone_prefix: "+269",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::comores();

/// Les 3 îles des Comores
pub const REGIONS: &[(&str, &str)] = &[
    ("KM-GRA", "Grande Comore"),
    ("KM-ANJ", "Anjouan"),
    ("KM-MOH", "Mohéli"),
];

/// Villes par île.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("KM-GRA", "KM-GRA-MOR", "Moroni"),
    ("KM-GRA", "KM-GRA-FOM", "Fomboni"),
    ("KM-GRA", "KM-GRA-ITS", "Itsandra"),
    ("KM-GRA", "KM-GRA-MZI", "Mzingani"),
    ("KM-ANJ", "KM-ANJ-MOU", "Mutsamudu"),
    ("KM-ANJ", "KM-ANJ-DOM", "Domoni"),
    ("KM-ANJ", "KM-ANJ-FOM", "Fomboni"),
    ("KM-ANJ", "KM-ANJ-MBO", "Mbéni"),
    ("KM-MOH", "KM-MOH-FOM", "Fomboni"),
    ("KM-MOH", "KM-MOH-ITS", "Itsandra"),
    ("KM-MOH", "KM-MOH-MIR", "Mirontsi"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
