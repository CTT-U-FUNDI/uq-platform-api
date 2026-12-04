// src/geo_lock/sierra_leone.rs — Données Sierra Leone
// 5 divisions (provinces + zone occidentale) + villes.
// Indicatif +232, Leone (SLE) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/districts officiels
// (source : stats.sl / census.sl).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn sierra_leone() -> Self {
        Self {
            country_iso3: "SLE",
            country_iso2: "SL",
            name_fr: "Sierra Leone",
            region_level: "region",
            region_label_fr: "Province",
            phone_prefix: "+232",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::sierra_leone();

/// Les 5 divisions de Sierra Leone
pub const REGIONS: &[(&str, &str)] = &[
    ("SL-EAS", "Est"),
    ("SL-NOR", "Nord"),
    ("SL-NWE", "Nord-Ouest"),
    ("SL-SOU", "Sud"),
    ("SL-WES", "Ouest (Freetown)"),
];

/// Villes par division — chef-lieu + villes principales.
/// TODO : completer avec les villes/districts officiels.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("SL-WES", "SL-WES-FRE", "Freetown"),
    ("SL-WES", "SL-WES-WAT", "Waterloo"),
    ("SL-WES", "SL-WES-PEN", "Peninsula"),
    ("SL-EAS", "SL-EAS-KEN", "Kenema"),
    ("SL-EAS", "SL-EAS-KAI", "Kailahun"),
    ("SL-EAS", "SL-EAS-BLA", "Blama"),
    ("SL-NOR", "SL-NOR-MAK", "Makeni"),
    ("SL-NOR", "SL-NOR-KAB", "Kabala"),
    ("SL-NOR", "SL-NOR-KOI", "Koidu"),
    ("SL-NWE", "SL-NWE-PO", "Port Loko"),
    ("SL-NWE", "SL-NWE-LUN", "Lunsar"),
    ("SL-NWE", "SL-NWE-KAM", "Kambia"),
    ("SL-SOU", "SL-SOU-BO", "Bo"),
    ("SL-SOU", "SL-SOU-MOY", "Moyamba"),
    ("SL-SOU", "SL-SOU-BON", "Bonthe"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
