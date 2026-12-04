// src/geo_lock/malawi.rs — Données Malawi
// 3 régions + villes.
// Indicatif +265, Kwacha (MWK) — pas de zone FCFA.
// TODO : completer CITIES avec les districts officiels (28)
// (source : nsomalawi.mw / census2018).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn malawi() -> Self {
        Self {
            country_iso3: "MWI",
            country_iso2: "MW",
            name_fr: "Malawi",
            region_level: "region",
            region_label_fr: "Région",
            phone_prefix: "+265",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::malawi();

/// Les 3 régions du Malawi
pub const REGIONS: &[(&str, &str)] = &[
    ("MW-NOR", "Nord"),
    ("MW-CEN", "Centre"),
    ("MW-SOU", "Sud"),
];

/// Villes par région — chef-lieu + villes principales.
/// TODO : completer avec les districts officiels (28).
pub const CITIES: &[(&str, &str, &str)] = &[
    ("MW-CEN", "MW-CEN-LIL", "Lilongwe"),
    ("MW-CEN", "MW-CEN-KAS", "Kasungu"),
    ("MW-CEN", "MW-CEN-MZUZ", "Mzuzu"),
    ("MW-NOR", "MW-NOR-MZU", "Mzuzu"),
    ("MW-NOR", "MW-NOR-KAR", "Karonga"),
    ("MW-NOR", "MW-NOR-NKH", "Nkhata Bay"),
    ("MW-SOU", "MW-SOU-BLA", "Blantyre"),
    ("MW-SOU", "MW-SOU-ZOM", "Zomba"),
    ("MW-SOU", "MW-SOU-MWA", "Mwanga"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
