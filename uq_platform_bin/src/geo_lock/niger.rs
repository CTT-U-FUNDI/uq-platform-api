// src/geo_lock/niger.rs — Données Niger
// 8 régions + villes.
// Indicatif +227, Franc CFA BCEAO (XOF) — zone UEMOA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : ins-ne / unicef.org/niger).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn niger() -> Self {
        Self {
            country_iso3: "NER",
            country_iso2: "NE",
            name_fr: "Niger",
            region_level: "region",
            region_label_fr: "Région",
            phone_prefix: "+227",
            is_fcfa: true,
            fcfa_zone: Some("XOF"),
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::niger();

/// Les 8 régions du Niger
pub const REGIONS: &[(&str, &str)] = &[
    ("NE-AGA", "Agadez"),
    ("NE-DIF", "Diffa"),
    ("NE-DOS", "Dosso"),
    ("NE-MAR", "Maradi"),
    ("NE-NIA", "Niamey"),
    ("NE-TAH", "Tahoua"),
    ("NE-TIL", "Tillabéri"),
    ("NE-ZIN", "Zinder"),
];

/// Villes par région — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("NE-NIA", "NE-NIA-NIA", "Niamey"),
    ("NE-ZIN", "NE-ZIN-ZIN", "Zinder"),
    ("NE-ZIN", "NE-ZIN-DAM", "Damagaram Takaya"),
    ("NE-ZIN", "NE-ZIN-GOUR", "Gouré"),
    ("NE-MAR", "NE-MAR-MAR", "Maradi"),
    ("NE-MAR", "NE-MAR-AGUI", "Aguié"),
    ("NE-MAR", "NE-MAR-MAY", "Mayahi"),
    ("NE-AGA", "NE-AGA-AGA", "Agadez"),
    ("NE-AGA", "NE-AGA-ARL", "Arlit"),
    ("NE-DIF", "NE-DIF-DIF", "Diffa"),
    ("NE-DIF", "NE-DIF-MAIN", "Mainé-Soroa"),
    ("NE-DOS", "NE-DOS-DOS", "Dosso"),
    ("NE-DOS", "NE-DOS-DOSA", "Dosa"),
    ("NE-TAH", "NE-TAH-TAH", "Tahoua"),
    ("NE-TAH", "NE-TAH-MAD", "Madarounfa"),
    ("NE-TIL", "NE-TIL-TIL", "Tillabéri"),
    ("NE-TIL", "NE-TIL-AYE", "Ayorou"),
    ("NE-TIL", "NE-TIL-TILL", "Tillia"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
