// src/geo_lock/eswatini.rs — Données Eswatini
// 4 régions + villes.
// Indicatif +268, Lilangeni (SZL) — zone rand (pas FCFA).
// TODO : completer CITIES avec les villes/communes officielles
// (source : swazistats.org.sz / census).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn eswatini() -> Self {
        Self {
            country_iso3: "SWZ",
            country_iso2: "SZ",
            name_fr: "Eswatini",
            region_level: "region",
            region_label_fr: "Région",
            phone_prefix: "+268",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::eswatini();

/// Les 4 régions d'Eswatini
pub const REGIONS: &[(&str, &str)] = &[
    ("SZ-HHO", "Hhohho"),
    ("SZ-MAN", "Manzini"),
    ("SZ-SHU", "Shiselweni"),
    ("SZ-LUB", "Lubombo"),
];

/// Villes par région — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("SZ-MAN", "SZ-MAN-MAN", "Manzini"),
    ("SZ-MAN", "SZ-MAN-MAT", "Matsapha"),
    ("SZ-HHO", "SZ-HHO-MBA", "Mbabane"),
    ("SZ-HHO", "SZ-HHO-MLU", "Malkerns"),
    ("SZ-SHU", "SZ-SHU-NHL", "Nhlangano"),
    ("SZ-SHU", "SZ-SHU-HLU", "Hluti"),
    ("SZ-LUB", "SZ-LUB-SIS", "Siteki"),
    ("SZ-LUB", "SZ-LUB-BIG", "Big Bend"),
    ("SZ-LUB", "SZ-LUB-MON", "Mpondzini"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
