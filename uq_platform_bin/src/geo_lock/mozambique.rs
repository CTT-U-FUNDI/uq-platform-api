// src/geo_lock/mozambique.rs — Données Mozambique
// 11 provinces + villes.
// Indicatif +258, Metical (MZN) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : ine.gov.mz / provinces).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn mozambique() -> Self {
        Self {
            country_iso3: "MOZ",
            country_iso2: "MZ",
            name_fr: "Mozambique",
            region_level: "region",
            region_label_fr: "Province",
            phone_prefix: "+258",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::mozambique();

/// Les 11 provinces du Mozambique
pub const REGIONS: &[(&str, &str)] = &[
    ("MZ-NAM", "Nampula"),
    ("MZ-CAB", "Cabo Delgado"),
    ("MZ-NIA", "Niassa"),
    ("MZ-ZAM", "Zambézie"),
    ("MZ-TET", "Tete"),
    ("MZ-MAN", "Manica"),
    ("MZ-SOF", "Sofala"),
    ("MZ-GAZ", "Gaza"),
    ("MZ-ING", "Inhambane"),
    ("MZ-MAP", "Maputo (ville)"),
    ("MZ-MAP2", "Maputo (province)"),
];

/// Villes par province — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("MZ-MAP", "MZ-MAP-MAP", "Maputo"),
    ("MZ-MAP2", "MZ-MAP2-MAP", "Maputo"),
    ("MZ-MAP2", "MZ-MAP2-MAT", "Matola"),
    ("MZ-GAZ", "MZ-GAZ-XAI", "Xai-Xai"),
    ("MZ-GAZ", "MZ-GAZ-INH", "Inhambane"),
    ("MZ-ING", "MZ-ING-INH", "Inhambane"),
    ("MZ-SOF", "MZ-SOF-BEI", "Beira"),
    ("MZ-SOF", "MZ-SOF-DON", "Dondo"),
    ("MZ-MAN", "MZ-MAN-CHI", "Chimoio"),
    ("MZ-MAN", "MZ-MAN-GUR", "Gurúè"),
    ("MZ-TET", "MZ-TET-TET", "Tete"),
    ("MZ-TET", "MZ-TET-ANG", "Angónia"),
    ("MZ-ZAM", "MZ-ZAM-QUER", "Quelimane"),
    ("MZ-ZAM", "MZ-ZAM-MOC", "Mocuba"),
    ("MZ-NAM", "MZ-NAM-NAM", "Nampula"),
    ("MZ-NAM", "MZ-NAM-NAC", "Nacala"),
    ("MZ-CAB", "MZ-CAB-PAL", "Pemba"),
    ("MZ-CAB", "MZ-CAB-MOC", "Mocímboa da Praia"),
    ("MZ-NIA", "MZ-NIA-LIC", "Lichinga"),
    ("MZ-NIA", "MZ-NIA-COC", "Cuamba"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
