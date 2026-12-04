// src/geo_lock/zambie.rs — Données Zambie
// 10 provinces + villes.
// Indicatif +260, Kwacha zambien (ZMW) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : zamstats.gov.zm / provinces).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn zambie() -> Self {
        Self {
            country_iso3: "ZMB",
            country_iso2: "ZM",
            name_fr: "Zambie",
            region_level: "region",
            region_label_fr: "Province",
            phone_prefix: "+260",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::zambie();

/// Les 10 provinces de Zambie
pub const REGIONS: &[(&str, &str)] = &[
    ("ZM-CEN", "Centre"),
    ("ZM-COP", "Copperbelt"),
    ("ZM-EAS", "Est"),
    ("ZM-LUS", "Lusaka"),
    ("ZM-NOR", "Nord"),
    ("ZM-NOR2", "Nord-Ouest"),
    ("ZM-SOU", "Sud"),
    ("ZM-SOU2", "Sud-Ouest"),
    ("ZM-WES", "Ouest"),
    ("ZM-MUC", "Muchinga"),
];

/// Villes par province — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("ZM-LUS", "ZM-LUS-LUS", "Lusaka"),
    ("ZM-COP", "ZM-COP-KIT", "Kitwe"),
    ("ZM-COP", "ZM-COP-NDO", "Ndola"),
    ("ZM-COP", "ZM-COP-CHI", "Chingola"),
    ("ZM-WES", "ZM-WES-LIV", "Livingstone"),
    ("ZM-WES", "ZM-WES-MAR", "Mazabuka"),
    ("ZM-EAS", "ZM-EAS-CHI", "Chipata"),
    ("ZM-EAS", "ZM-EAS-KAT", "Katete"),
    ("ZM-CEN", "ZM-CEN-KAB", "Kabwe"),
    ("ZM-CEN", "ZM-CEN-SER", "Serenje"),
    ("ZM-NOR", "ZM-NOR-KAS", "Kasama"),
    ("ZM-NOR", "ZM-NOR-MPU", "Mpulungu"),
    ("ZM-NOR2", "ZM-NOR2-SOL", "Solwezi"),
    ("ZM-NOR2", "ZM-NOR2-KIT", "Kitwe"),
    ("ZM-SOU", "ZM-SOU-MAZ", "Mazabuka"),
    ("ZM-SOU", "ZM-SOU-SIN", "Sinazongwe"),
    ("ZM-SOU2", "ZM-SOU2-SES", "Sesheke"),
    ("ZM-SOU2", "ZM-SOU2-KAL", "Kalomo"),
    ("ZM-MUC", "ZM-MUC-CHI", "Chipata"),
    ("ZM-MUC", "ZM-MUC-CHP", "Chinsali"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
