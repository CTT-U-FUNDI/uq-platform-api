// src/geo_lock/zimbabwe.rs — Données Zimbabwe
// 10 provinces + villes.
// Indicatif +263, Dollar zimbabwéen (ZWL) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : zimstat.co.zw / provinces).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn zimbabwe() -> Self {
        Self {
            country_iso3: "ZWE",
            country_iso2: "ZW",
            name_fr: "Zimbabwe",
            region_level: "region",
            region_label_fr: "Province",
            phone_prefix: "+263",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::zimbabwe();

/// Les 10 provinces du Zimbabwe
pub const REGIONS: &[(&str, &str)] = &[
    ("ZW-BUL", "Bulawayo"),
    ("ZW-HAR", "Harare"),
    ("ZW-MAT", "Manicaland"),
    ("ZW-MAS", "Mashonaland Central"),
    ("ZW-MAE", "Mashonaland Est"),
    ("ZW-MAO", "Mashonaland Ouest"),
    ("ZW-MAT2", "Matabeleland Nord"),
    ("ZW-MAS2", "Matabeleland Sud"),
    ("ZW-MID", "Midlands"),
    ("ZW-MASV", "Masvingo"),
];

/// Villes par province — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("ZW-HAR", "ZW-HAR-HAR", "Harare"),
    ("ZW-HAR", "ZW-HAR-CHI", "Chitungwiza"),
    ("ZW-BUL", "ZW-BUL-BUL", "Bulawayo"),
    ("ZW-BUL", "ZW-BUL-GWU", "Gwanda"),
    ("ZW-MAT", "ZW-MAT-MUT", "Mutare"),
    ("ZW-MAT", "ZW-MAT-RUS", "Rusape"),
    ("ZW-MAS", "ZW-MAS-CHG", "Chinhoyi"),
    ("ZW-MAS", "ZW-MAS-MUR", "Murehwa"),
    ("ZW-MAE", "ZW-MAE-MUT", "Mutoko"),
    ("ZW-MAE", "ZW-MAE-MAR", "Marondera"),
    ("ZW-MAO", "ZW-MAO-CHE", "Chegutu"),
    ("ZW-MAO", "ZW-MAO-KAD", "Kadoma"),
    ("ZW-MAT2", "ZW-MAT2-VIC", "Victoria Falls"),
    ("ZW-MAT2", "ZW-MAT2-HWA", "Hwange"),
    ("ZW-MAS2", "ZW-MAS2-BEA", "Beitbridge"),
    ("ZW-MAS2", "ZW-MAS2-PLA", "Plumtree"),
    ("ZW-MID", "ZW-MID-GWE", "Gweru"),
    ("ZW-MID", "ZW-MID-KAD", "Kadoma"),
    ("ZW-MASV", "ZW-MASV-MAS", "Masvingo"),
    ("ZW-MASV", "ZW-MASV-CHR", "Chiredzi"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
