// src/geo_lock/ghana.rs — Données Ghana
// 16 régions + villes.
// Indicatif +233, Cedi (GHS) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : statsghana.gov.gh / regions).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn ghana() -> Self {
        Self {
            country_iso3: "GHA",
            country_iso2: "GH",
            name_fr: "Ghana",
            region_level: "region",
            region_label_fr: "Région",
            phone_prefix: "+233",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::ghana();

/// Les 16 régions du Ghana
pub const REGIONS: &[(&str, &str)] = &[
    ("GH-AHA", "Ahafo"),
    ("GH-ASH", "Ashanti"),
    ("GH-BON", "Bono"),
    ("GH-BNE", "Bono Est"),
    ("GH-CEN", "Central"),
    ("GH-EAS", "Eastern"),
    ("GH-GRA", "Greater Accra"),
    ("GH-NER", "North East"),
    ("GH-NOR", "Northern"),
    ("GH-OTI", "Oti"),
    ("GH-SAV", "Savannah"),
    ("GH-UEA", "Upper East"),
    ("GH-UWA", "Upper West"),
    ("GH-VOL", "Volta"),
    ("GH-WES", "Western"),
    ("GH-WEN", "Western North"),
];

/// Villes par région — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("GH-GRA", "GH-GRA-ACC", "Accra"),
    ("GH-GRA", "GH-GRA-TEM", "Tema"),
    ("GH-ASH", "GH-ASH-KUM", "Kumasi"),
    ("GH-ASH", "GH-ASH-OBU", "Obuasi"),
    ("GH-CEN", "GH-CEN-CAP", "Cape Coast"),
    ("GH-CEN", "GH-CEN-ELM", "Elmina"),
    ("GH-CEN", "GH-CEN-MFO", "Mankessim"),
    ("GH-WES", "GH-WES-TAK", "Sekondi-Takoradi"),
    ("GH-WES", "GH-WES-SEK", "Sekondi"),
    ("GH-EAS", "GH-EAS-KOF", "Koforidua"),
    ("GH-EAS", "GH-EAS-NKW", "Nkawkaw"),
    ("GH-VOL", "GH-VOL-HO", "Ho"),
    ("GH-VOL", "GH-VOL-HOH", "Hohoe"),
    ("GH-NOR", "GH-NOR-TAM", "Tamale"),
    ("GH-NOR", "GH-NOR-SAG", "Sagnarigu"),
    ("GH-NER", "GH-NER-BOL", "Bolgatanga"),
    ("GH-NER", "GH-NER-NAV", "Navrongo"),
    ("GH-SAV", "GH-SAV-DAM", "Damongo"),
    ("GH-UEA", "GH-UEA-BOL", "Bolgatanga"),
    ("GH-UEA", "GH-UEA-PIS", "Paga"),
    ("GH-UWA", "GH-UWA-WA", "Wa"),
    ("GH-UWA", "GH-UWA-JIR", "Jirapa"),
    ("GH-AHA", "GH-AHA-GO", "Goaso"),
    ("GH-BON", "GH-BON-SUN", "Sunyani"),
    ("GH-BON", "GH-BON-BEK", "Berekum"),
    ("GH-BNE", "GH-BNE-KTE", "Kintampo"),
    ("GH-OTI", "GH-OTI-NCH", "Nchumuru"),
    ("GH-WEN", "GH-WEN-SYW", "Sefwi Wiawso"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
