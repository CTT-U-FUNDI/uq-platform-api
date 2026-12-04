// src/geo_lock/libye.rs — Données Libye
// Districts + villes.
// Indicatif +218, Dinar libyen (LYD) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : bpc.gov.ly / recensement).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn libye() -> Self {
        Self {
            country_iso3: "LBY",
            country_iso2: "LY",
            name_fr: "Libye",
            region_level: "region",
            region_label_fr: "District",
            phone_prefix: "+218",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::libye();

/// Districts de Libye
pub const REGIONS: &[(&str, &str)] = &[
    ("LY-TRI", "Tripoli"),
    ("LY-JAN", "Janzour"),
    ("LY-BEN", "Benghazi"),
    ("LY-MIS", "Misrata"),
    ("LY-BAY", "Bayda"),
    ("LY-MAR", "Marj"),
    ("LY-SAB", "Sabha"),
    ("LY-ZLI", "Zliten"),
    ("LY-SUR", "Syrte"),
    ("LY-TOB", "Tobruk"),
    ("LY-DER", "Derna"),
    ("LY-GHA", "Ghadames"),
    ("LY-NAL", "Nalut"),
    ("LY-GHA2", "Ghat"),
    ("LY-MUR", "Murzuq"),
    ("LY-UBA", "Ubari"),
    ("LY-HUN", "Hun"),
    ("LY-JUF", "Jufra"),
    ("LY-QUB", "Qubah"),
    ("LY-WAH", "Wahat"),
    ("LY-JAB", "Jabal al Akhdar"),
    ("LY-JAG", "Jabal al Gharbi"),
];

/// Villes par district — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("LY-TRI", "LY-TRI-TRI", "Tripoli"),
    ("LY-TRI", "LY-TRI-ZA", "Zawiya"),
    ("LY-TRI", "LY-TRI-TAR", "Tarhuna"),
    ("LY-JAN", "LY-JAN-JAN", "Janzour"),
    ("LY-BEN", "LY-BEN-BEN", "Benghazi"),
    ("LY-MIS", "LY-MIS-MIS", "Misrata"),
    ("LY-BAY", "LY-BAY-BAY", "Bayda"),
    ("LY-MAR", "LY-MAR-MAR", "Marj"),
    ("LY-SAB", "LY-SAB-SAB", "Sabha"),
    ("LY-ZLI", "LY-ZLI-ZLI", "Zliten"),
    ("LY-SUR", "LY-SUR-SUR", "Syrte"),
    ("LY-TOB", "LY-TOB-TOB", "Tobruk"),
    ("LY-DER", "LY-DER-DER", "Derna"),
    ("LY-GHA", "LY-GHA-GHA", "Ghadames"),
    ("LY-NAL", "LY-NAL-NAL", "Nalut"),
    ("LY-GHA2", "LY-GHA2-GHA", "Ghat"),
    ("LY-MUR", "LY-MUR-MUR", "Murzuq"),
    ("LY-UBA", "LY-UBA-UBA", "Ubari"),
    ("LY-HUN", "LY-HUN-HUN", "Hun"),
    ("LY-JUF", "LY-JUF-JUF", "Jufra"),
    ("LY-QUB", "LY-QUB-QUB", "Qubah"),
    ("LY-WAH", "LY-WAH-WAH", "Wahat"),
    ("LY-JAB", "LY-JAB-JAB", "Jabal al Akhdar"),
    ("LY-JAG", "LY-JAG-JAG", "Jabal al Gharbi"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
