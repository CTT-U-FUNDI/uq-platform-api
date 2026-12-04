// src/geo_lock/cote_ivoire.rs — Données Côte d'Ivoire
// 14 districts + villes.
// Indicatif +225, Franc CFA BCEAO (XOF) — zone UEMOA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : ins.ci / rgph.ci).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn cote_ivoire() -> Self {
        Self {
            country_iso3: "CIV",
            country_iso2: "CI",
            name_fr: "Côte d'Ivoire",
            region_level: "region",
            region_label_fr: "District",
            phone_prefix: "+225",
            is_fcfa: true,
            fcfa_zone: Some("XOF"),
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::cote_ivoire();

/// Les 14 districts de la Côte d'Ivoire
pub const REGIONS: &[(&str, &str)] = &[
    ("CI-ABI", "Abidjan"),
    ("CI-YAM", "Yamoussoukro"),
    ("CI-BAS", "Bas-Sassandra"),
    ("CI-COM", "Comoé"),
    ("CI-DEN", "Denguélé"),
    ("CI-GOH", "Goh-Djiboua"),
    ("CI-LAC", "Lacs"),
    ("CI-LAG", "Lagunes"),
    ("CI-MON", "Montagnes"),
    ("CI-SMA", "Sassandra-Marahoué"),
    ("CI-SAV", "Savanes"),
    ("CI-VAB", "Vallée du Bandama"),
    ("CI-WOR", "Woroba"),
    ("CI-ZAN", "Zanzan"),
];

/// Villes par district — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("CI-ABI", "CI-ABI-ABI", "Abidjan"),
    ("CI-ABI", "CI-ABI-BIN", "Bingerville"),
    ("CI-ABI", "CI-ABI-GRA", "Grand-Bassam"),
    ("CI-YAM", "CI-YAM-YAM", "Yamoussoukro"),
    ("CI-LAG", "CI-LAG-DIV", "Divo"),
    ("CI-LAG", "CI-LAG-ALI", "Alépé"),
    ("CI-GOH", "CI-GOH-GAG", "Gagnoa"),
    ("CI-GOH", "CI-GOH-DAB", "Dabou"),
    ("CI-SMA", "CI-SMA-DAL", "Daloa"),
    ("CI-SMA", "CI-SMA-VAV", "Vavoua"),
    ("CI-SMA", "CI-SMA-OUE", "Oumé"),
    ("CI-WOR", "CI-WOR-MAN", "Man"),
    ("CI-WOR", "CI-WOR-DUE", "Duekoué"),
    ("CI-WOR", "CI-WOR-BAN", "Bangolo"),
    ("CI-MON", "CI-MON-TOU", "Touba"),
    ("CI-MON", "CI-MON-DAN", "Danané"),
    ("CI-COM", "CI-COM-BOU", "Bouaké"),
    ("CI-COM", "CI-COM-BEA", "Béoumi"),
    ("CI-SAV", "CI-SAV-KOR", "Korhogo"),
    ("CI-SAV", "CI-SAV-FER", "Ferkessédougou"),
    ("CI-SAV", "CI-SAV-TIE", "Tiéba"),
    ("CI-ZAN", "CI-ZAN-BON", "Bondoukou"),
    ("CI-ZAN", "CI-ZAN-BOU", "Bouna"),
    ("CI-VAB", "CI-VAB-ABE", "Abengourou"),
    ("CI-VAB", "CI-VAB-DIM", "Dimbokro"),
    ("CI-VAB", "CI-VAB-KAT", "Katiola"),
    ("CI-LAC", "CI-LAC-DID", "Didiévi"),
    ("CI-LAC", "CI-LAC-TIO", "Tiassalé"),
    ("CI-DEN", "CI-DEN-ODI", "Odienné"),
    ("CI-DEN", "CI-DEN-TOU", "Toulepleu"),
    ("CI-BAS", "CI-BAS-SAN", "San-Pédro"),
    ("CI-BAS", "CI-BAS-SAS", "Sassandra"),
    ("CI-BAS", "CI-BAS-TAB", "Tabou"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
