// src/geo_lock/namibie.rs — Données Namibie
// 14 régions + villes.
// Indicatif +264, Dollar namibien (NAD) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : nsa.org.na / regions).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn namibie() -> Self {
        Self {
            country_iso3: "NAM",
            country_iso2: "NA",
            name_fr: "Namibie",
            region_level: "region",
            region_label_fr: "Région",
            phone_prefix: "+264",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::namibie();

/// Les 14 régions de Namibie
pub const REGIONS: &[(&str, &str)] = &[
    ("NA-ERC", "Erongo"),
    ("NA-HAR", "Hardap"),
    ("NA-CAW", "Cavango"),
    ("NA-OSH", "Oshana"),
    ("NA-OHA", "Oshikoto"),
    ("NA-OMA", "Omusati"),
    ("NA-OHI", "Ohangwena"),
    ("NA-KAP", "Kunene"),
    ("NA-KAR", "Karas"),
    ("NA-HAN", "Khomas"),
    ("NA-KAV", "Kavango Est"),
    ("NA-KAO", "Kavango Ouest"),
    ("NA-OTA", "Otjozondjupa"),
    ("NA-ZAM", "Zambezi"),
];

/// Villes par région — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("NA-HAN", "NA-HAN-WIN", "Windhoek"),
    ("NA-HAN", "NA-HAN-OKA", "Okahandja"),
    ("NA-ERC", "NA-ERC-SWA", "Swakopmund"),
    ("NA-ERC", "NA-ERC-WAL", "Walvis Bay"),
    ("NA-OTA", "NA-OTA-OTJ", "Otjiwarongo"),
    ("NA-OTA", "NA-OTA-NGO", "Otavi"),
    ("NA-OSH", "NA-OSH-OND", "Ondangwa"),
    ("NA-OSH", "NA-OSH-OUT", "Oshakati"),
    ("NA-OHA", "NA-OHA-OSH", "Oshakati"),
    ("NA-OHA", "NA-OHA-GRO", "Grootfontein"),
    ("NA-OMA", "NA-OMA-OSH", "Oshakati"),
    ("NA-OHI", "NA-OHI-OND", "Ondangwa"),
    ("NA-OHI", "NA-OHI-ONI", "Oniipa"),
    ("NA-KAP", "NA-KAP-OPO", "Opuwo"),
    ("NA-KAP", "NA-KAP-ORM", "Oranjemund"),
    ("NA-KAR", "NA-KAR-KEE", "Keetmanshoop"),
    ("NA-KAR", "NA-KAR-ARI", "Aranos"),
    ("NA-HAR", "NA-HAR-MAR", "Mariental"),
    ("NA-HAR", "NA-HAR-RUI", "Rehoboth"),
    ("NA-KAV", "NA-KAV-NDJ", "Ndiyona"),
    ("NA-KAV", "NA-KAV-RUE", "Rundu"),
    ("NA-KAO", "NA-KAO-RUN", "Rundu"),
    ("NA-CAW", "NA-CAW-RUN", "Rundu"),
    ("NA-ZAM", "NA-ZAM-KAT", "Katima Mulilo"),
    ("NA-ZAM", "NA-ZAM-WI", "Winda"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
