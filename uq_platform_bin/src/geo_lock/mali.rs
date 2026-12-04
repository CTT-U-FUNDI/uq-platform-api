// src/geo_lock/mali.rs — Données Mali
// 10 régions + district de Bamako + villes.
// Indicatif +223, Franc CFA BCEAO (XOF) — zone UEMOA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : instat.ml / ml-map).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn mali() -> Self {
        Self {
            country_iso3: "MLI",
            country_iso2: "ML",
            name_fr: "Mali",
            region_level: "region",
            region_label_fr: "Région",
            phone_prefix: "+223",
            is_fcfa: true,
            fcfa_zone: Some("XOF"),
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::mali();

/// Régions + district de Bamako du Mali
pub const REGIONS: &[(&str, &str)] = &[
    ("ML-BAM", "Bamako"),
    ("ML-KAY", "Kayes"),
    ("ML-KOU", "Koulikoro"),
    ("ML-SIK", "Sikasso"),
    ("ML-SEG", "Ségou"),
    ("ML-MOP", "Mopti"),
    ("ML-TOM", "Tombouctou"),
    ("ML-GAO", "Gao"),
    ("ML-KID", "Kidal"),
    ("ML-MEN", "Ménaka"),
    ("ML-TAO", "Taoudén"),
];

/// Villes par région — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("ML-BAM", "ML-BAM-BAM", "Bamako"),
    ("ML-KAY", "ML-KAY-KAY", "Kayes"),
    ("ML-KAY", "ML-KAY-NIO", "Nioro"),
    ("ML-KAY", "ML-KAY-BAF", "Bafoulabé"),
    ("ML-KOU", "ML-KOU-KUL", "Koutiala"),
    ("ML-KOU", "ML-KOU-KIT", "Kita"),
    ("ML-KOU", "ML-KOU-NIA", "Niafunké"),
    ("ML-SIK", "ML-SIK-SIK", "Sikasso"),
    ("ML-SIK", "ML-SIK-BOU", "Bougouni"),
    ("ML-SEG", "ML-SEG-SEG", "Ségou"),
    ("ML-SEG", "ML-SEG-NIA", "Niono"),
    ("ML-SEG", "ML-SEG-BAN", "Bandiagara"),
    ("ML-MOP", "ML-MOP-MOP", "Mopti"),
    ("ML-MOP", "ML-MOP-BAN", "Bandiagara"),
    ("ML-MOP", "ML-MOP-DOU", "Douentza"),
    ("ML-TOM", "ML-TOM-TOM", "Tombouctou"),
    ("ML-TOM", "ML-TOM-GUND", "Goundam"),
    ("ML-GAO", "ML-GAO-GAO", "Gao"),
    ("ML-GAO", "ML-GAO-ANS", "Ansongo"),
    ("ML-KID", "ML-KID-KID", "Kidal"),
    ("ML-KID", "ML-KID-TES", "Tessalit"),
    ("ML-MEN", "ML-MEN-MEN", "Ménaka"),
    ("ML-MEN", "ML-MEN-AND", "Andéramboukane"),
    ("ML-TAO", "ML-TAO-TAO", "Taoudén"),
    ("ML-TAO", "ML-TAO-ACH", "Achouratt"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
