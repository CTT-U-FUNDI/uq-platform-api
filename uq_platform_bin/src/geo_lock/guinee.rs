// src/geo_lock/guinee.rs — Données Guinée
// 8 régions + villes.
// Indicatif +224, Franc guinéen (GNF) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : stat-guinee.org / rgph).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn guinee() -> Self {
        Self {
            country_iso3: "GIN",
            country_iso2: "GN",
            name_fr: "Guinée",
            region_level: "region",
            region_label_fr: "Région",
            phone_prefix: "+224",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::guinee();

/// Les 8 régions de Guinée
pub const REGIONS: &[(&str, &str)] = &[
    ("GN-BOK", "Boké"),
    ("GN-KIN", "Kindia"),
    ("GN-MAM", "Mamou"),
    ("GN-FAR", "Faranah"),
    ("GN-LAB", "Labé"),
    ("GN-KAN", "Kankan"),
    ("GN-NZE", "Nzérékoré"),
    ("GN-CON", "Conakry"),
];

/// Villes par région — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("GN-CON", "GN-CON-CON", "Conakry"),
    ("GN-CON", "GN-CON-KAL", "Kaloum"),
    ("GN-KIN", "GN-KIN-KIN", "Kindia"),
    ("GN-KIN", "GN-KIN-BOK", "Boké"),
    ("GN-BOK", "GN-BOK-BOK", "Boké"),
    ("GN-BOK", "GN-BOK-KOL", "Kolabougou"),
    ("GN-MAM", "GN-MAM-MAM", "Mamou"),
    ("GN-MAM", "GN-MAM-DAL", "Dalaba"),
    ("GN-FAR", "GN-FAR-FAR", "Faranah"),
    ("GN-FAR", "GN-FAR-SIG", "Siguiri"),
    ("GN-LAB", "GN-LAB-LAB", "Labé"),
    ("GN-LAB", "GN-LAB-PIT", "Pita"),
    ("GN-KAN", "GN-KAN-KAN", "Kankan"),
    ("GN-KAN", "GN-KAN-LEK", "Lékhé"),
    ("GN-NZE", "GN-NZE-NZE", "Nzérékoré"),
    ("GN-NZE", "GN-NZE-KIS", "Kissidougou"),
    ("GN-NZE", "GN-NZE-GUE", "Guécédou"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
