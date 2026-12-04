// src/geo_lock/soudan.rs — Données Soudan
// 18 wilayat + villes.
// Indicatif +249, Livre soudanais (SDG) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : cbs.gov.sd / census).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn soudan() -> Self {
        Self {
            country_iso3: "SDN",
            country_iso2: "SD",
            name_fr: "Soudan",
            region_level: "region",
            region_label_fr: "Wilaya",
            phone_prefix: "+249",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::soudan();

/// Les 18 wilayat du Soudan
pub const REGIONS: &[(&str, &str)] = &[
    ("SD-KHA", "Khartoum"),
    ("SD-GED", "Gedaref"),
    ("SD-SIN", "Sennar"),
    ("SD-ALB", "Al Jazirah"),
    ("SD-WHI", "White Nile"),
    ("SD-NOR", "Northern"),
    ("SD-RIV", "River Nile"),
    ("SD-SUD", "Southern Kordofan"),
    ("SD-WES", "West Kordofan"),
    ("SD-NBA", "North Darfur"),
    ("SD-CDA", "Central Darfur"),
    ("SD-SDA", "South Darfur"),
    ("SD-WDA", "West Darfur"),
    ("SD-NBA2", "North Kordofan"),
    ("SD-RED", "Red Sea"),
    ("SD-KAS", "Kassala"),
    ("SD-BLU", "Blue Nile"),
    ("SD-EDA", "East Darfur"),
];

/// Villes par wilaya — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("SD-KHA", "SD-KHA-KHA", "Khartoum"),
    ("SD-KHA", "SD-KHA-OMD", "Omdurman"),
    ("SD-KHA", "SD-KHA-KHA2", "Khartoum Nord"),
    ("SD-GED", "SD-GED-GED", "Gedaref"),
    ("SD-GED", "SD-GED-FAS", "Fashir"),
    ("SD-SIN", "SD-SIN-SIN", "Sennar"),
    ("SD-SIN", "SD-SIN-SIN2", "Sinja"),
    ("SD-ALB", "SD-ALB-WAD", "Wad Medani"),
    ("SD-ALB", "SD-ALB-GEZ", "Gezira"),
    ("SD-WHI", "SD-WHI-RAB", "Rabak"),
    ("SD-WHI", "SD-WHI-KAR", "Kosti"),
    ("SD-NOR", "SD-NOR-DON", "Dongola"),
    ("SD-NOR", "SD-NOR-KAR", "Karima"),
    ("SD-RIV", "SD-RIV-ATB", "Atbara"),
    ("SD-RIV", "SD-RIV-GER", "Gerga"),
    ("SD-SUD", "SD-SUD-KAD", "Kadugli"),
    ("SD-SUD", "SD-SUD-DEB", "Dilling"),
    ("SD-WES", "SD-WES-ELF", "El Obeid"),
    ("SD-WES", "SD-WES-MUG", "Muglad"),
    ("SD-NBA", "SD-NBA-FAS", "Fashir"),
    ("SD-NBA", "SD-NBA-ELF", "El Fasher"),
    ("SD-CDA", "SD-CDA-ZAL", "Zalingei"),
    ("SD-CDA", "SD-CDA-UM", "Umm Kadada"),
    ("SD-SDA", "SD-SDA-NYE", "Nyala"),
    ("SD-SDA", "SD-SDA-ED", "Ed Daein"),
    ("SD-WDA", "SD-WDA-GEN", "Geneina"),
    ("SD-WDA", "SD-WDA-ZAL", "Zalingei"),
    ("SD-NBA2", "SD-NBA2-ELF", "El Obeid"),
    ("SD-NBA2", "SD-NBA2-KAD", "Kadugli"),
    ("SD-RED", "SD-RED-POR", "Port Sudan"),
    ("SD-RED", "SD-RED-SWA", "Suwakin"),
    ("SD-KAS", "SD-KAS-KAS", "Kassala"),
    ("SD-KAS", "SD-KAS-ALQ", "Al Qadarif"),
    ("SD-BLU", "SD-BLU-DAM", "Damazin"),
    ("SD-BLU", "SD-BLU-SIN", "Sennar"),
    ("SD-EDA", "SD-EDA-EDA", "Ed Daein"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
