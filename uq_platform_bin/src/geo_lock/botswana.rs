// src/geo_lock/botswana.rs — Données Botswana
// 17 districts + villes.
// Indicatif +267, Pula (BWP) — zone rand (pas FCFA).
// TODO : completer CITIES avec les villes/communes officielles
// (source : statsbots.org.bw / districts).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn botswana() -> Self {
        Self {
            country_iso3: "BWA",
            country_iso2: "BW",
            name_fr: "Botswana",
            region_level: "region",
            region_label_fr: "District",
            phone_prefix: "+267",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::botswana();

/// Les districts de Botswana
pub const REGIONS: &[(&str, &str)] = &[
    ("BW-GAB", "Gaborone"),
    ("BW-KWE", "Kweneng"),
    ("BW-KGA", "Kgatleng"),
    ("BW-SER", "Serowe"),
    ("BW-MAH", "Mahalapye"),
    ("BW-FRA", "Francistown"),
    ("BW-CEN", "Central"),
    ("BW-KGA2", "Kgalagadi"),
    ("BW-NGA", "Ngamiland"),
    ("BW-CHO", "Chobe"),
    ("BW-OKA", "Okavango"),
    ("BW-TUT", "Tutume"),
    ("BW-NOR", "North East"),
    ("BW-BOB", "Bobirwa"),
    ("BW-SEL", "Selibe Phikwe"),
    ("BW-SOW", "Sowa Town"),
    ("BW-BAR", "Barolong"),
];

/// Villes par district — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("BW-GAB", "BW-GAB-GAB", "Gaborone"),
    ("BW-KWE", "BW-KWE-MOF", "Molepolole"),
    ("BW-KGA", "BW-KGA-MOC", "Mochudi"),
    ("BW-SER", "BW-SER-SER", "Serowe"),
    ("BW-SER", "BW-SER-PAL", "Palapye"),
    ("BW-MAH", "BW-MAH-MAH", "Mahalapye"),
    ("BW-FRA", "BW-FRA-FRA", "Francistown"),
    ("BW-CEN", "BW-CEN-PAL", "Palapye"),
    ("BW-KGA2", "BW-KGA2-GAN", "Ghanzi"),
    ("BW-KGA2", "BW-KGA2-KUD", "Kudumane"),
    ("BW-NGA", "BW-NGA-MAUN", "Maun"),
    ("BW-NGA", "BW-NGA-SAV", "Savuti"),
    ("BW-CHO", "BW-CHO-KAS", "Kasane"),
    ("BW-CHO", "BW-CHO-LIN", "Linyanti"),
    ("BW-OKA", "BW-OKA-SHM", "Shakawe"),
    ("BW-OKA", "BW-OKA-TSA", "Tsau"),
    ("BW-TUT", "BW-TUT-TUT", "Tutume"),
    ("BW-TUT", "BW-TUT-NGA", "Ngama"),
    ("BW-NOR", "BW-NOR-PLT", "Plumtree"),
    ("BW-NOR", "BW-NOR-PAN", "Pandamatenga"),
    ("BW-BOB", "BW-BOB-SIB", "Sibuyu"),
    ("BW-BOB", "BW-BOB-SEL", "Selibe Phikwe"),
    ("BW-SEL", "BW-SEL-SEL", "Selibe Phikwe"),
    ("BW-SEL", "BW-SEL-BOB", "Bobonong"),
    ("BW-SOW", "BW-SOW-SOW", "Sowa Town"),
    ("BW-BAR", "BW-BAR-TWA", "Twakane"),
    ("BW-BAR", "BW-BAR-GAB", "Gaborone"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
