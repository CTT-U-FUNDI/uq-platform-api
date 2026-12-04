// src/geo_lock/senegal.rs — Données Sénégal
// 14 régions + villes.
// Indicatif +221, Franc CFA BCEAO (XOF) — zone UEMOA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : ansd.sn / recensement.gouv.sn).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn senegal() -> Self {
        Self {
            country_iso3: "SEN",
            country_iso2: "SN",
            name_fr: "Sénégal",
            region_level: "region",
            region_label_fr: "Région",
            phone_prefix: "+221",
            is_fcfa: true,
            fcfa_zone: Some("XOF"),
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::senegal();

/// Les 14 régions du Sénégal
pub const REGIONS: &[(&str, &str)] = &[
    ("SN-DAK", "Dakar"),
    ("SN-DIO", "Diourbel"),
    ("SN-FAT", "Fatick"),
    ("SN-KAF", "Kaffrine"),
    ("SN-KAO", "Kaolack"),
    ("SN-KED", "Kédougou"),
    ("SN-KOL", "Kolda"),
    ("SN-LOU", "Louga"),
    ("SN-MAT", "Matam"),
    ("SN-SAI", "Saint-Louis"),
    ("SN-SED", "Sédhiou"),
    ("SN-TAM", "Tambacounda"),
    ("SN-THI", "Thiès"),
    ("SN-ZIG", "Ziguinchor"),
];

/// Villes par région — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("SN-DAK", "SN-DAK-DAK", "Dakar"),
    ("SN-DAK", "SN-DAK-RUF", "Rufisque"),
    ("SN-THI", "SN-THI-THI", "Thiès"),
    ("SN-THI", "SN-THI-MBO", "Mbour"),
    ("SN-THI", "SN-THI-TOU", "Touba"),
    ("SN-LOU", "SN-LOU-LOU", "Louga"),
    ("SN-LOU", "SN-LOU-KHE", "Khéry"),
    ("SN-MAT", "SN-MAT-MAT", "Matam"),
    ("SN-MAT", "SN-MAT-KEL", "Kébémer"),
    ("SN-SAI", "SN-SAI-SAI", "Saint-Louis"),
    ("SN-SAI", "SN-SAI-POT", "Potou"),
    ("SN-KAO", "SN-KAO-KAO", "Kaolack"),
    ("SN-KAO", "SN-KAO-NDO", "Nioro du Rip"),
    ("SN-DIO", "SN-DIO-DIO", "Diourbel"),
    ("SN-DIO", "SN-DIO-MBA", "Mbacké"),
    ("SN-FAT", "SN-FAT-FAT", "Fatick"),
    ("SN-FAT", "SN-FAT-GOS", "Gossas"),
    ("SN-KAF", "SN-KAF-KAF", "Kaffrine"),
    ("SN-KAF", "SN-KAF-KOU", "Koungheul"),
    ("SN-KOL", "SN-KOL-KOL", "Kolda"),
    ("SN-KOL", "SN-KOL-VID", "Vélingara"),
    ("SN-SED", "SN-SED-SED", "Sédhiou"),
    ("SN-SED", "SN-SED-BIC", "Bichiri"),
    ("SN-ZIG", "SN-ZIG-ZIG", "Ziguinchor"),
    ("SN-ZIG", "SN-ZIG-OUS", "Oussouye"),
    ("SN-TAM", "SN-TAM-TAM", "Tambacounda"),
    ("SN-TAM", "SN-TAM-KED", "Kédougou"),
    ("SN-TAM", "SN-TAM-BAK", "Bakel"),
    ("SN-KED", "SN-KED-KED", "Kédougou"),
    ("SN-KED", "SN-KED-SAL", "Salémata"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
