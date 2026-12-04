// src/geo_lock/maroc.rs — Données Maroc
// 12 régions + villes.
// Indicatif +212, Dirham marocain (MAD) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : hcp.ma / recensement.ma).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn maroc() -> Self {
        Self {
            country_iso3: "MAR",
            country_iso2: "MA",
            name_fr: "Maroc",
            region_level: "region",
            region_label_fr: "Région",
            phone_prefix: "+212",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::maroc();

/// Les 12 régions du Maroc
pub const REGIONS: &[(&str, &str)] = &[
    ("MA-TTA", "Tanger-Tétouan-Al Hoceïma"),
    ("MA-ORI", "l'Oriental"),
    ("MA-FES", "Fès-Meknès"),
    ("MA-RKS", "Rabat-Salé-Kénitra"),
    ("MA-BMK", "Béni Mellal-Khénifra"),
    ("MA-CSN", "Casablanca-Settat"),
    ("MA-MAR", "Marrakech-Safi"),
    ("MA-DTF", "Drâa-Tafilalet"),
    ("MA-SMA", "Souss-Massa"),
    ("MA-GOU", "Guelmim-Oued Noun"),
    ("MA-LAS", "Laâyoune-Sakia El Hamra"),
    ("MA-DOU", "Dakhla-Oued Ed-Dahab"),
];

/// Villes par région — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("MA-CSN", "MA-CSN-CAS", "Casablanca"),
    ("MA-CSN", "MA-CSN-MOH", "Mohammedia"),
    ("MA-CSN", "MA-CSN-SET", "Settat"),
    ("MA-CSN", "MA-CSN-JOR", "El Jadida"),
    ("MA-RKS", "MA-RKS-RAB", "Rabat"),
    ("MA-RKS", "MA-RKS-SAL", "Salé"),
    ("MA-RKS", "MA-RKS-KEN", "Kénitra"),
    ("MA-RKS", "MA-RKS-SKH", "Skhirat"),
    ("MA-FES", "MA-FES-FES", "Fès"),
    ("MA-FES", "MA-FES-MEK", "Meknès"),
    ("MA-FES", "MA-FES-IFR", "Ifrane"),
    ("MA-MAR", "MA-MAR-MAR", "Marrakech"),
    ("MA-MAR", "MA-MAR-SAF", "Safi"),
    ("MA-MAR", "MA-MAR-ESS", "Essaouira"),
    ("MA-SMA", "MA-SMA-AGA", "Agadir"),
    ("MA-SMA", "MA-SMA-TAR", "Taroudant"),
    ("MA-SMA", "MA-SMA-OUA", "Ouarzazate"),
    ("MA-DTF", "MA-DTF-ERI", "Errachidia"),
    ("MA-DTF", "MA-DTF-RIS", "Rissani"),
    ("MA-ORI", "MA-ORI-OUJ", "Oujda"),
    ("MA-ORI", "MA-ORI-NAD", "Nador"),
    ("MA-ORI", "MA-ORI-BER", "Berkane"),
    ("MA-TTA", "MA-TTA-TAN", "Tanger"),
    ("MA-TTA", "MA-TTA-TET", "Tétouan"),
    ("MA-TTA", "MA-TTA-CHE", "Chefchaouen"),
    ("MA-BMK", "MA-BMK-BEM", "Béni Mellal"),
    ("MA-BMK", "MA-BMK-KHE", "Khénifra"),
    ("MA-GOU", "MA-GOU-GUE", "Guelmim"),
    ("MA-GOU", "MA-GOU-SID", "Sidi Ifni"),
    ("MA-LAS", "MA-LAS-LAA", "Laâyoune"),
    ("MA-DOU", "MA-DOU-DAK", "Dakhla"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
