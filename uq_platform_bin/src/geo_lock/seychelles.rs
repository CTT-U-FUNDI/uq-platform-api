// src/geo_lock/seychelles.rs — Données Seychelles
// Îles principales + villes.
// Indicatif +248, Roupie seychelloise (SCR) — zone euro non.
// TODO : completer avec les districts officiels (25)
// (source : gov.sc / census2010).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn seychelles() -> Self {
        Self {
            country_iso3: "SYC",
            country_iso2: "SC",
            name_fr: "Seychelles",
            region_level: "region",
            region_label_fr: "Île",
            phone_prefix: "+248",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::seychelles();

/// Îles principales des Seychelles
pub const REGIONS: &[(&str, &str)] = &[
    ("SC-MAH", "Mahé"),
    ("SC-PRA", "Praslin"),
    ("SC-DIG", "La Digue"),
    ("SC-SIL", "Silhouette"),
    ("SC-NOR", "North Island"),
];

/// Villes par île — chef-lieu + villes principales.
/// TODO : completer avec les districts officiels.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("SC-MAH", "SC-MAH-VIC", "Victoria"),
    ("SC-MAH", "SC-MAH-AN", "Anse Royale"),
    ("SC-MAH", "SC-MAH-BEA", "Beau Vallon"),
    ("SC-MAH", "SC-MAH-TAK", "Takamaka"),
    ("SC-MAH", "SC-MAH-CAS", "Cascade"),
    ("SC-MAH", "SC-MAH-GLA", "Glacis"),
    ("SC-PRA", "SC-PRA-UNI", "Union Estate"),
    ("SC-PRA", "SC-PRA-AN", "Anse Lazio"),
    ("SC-DIG", "SC-DIG-PAT", "Patience"),
    ("SC-DIG", "SC-DIG-LA", "La Passe"),
    ("SC-SIL", "SC-SIL-HAL", "Halve Lune"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
