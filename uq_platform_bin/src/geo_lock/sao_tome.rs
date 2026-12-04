// src/geo_lock/sao_tome.rs — Données São Tomé-et-Principe
// 2 régions (São Tomé + Príncipe) + districts/villes.
// Indicatif +239, Dobra (STD) — pas de zone FCFA.
// TODO : completer CITIES avec les districts officiels
// (source : ine.st / gov.st).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn sao_tome() -> Self {
        Self {
            country_iso3: "STP",
            country_iso2: "ST",
            name_fr: "São Tomé-et-Principe",
            region_level: "region",
            region_label_fr: "Île",
            phone_prefix: "+239",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::sao_tome();

/// Les 2 îles-régions
pub const REGIONS: &[(&str, &str)] = &[
    ("ST-SAO", "São Tomé"),
    ("ST-PRI", "Príncipe"),
];

/// Villes/districts par île.
/// TODO : completer avec les districts officiels.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("ST-SAO", "ST-SAO-SAO", "São Tomé"),
    ("ST-SAO", "ST-SAO-TRI", "Trindade"),
    ("ST-SAO", "ST-SAO-SAN", "Santana"),
    ("ST-SAO", "ST-SAO-CAN", "Caué"),
    ("ST-SAO", "ST-SAO-LEM", "Lembá"),
    ("ST-SAO", "ST-SAO-MEA", "Mé-Zóchi"),
    ("ST-SAO", "ST-SAO-ANG", "Angolars"),
    ("ST-SAO", "ST-SAO-AQU", "Água Grande"),
    ("ST-PRI", "ST-PRI-PRI", "Santo António"),
    ("ST-PRI", "ST-PRI-PNE", "Ponta Delgada"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
