// src/geo_lock/guinee_equatoriale.rs — Données Guinée équatoriale
// Provinces + villes.
// Indicatif +240, Franc CFA BEAC (XAF) — zone CEMAC.
// TODO : completer CITIES avec les villes/communes officielles
// (source : inege.org / dgdst-gq).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn guinee_equatoriale() -> Self {
        Self {
            country_iso3: "GNQ",
            country_iso2: "GQ",
            name_fr: "Guinée équatoriale",
            region_level: "region",
            region_label_fr: "Province",
            phone_prefix: "+240",
            is_fcfa: true,
            fcfa_zone: Some("XAF"),
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::guinee_equatoriale();

/// Les provinces de Guinée équatoriale
pub const REGIONS: &[(&str, &str)] = &[
    ("GQ-ANN", "Annobón"),
    ("GQ-BIO", "Bioko Norte"),
    ("GQ-BIO2", "Bioko Sur"),
    ("GQ-CEN", "Centro Sur"),
    ("GQ-KIE", "Kié-Ntem"),
    ("GQ-LIT", "Litoral"),
    ("GQ-WEL", "Wele-Nzas"),
];

/// Villes par province — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("GQ-ANN", "GQ-ANN-SAN", "San Antonio de Palea"),
    ("GQ-BIO", "GQ-BIO-MAL", "Malabo"),
    ("GQ-BIO", "GQ-BIO-LUB", "Luba"),
    ("GQ-BIO2", "GQ-BIO2-REB", "Rebola"),
    ("GQ-CEN", "GQ-CEN-MON", "Mongomo"),
    ("GQ-CEN", "GQ-CEN-NIE", "Niefang"),
    ("GQ-CEN", "GQ-CEN-COM", "Concepción"),
    ("GQ-KIE", "GQ-KIE-EBE", "Ebebiyín"),
    ("GQ-KIE", "GQ-KIE-MON", "Mongomo"),
    ("GQ-KIE", "GQ-KIE-NCU", "Ncubeney"),
    ("GQ-LIT", "GQ-LIT-BAT", "Bata"),
    ("GQ-LIT", "GQ-LIT-CUE", "Cuevite"),
    ("GQ-WEL", "GQ-WEL-MBA", "Mbini"),
    ("GQ-WEL", "GQ-WEL-NKU", "Nkué"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
