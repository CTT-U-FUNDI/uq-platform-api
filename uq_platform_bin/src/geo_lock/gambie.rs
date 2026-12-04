// src/geo_lock/gambie.rs — Données Gambie
// 1 ville + 5 divisions + villes.
// Indicatif +220, Dalasi (GMD) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : gamstats.gm / census).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn gambie() -> Self {
        Self {
            country_iso3: "GMB",
            country_iso2: "GM",
            name_fr: "Gambie",
            region_level: "region",
            region_label_fr: "Division",
            phone_prefix: "+220",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::gambie();

/// Les divisions de Gambie
pub const REGIONS: &[(&str, &str)] = &[
    ("GM-BAN", "Banjul"),
    ("GM-KAN", "Kanifing"),
    ("GM-BRI", "Brikama"),
    ("GM-KER", "Kerewan"),
    ("GM-MAN", "Mansa Konko"),
    ("GM-LOW", "Lower River"),
    ("GM-CEN", "Central River"),
    ("GM-UPP", "Upper River"),
    ("GM-NOR", "North Bank"),
    ("GM-WES", "West Coast"),
];

/// Villes par division — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("GM-BAN", "GM-BAN-BAN", "Banjul"),
    ("GM-KAN", "GM-KAN-SER", "Serrekunda"),
    ("GM-KAN", "GM-KAN-BAK", "Bakau"),
    ("GM-BRI", "GM-BRI-BRI", "Brikama"),
    ("GM-BRI", "GM-BRI-KAN", "Kanifing"),
    ("GM-KER", "GM-KER-KER", "Kerewan"),
    ("GM-KER", "GM-KER-FAR", "Farafenni"),
    ("GM-MAN", "GM-MAN-MAN", "Mansa Konko"),
    ("GM-MAN", "GM-MAN-ESS", "Essau"),
    ("GM-LOW", "GM-LOW-BAS", "Basse Santa Su"),
    ("GM-LOW", "GM-LOW-JAN", "Janjanbureh"),
    ("GM-LOW", "GM-LOW-KUN", "Kuntaur"),
    ("GM-CEN", "GM-CEN-JAN", "Janjanbureh"),
    ("GM-CEN", "GM-CEN-FAR", "Farafenni"),
    ("GM-UPP", "GM-UPP-BAS", "Basse"),
    ("GM-UPP", "GM-UPP-SAN", "Sankandi"),
    ("GM-NOR", "GM-NOR-KUD", "Kudang"),
    ("GM-NOR", "GM-NOR-LAT", "Latrekunda"),
    ("GM-WES", "GM-WES-SOM", "Soma"),
    ("GM-WES", "GM-WES-BAN", "Bansang"),
    ("GM-WES", "GM-WES-KUD", "Kudang"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
