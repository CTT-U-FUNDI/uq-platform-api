// src/geo_lock/maurice.rs — Données Maurice
// Districts + Rodrigues + villes.
// Indicatif +230, Roupie mauricienne (MUR) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : govmu.org / census2021).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn maurice() -> Self {
        Self {
            country_iso3: "MUS",
            country_iso2: "MU",
            name_fr: "Maurice",
            region_level: "region",
            region_label_fr: "District",
            phone_prefix: "+230",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::maurice();

/// Les districts de Maurice (+ Rodrigues)
pub const REGIONS: &[(&str, &str)] = &[
    ("MU-BLA", "Black River"),
    ("MU-FLA", "Flacq"),
    ("MU-GRA", "Grand Port"),
    ("MU-MAU", "Moka"),
    ("MU-PAM", "Pamplemousses"),
    ("MU-PLE", "Plaines Wilhems"),
    ("MU-PLA", "Port Louis"),
    ("MU-RIV", "Rivière du Rempart"),
    ("MU-SAV", "Savanne"),
    ("MU-ROD", "Rodrigues"),
];

/// Villes par district — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("MU-PLA", "MU-PLA-POR", "Port Louis"),
    ("MU-PLA", "MU-PLA-VAC", "Vacouas"),
    ("MU-GRA", "MU-GRA-GRA", "Mahebourg"),
    ("MU-GRA", "MU-GRA-BEL", "Belle Vue"),
    ("MU-FLA", "MU-FLA-FLA", "Flacq"),
    ("MU-FLA", "MU-FLA-BEL", "Belle Mare"),
    ("MU-MAU", "MU-MAU-MAU", "Moka"),
    ("MU-MAU", "MU-MAU-CUR", "Curepipe"),
    ("MU-PAM", "MU-PAM-PAM", "Pamplemousses"),
    ("MU-PAM", "MU-PAM-TRI", "Triolet"),
    ("MU-PLE", "MU-PLE-CUR", "Curepipe"),
    ("MU-PLE", "MU-PLE-VAC", "Vacouas"),
    ("MU-BLA", "MU-BLA-BAIE", "Baie du Cap"),
    ("MU-BLA", "MU-BLA-SAV", "Savanne"),
    ("MU-RIV", "MU-RIV-RIV", "Rivière du Rempart"),
    ("MU-RIV", "MU-RIV-POR", "Port Louis"),
    ("MU-SAV", "MU-SAV-SAV", "Savanne"),
    ("MU-SAV", "MU-SAV-TRO", "Trou aux Biches"),
    ("MU-ROD", "MU-ROD-PLA", "Port Mathurin"),
    ("MU-ROD", "MU-ROD-MON", "Mont Lubin"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
