// src/geo_lock/ethiopie.rs — Données Éthiopie
// 12 régions + villes.
// Indicatif +251, Birr (ETB) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : csa.gov.et / regions).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn ethiopie() -> Self {
        Self {
            country_iso3: "ETH",
            country_iso2: "ET",
            name_fr: "Éthiopie",
            region_level: "region",
            region_label_fr: "Région",
            phone_prefix: "+251",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::ethiopie();

/// Les 12 régions majeures de l'Éthiopie
/// (+ Addis-Abeba et Dire Dawa, villes autonomes — TODO : a ajouter)
pub const REGIONS: &[(&str, &str)] = &[
    ("ET-AFA", "Afar"),
    ("ET-AMI", "Amhara"),
    ("ET-BEN", "Benishangul-Gumuz"),
    ("ET-DIR", "Dire Dawa"),
    ("ET-GAM", "Gambela"),
    ("ET-HAR", "Harari"),
    ("ET-ORI", "Oromia"),
    ("ET-SNN", "SNNPR"),
    ("ET-SOM", "Somali"),
    ("ET-SID", "Sidama"),
    ("ET-SOU", "Sud-Ouest"),
    ("ET-TIG", "Tigré"),
];

/// Villes par région — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("ET-ORI", "ET-ORI-ADD", "Addis-Abeba"),
    ("ET-ORI", "ET-ORI-BIS", "Bishoftu"),
    ("ET-ORI", "ET-ORI-NAZ", "Nazret"),
    ("ET-ORI", "ET-ORI-JIM", "Jimma"),
    ("ET-AMI", "ET-AMI-BAH", "Bahir Dar"),
    ("ET-AMI", "ET-AMI-DEB", "Debre Markos"),
    ("ET-AMI", "ET-AMI-GON", "Gondar"),
    ("ET-TIG", "ET-TIG-MEK", "Mekelle"),
    ("ET-TIG", "ET-TIG-ADG", "Adigrat"),
    ("ET-SOM", "ET-SOM-JI", "Jijiga"),
    ("ET-SOM", "ET-SOM-DEG", "Degehabur"),
    ("ET-AFA", "ET-AFA-SEB", "Semera"),
    ("ET-AFA", "ET-AFA-ASAY", "Asayita"),
    ("ET-HAR", "ET-HAR-HAR", "Harar"),
    ("ET-HAR", "ET-HAR-DIR", "Dire Dawa"),
    ("ET-DIR", "ET-DIR-DIR", "Dire Dawa"),
    ("ET-GAM", "ET-GAM-GAM", "Gambela"),
    ("ET-GAM", "ET-GAM-PAO", "Pae"),
    ("ET-BEN", "ET-BEN-ASS", "Assosa"),
    ("ET-BEN", "ET-BEN-MET", "Metema"),
    ("ET-SNN", "ET-SNN-HAW", "Hawassa"),
    ("ET-SNN", "ET-SNN-SID", "Sidama"),
    ("ET-SNN", "ET-SNN-AR", "Arba Minch"),
    ("ET-SID", "ET-SID-HAW", "Hawassa"),
    ("ET-SOU", "ET-SOU-TEB", "Tepi"),
    ("ET-SOU", "ET-SOU-BEN", "Bonga"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
