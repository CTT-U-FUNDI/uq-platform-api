// src/geo_lock/somalie.rs — Données Somalie
// États fédérés membres (FMS) + villes principales.
// Indicatif +252, Shilling somalien (SOS) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/districts officiels
// (source : planning.gov.so / nso.gov.so).
// Note : statuts des regions contestées (Somaliland, Puntland)
// non resolus — liste administrative FMS.

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn somalie() -> Self {
        Self {
            country_iso3: "SOM",
            country_iso2: "SO",
            name_fr: "Somalie",
            region_level: "region",
            region_label_fr: "État",
            phone_prefix: "+252",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::somalie();

/// États fédérés membres de Somalie
pub const REGIONS: &[(&str, &str)] = &[
    ("SO-AWD", "Awdal"),
    ("SO-BAK", "Bakool"),
    ("SO-BAR", "Bari"),
    ("SO-BAY", "Bay"),
    ("SO-BAN", "Banaadir"),
    ("SO-GAL", "Galguduud"),
    ("SO-GED", "Gedo"),
    ("SO-HII", "Hiiraan"),
    ("SO-JUB", "Jubaland"),
    ("SO-LOJ", "Lower Juba"),
    ("SO-LOS", "Lower Shabelle"),
    ("SO-MIJ", "Middle Juba"),
    ("SO-MIS", "Middle Shabelle"),
    ("SO-MUD", "Mudug"),
    ("SO-NUG", "Nugaal"),
    ("SO-SAN", "Sanaag"),
    ("SO-SOO", "Sool"),
    ("SO-TOG", "Togdheer"),
    ("SO-WOQ", "Woqooyi Galbeed"),
];

/// Villes par état — chef-lieu + villes principales.
/// TODO : completer avec les villes/districts officiels.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("SO-BAN", "SO-BAN-MOG", "Mogadishu"),
    ("SO-BAN", "SO-BAN-BAL", "Balad"),
    ("SO-WOQ", "SO-WOQ-HAR", "Hargeisa"),
    ("SO-WOQ", "SO-WOQ-BUR", "Burao"),
    ("SO-TOG", "SO-TOG-GAL", "Gaalkayo"),
    ("SO-MUD", "SO-MUD-JAR", "Jarar"),
    ("SO-NUG", "SO-NUG-GAR", "Garowe"),
    ("SO-SAN", "SO-SAN-CER", "Ceerigabo"),
    ("SO-SOO", "SO-SOO-LAS", "Las Anod"),
    ("SO-AWD", "SO-AWD-BOO", "Boorama"),
    ("SO-BAK", "SO-BAK-XAR", "Xaradheere"),
    ("SO-BAR", "SO-BAR-BOS", "Bossaso"),
    ("SO-BAR", "SO-BAR-QAR", "Qardho"),
    ("SO-BAY", "SO-BAY-KIS", "Kismayo"),
    ("SO-BAY", "SO-BAY-DHA", "Dhahar"),
    ("SO-GAL", "SO-GAL-DUS", "Dusamareb"),
    ("SO-GAL", "SO-GAL-GAR", "Galkayo"),
    ("SO-GED", "SO-GED-BAR", "Bardera"),
    ("SO-GED", "SO-GED-DOL", "Dolow"),
    ("SO-HII", "SO-HII-BEA", "Beledweyne"),
    ("SO-HII", "SO-HII-JAR", "Jalalaqsi"),
    ("SO-JUB", "SO-JUB-KIS", "Kismayo"),
    ("SO-LOJ", "SO-LOJ-DIF", "Dif"),
    ("SO-LOJ", "SO-LOJ-AFG", "Afmadow"),
    ("SO-LOS", "SO-LOS-MER", "Merca"),
    ("SO-LOS", "SO-LOS-AMA", "Aman"),
    ("SO-MIJ", "SO-MIJ-BUR", "Burao"),
    ("SO-MIJ", "SO-MIJ-JAR", "Jarar"),
    ("SO-MIS", "SO-MIS-JOW", "Jowhar"),
    ("SO-MIS", "SO-MIS-MAH", "Mahaday"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
