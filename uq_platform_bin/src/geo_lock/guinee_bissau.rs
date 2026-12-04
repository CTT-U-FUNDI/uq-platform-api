// src/geo_lock/guinee_bissau.rs — Données Guinée-Bissau
// 9 régions + villes.
// Indicatif +245, Franc CFA BCEAO (XOF) — zone UEMOA.
// TODO : completer CITIES avec les villes/secteurs officiels
// (source : ine.gob.gw).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn guinee_bissau() -> Self {
        Self {
            country_iso3: "GNB",
            country_iso2: "GW",
            name_fr: "Guinée-Bissau",
            region_level: "region",
            region_label_fr: "Région",
            phone_prefix: "+245",
            is_fcfa: true,
            fcfa_zone: Some("XOF"),
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::guinee_bissau();

/// Les 9 régions de Guinée-Bissau
pub const REGIONS: &[(&str, &str)] = &[
    ("GW-BAF", "Bafatá"),
    ("GW-BIO", "Biombo"),
    ("GW-BIS", "Bissau"),
    ("GW-BOL", "Bolama"),
    ("GW-CAC", "Cacheu"),
    ("GW-GAB", "Gabú"),
    ("GW-OIO", "Oio"),
    ("GW-QUI", "Quínara"),
    ("GW-TOM", "Tombali"),
];

/// Villes par région — chef-lieu + villes principales.
/// TODO : completer avec les villes/secteurs officiels.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("GW-BIS", "GW-BIS-BIS", "Bissau"),
    ("GW-BIS", "GW-BIS-MAN", "Mansôa"),
    ("GW-BAF", "GW-BAF-BAF", "Bafatá"),
    ("GW-BAF", "GW-BAF-GAL", "Galomaro"),
    ("GW-BIO", "GW-BIO-MAN", "Mansôa"),
    ("GW-BIO", "GW-BIO-BOL", "Bolama"),
    ("GW-BOL", "GW-BOL-BOL", "Bolama"),
    ("GW-CAC", "GW-CAC-CAC", "Cacheu"),
    ("GW-CAC", "GW-CAC-COL", "Colomba"),
    ("GW-GAB", "GW-GAB-GAB", "Gabú"),
    ("GW-GAB", "GW-GAB-BOE", "Boé"),
    ("GW-OIO", "GW-OIO-BOV", "Bissorã"),
    ("GW-OIO", "GW-OIO-BAF", "Bafatá"),
    ("GW-QUI", "GW-QUI-QUE", "Quebo"),
    ("GW-QUI", "GW-QUI-BIA", "Buba"),
    ("GW-TOM", "GW-TOM-BUB", "Buba"),
    ("GW-TOM", "GW-TOM-BOL", "Bolama"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
