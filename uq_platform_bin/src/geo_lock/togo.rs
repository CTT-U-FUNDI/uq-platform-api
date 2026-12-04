// src/geo_lock/togo.rs — Données Togo
// 5 régions + villes.
// Indicatif +228, Franc CFA BCEAO (XOF) — zone UEMOA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : agregats.statsne.tg / recensement.gouv.tg).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn togo() -> Self {
        Self {
            country_iso3: "TGO",
            country_iso2: "TG",
            name_fr: "Togo",
            region_level: "region",
            region_label_fr: "Région",
            phone_prefix: "+228",
            is_fcfa: true,
            fcfa_zone: Some("XOF"),
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::togo();

/// Les 5 régions du Togo
pub const REGIONS: &[(&str, &str)] = &[
    ("TG-MAR", "Maritime"),
    ("TG-PLA", "Plateaux"),
    ("TG-CEN", "Centrale"),
    ("TG-KAR", "Kara"),
    ("TG-SAV", "Savanes"),
];

/// Villes par région — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("TG-MAR", "TG-MAR-LOM", "Lomé"),
    ("TG-MAR", "TG-MAR-TSE", "Tsévié"),
    ("TG-MAR", "TG-MAR-ANE", "Aného"),
    ("TG-MAR", "TG-MAR-VOG", "Vogan"),
    ("TG-PLA", "TG-PLA-ATA", "Atakpamé"),
    ("TG-PLA", "TG-PLA-NOT", "Notsé"),
    ("TG-PLA", "TG-PLA-AGB", "Agbodrafo"),
    ("TG-CEN", "TG-CEN-SOK", "Sokodé"),
    ("TG-CEN", "TG-CEN-BLA", "Blitta"),
    ("TG-CEN", "TG-CEN-TCHA", "Tchamba"),
    ("TG-CEN", "TG-CEN-SOT", "Sotouboua"),
    ("TG-KAR", "TG-KAR-KAR", "Kara"),
    ("TG-KAR", "TG-KAR-BAS", "Bassar"),
    ("TG-KAR", "TG-KAR-NIA", "Niamtougou"),
    ("TG-KAR", "TG-KAR-CHA", "Chato"),
    ("TG-SAV", "TG-SAV-DAP", "Dapaong"),
    ("TG-SAV", "TG-SAV-MAN", "Mango"),
    ("TG-SAV", "TG-SAV-TAN", "Tandjouare"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
