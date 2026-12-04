// src/geo_lock/afrique_sud.rs — Données Afrique du Sud
// 9 provinces + villes.
// Indicatif +27, Rand (ZAR) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : statssa.gov.za / provinces).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn afrique_sud() -> Self {
        Self {
            country_iso3: "ZAF",
            country_iso2: "ZA",
            name_fr: "Afrique du Sud",
            region_level: "region",
            region_label_fr: "Province",
            phone_prefix: "+27",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::afrique_sud();

/// Les 9 provinces d'Afrique du Sud
pub const REGIONS: &[(&str, &str)] = &[
    ("ZA-EC", "Eastern Cape"),
    ("ZA-FS", "Free State"),
    ("ZA-GT", "Gauteng"),
    ("ZA-KZN", "KwaZulu-Natal"),
    ("ZA-LP", "Limpopo"),
    ("ZA-MP", "Mpumalanga"),
    ("ZA-NC", "Northern Cape"),
    ("ZA-NW", "North West"),
    ("ZA-WC", "Western Cape"),
];

/// Villes par province — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("ZA-GT", "ZA-GT-JOH", "Johannesburg"),
    ("ZA-GT", "ZA-GT-PRE", "Pretoria"),
    ("ZA-GT", "ZA-GT-SOW", "Soweto"),
    ("ZA-WC", "ZA-WC-CAP", "Cape Town"),
    ("ZA-WC", "ZA-WC-STEL", "Stellenbosch"),
    ("ZA-WC", "ZA-WC-PAR", "Paarl"),
    ("ZA-KZN", "ZA-KZN-DUR", "Durban"),
    ("ZA-KZN", "ZA-KZN-PMB", "Pietermaritzburg"),
    ("ZA-KZN", "ZA-KZN-RIC", "Richards Bay"),
    ("ZA-EC", "ZA-EC-POR", "Port Elizabeth"),
    ("ZA-EC", "ZA-EC-EAS", "East London"),
    ("ZA-FS", "ZA-FS-BLO", "Bloemfontein"),
    ("ZA-FS", "ZA-FS-WEL", "Welkom"),
    ("ZA-LP", "ZA-LP-POL", "Polokwane"),
    ("ZA-LP", "ZA-LP-TZA", "Tzaneen"),
    ("ZA-MP", "ZA-MP-MBO", "Mbombela"),
    ("ZA-MP", "ZA-MP-ERM", "Ermelo"),
    ("ZA-NC", "ZA-NC-KIM", "Kimberley"),
    ("ZA-NC", "ZA-NC-UPI", "Upington"),
    ("ZA-NW", "ZA-NW-RUS", "Rustenburg"),
    ("ZA-NW", "ZA-NW-MAF", "Mafikeng"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
