// src/geo_lock/soudan_sud.rs — Données Soudan du Sud
// 10 états + villes.
// Indicatif +211, Livre soudanais (SSP) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : sscc.gov.ss / census).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn soudan_sud() -> Self {
        Self {
            country_iso3: "SSD",
            country_iso2: "SS",
            name_fr: "Soudan du Sud",
            region_level: "region",
            region_label_fr: "État",
            phone_prefix: "+211",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::soudan_sud();

/// Les 10 états du Soudan du Sud
pub const REGIONS: &[(&str, &str)] = &[
    ("SS-CEN", "Centre (Juba)"),
    ("SS-EAS", "Est"),
    ("SS-LIV", "Lacs"),
    ("SS-NOR", "Nord"),
    ("SS-UNO", "Unité"),
    ("SS-UPP", "Hauts Nil"),
    ("SS-UTA", "Ouest Bahr el Ghazal"),
    ("SS-WES", "Ouest Équatoria"),
    ("SS-EST", "Équatoria-Oriental"),
    ("SS-JOG", "Jonglei"),
];

/// Villes par état — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("SS-CEN", "SS-CEN-JUB", "Juba"),
    ("SS-CEN", "SS-CEN-WAU", "Wau"),
    ("SS-CEN", "SS-CEN-MUN", "Mundri"),
    ("SS-JOG", "SS-JOG-BOR", "Bor"),
    ("SS-JOG", "SS-JOG-MAL", "Malakal"),
    ("SS-UPP", "SS-UPP-MAL", "Malakal"),
    ("SS-UPP", "SS-UPP-ON", "Oningk"),
    ("SS-LIV", "SS-LIV-YEI", "Yei"),
    ("SS-LIV", "SS-LIV-TOR", "Torit"),
    ("SS-LIV", "SS-LIV-REN", "Renk"),
    ("SS-NOR", "SS-NOR-MAL", "Malakal"),
    ("SS-NOR", "SS-NOR-PAN", "Panikang"),
    ("SS-UNO", "SS-UNO-REN", "Renk"),
    ("SS-UNO", "SS-UNO-MAB", "Maban"),
    ("SS-UTA", "SS-UTA-WAU", "Wau"),
    ("SS-UTA", "SS-UTA-GOK", "Gok"),
    ("SS-WES", "SS-WES-YEI", "Yei"),
    ("SS-WES", "SS-WES-MAR", "Maridi"),
    ("SS-WES", "SS-WES-NIM", "Nimule"),
    ("SS-EST", "SS-EST-TOR", "Torit"),
    ("SS-EST", "SS-EST-IKO", "Ikotos"),
    ("SS-EAS", "SS-EAS-BOR", "Bor"),
    ("SS-EAS", "SS-EAS-PIB", "Pibor"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
