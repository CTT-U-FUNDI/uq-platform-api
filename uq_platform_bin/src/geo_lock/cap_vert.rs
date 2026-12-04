// src/geo_lock/cap_vert.rs — Données Cap-Vert
// 10 îles (concelhos) + villes.
// Indicatif +238, Escudo cap-verdien (CVE) — pas de zone FCFA.
// TODO : completer CITIES avec les concelhos officiels
// (source : ine.cv / gov.cv).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn cap_vert() -> Self {
        Self {
            country_iso3: "CPV",
            country_iso2: "CV",
            name_fr: "Cap-Vert",
            region_level: "region",
            region_label_fr: "Île",
            phone_prefix: "+238",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::cap_vert();

/// Les 10 îles du Cap-Vert
pub const REGIONS: &[(&str, &str)] = &[
    ("CV-SAN", "Santiago"),
    ("CV-SAN2", "Santiago Norte"),
    ("CV-SAS", "Santiago Sud"),
    ("CV-SAN3", "Santo Antão"),
    ("CV-SAO", "São Vicente"),
    ("CV-SAL", "Sal"),
    ("CV-BOA", "Boa Vista"),
    ("CV-MAI", "Maio"),
    ("CV-FOG", "Fogo"),
    ("CV-BRA", "Brava"),
];

/// Villes par île — concelho + villes principales.
/// TODO : completer avec les concelhos officiels.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("CV-SAN", "CV-SAN-PRA", "Praia"),
    ("CV-SAN", "CV-SAN-ASS", "Assomada"),
    ("CV-SAN", "CV-SAN-SCR", "Santa Cruz"),
    ("CV-SAN", "CV-SAN-TAR", "Tarrafal"),
    ("CV-SAN", "CV-SAN-SAL", "Sal Rei"),
    ("CV-SAN2", "CV-SAN2-PRA", "Praia"),
    ("CV-SAN2", "CV-SAN2-CON", "Conceição"),
    ("CV-SAS", "CV-SAS-SAL", "Sal Rei"),
    ("CV-SAS", "CV-SAS-SAN", "Santa Catarina"),
    ("CV-SAS", "CV-SAS-SAM", "São Miguel"),
    ("CV-SAN3", "CV-SAN3-PORT", "Porto Novo"),
    ("CV-SAN3", "CV-SAN3-RIB", "Ribeira Grande"),
    ("CV-SAN3", "CV-SAN3-PAU", "Paul"),
    ("CV-SAN3", "CV-SAN3-RIB2", "Ribeira Brava"),
    ("CV-SAO", "CV-SAO-MIN", "Mindelo"),
    ("CV-SAO", "CV-SAO-SAO", "São Vicente"),
    ("CV-SAL", "CV-SAL-SAL", "Sal Rei"),
    ("CV-SAL", "CV-SAL-SAN", "Santa Maria"),
    ("CV-BOA", "CV-BOA-BOA", "Boa Vista"),
    ("CV-BOA", "CV-BOA-SAL", "Sal Rei"),
    ("CV-MAI", "CV-MAI-VIL", "Vila do Maio"),
    ("CV-MAI", "CV-MAI-PORT", "Porto Inglês"),
    ("CV-FOG", "CV-FOG-SAO", "São Filipe"),
    ("CV-FOG", "CV-FOG-MOS", "Mosteiros"),
    ("CV-FOG", "CV-FOG-SCR", "Santa Catarina"),
    ("CV-BRA", "CV-BRA-NOV", "Nova Sintra"),
    ("CV-BRA", "CV-BRA-SAO", "São Bartolomeu"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
