// src/geo_lock/djibouti.rs — Données Djibouti
// 5 régions + villes.
// Indicatif +253, Franc djiboutien (DJF) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : instat.dj / anpi.d).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn djibouti() -> Self {
        Self {
            country_iso3: "DJI",
            country_iso2: "DJ",
            name_fr: "Djibouti",
            region_level: "region",
            region_label_fr: "Région",
            phone_prefix: "+253",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::djibouti();

/// Les 5 régions de Djibouti
pub const REGIONS: &[(&str, &str)] = &[
    ("DJ-DJI", "Djibouti-Ville"),
    ("DJ-ALI", "Ali Sabieh"),
    ("DJ-ART", "Arta"),
    ("DJ-DIK", "Dikhil"),
    ("DJ-OBK", "Obock"),
];

/// Villes par région.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("DJ-DJI", "DJ-DJI-DJI", "Djibouti"),
    ("DJ-DJI", "DJ-DJI-BAL", "Balbala"),
    ("DJ-ALI", "DJ-ALI-ALI", "Ali Sabieh"),
    ("DJ-ALI", "DJ-ALI-DIL", "Dill"),
    ("DJ-ART", "DJ-ART-ART", "Arta"),
    ("DJ-DIK", "DJ-DIK-DIK", "Dikhil"),
    ("DJ-DIK", "DJ-DIK-ASB", "As Eyla"),
    ("DJ-OBK", "DJ-OBK-OBK", "Obock"),
    ("DJ-OBK", "DJ-OBK-HAY", "Hayyi"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
