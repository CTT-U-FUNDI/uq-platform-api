// src/geo_lock/liberia.rs — Données Libéria
// 15 comtés + villes.
// Indicatif +231, Dollar libérien (LRD) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/districts officiels
// (source : lisgis.org / lislis.com).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn liberia() -> Self {
        Self {
            country_iso3: "LBR",
            country_iso2: "LR",
            name_fr: "Libéria",
            region_level: "region",
            region_label_fr: "Comté",
            phone_prefix: "+231",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::liberia();

/// Les 15 comtés du Libéria
pub const REGIONS: &[(&str, &str)] = &[
    ("LR-BOM", "Bomi"),
    ("LR-BON", "Bong"),
    ("LR-GBA", "Gbarpolu"),
    ("LR-GBA2", "Grand Bassa"),
    ("LR-GCM", "Grand Cape Mount"),
    ("LR-GGD", "Grand Gedeh"),
    ("LR-GKR", "Grand Kru"),
    ("LR-LOF", "Lofa"),
    ("LR-MAR", "Margibi"),
    ("LR-MAR2", "Maryland"),
    ("LR-MON", "Montserrado"),
    ("LR-NIM", "Nimba"),
    ("LR-RIV", "River Cess"),
    ("LR-RIG", "River Gee"),
    ("LR-SIN", "Sinoe"),
];

/// Villes par comté — chef-lieu + villes principales.
/// TODO : completer avec les villes/districts officiels.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("LR-MON", "LR-MON-MON", "Monrovia"),
    ("LR-MON", "LR-MON-GAR", "Gardnersville"),
    ("LR-MON", "LR-MON-NEW", "New Kru Town"),
    ("LR-MAR", "LR-MAR-KAK", "Kakata"),
    ("LR-MAR", "LR-MAR-MAR", "Marshall"),
    ("LR-GBA2", "LR-GBA2-BUC", "Buchanan"),
    ("LR-GBA2", "LR-GBA2-EDG", "Edina"),
    ("LR-GCM", "LR-GCM-ROB", "Robertsport"),
    ("LR-GCM", "LR-GCM-CAP", "Cape Mount"),
    ("LR-BOM", "LR-BOM-TUB", "Tubmanburg"),
    ("LR-BOM", "LR-BOM-BOM", "Bomi"),
    ("LR-BON", "LR-BON-GBA", "Gbarnga"),
    ("LR-BON", "LR-BON-YEK", "Yekepa"),
    ("LR-GBA", "LR-GBA-GBE", "Gbarnga"),
    ("LR-LOF", "LR-LOF-VOI", "Voinjama"),
    ("LR-LOF", "LR-LOF-FOR", "Foya"),
    ("LR-NIM", "LR-NIM-GAN", "Ganta"),
    ("LR-NIM", "LR-NIM-KAR", "Karnplay"),
    ("LR-GGD", "LR-GGD-ZWE", "Zwedru"),
    ("LR-GGD", "LR-GGD-TIA", "Tee"),
    ("LR-GKR", "LR-GKR-BAR", "Baraka"),
    ("LR-GKR", "LR-GKR-PLE", "Pleebo"),
    ("LR-MAR2", "LR-MAR2-HAR", "Harper"),
    ("LR-MAR2", "LR-MAR2-PLU", "Plu"),
    ("LR-SIN", "LR-SIN-GRE", "Greenville"),
    ("LR-SIN", "LR-SIN-HAR", "Harper"),
    ("LR-RIV", "LR-RIV-COC", "Cestos City"),
    ("LR-RIG", "LR-RIG-FIS", "Fish Town"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
