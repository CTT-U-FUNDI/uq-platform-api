// src/geo_lock/angola.rs — Données Angola
// 18 provinces + villes.
// Indicatif +244, Kwanza (AOA) — pas de zone FCFA.
// TODO : completer CITIES avec les municípios oficiais
// (source : ine.gov.ao / gov.ao).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn angola() -> Self {
        Self {
            country_iso3: "AGO",
            country_iso2: "AO",
            name_fr: "Angola",
            region_level: "region",
            region_label_fr: "Province",
            phone_prefix: "+244",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::angola();

/// Les 18 provinces de l'Angola
pub const REGIONS: &[(&str, &str)] = &[
    ("AO-BGO", "Bengo"),
    ("AO-BIE", "Bié"),
    ("AO-CAB", "Cabinda"),
    ("AO-CNN", "Cunene"),
    ("AO-HUA", "Huambo"),
    ("AO-HUI", "Huíla"),
    ("AO-CNO", "Cuando"),
    ("AO-CUB", "Cuanza-Norte"),
    ("AO-CUS", "Cuanza-Sul"),
    ("AO-CNO2", "Cuando-Cubango"),
    ("AO-LNO", "Lunda-Norte"),
    ("AO-LSU", "Lunda-Sul"),
    ("AO-MAL", "Malanje"),
    ("AO-MOX", "Moxico"),
    ("AO-NAM", "Namibe"),
    ("AO-UIG", "Uíge"),
    ("AO-ZAI", "Zaire"),
    ("AO-LUA", "Luanda"),
];

/// Villes par province — chef-lieu + villes principales.
/// TODO : completer avec les municípios oficiales.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("AO-LUA", "AO-LUA-LUA", "Luanda"),
    ("AO-LUA", "AO-LUA-VIA", "Viana"),
    ("AO-LUA", "AO-LUA-VIL", "Vila Nova de Quilamba"),
    ("AO-CUB", "AO-CUB-NGO", "N'dalatando"),
    ("AO-CUB", "AO-CUB-GOL", "Golungo Alto"),
    ("AO-CUS", "AO-CUS-SUM", "Sumbe"),
    ("AO-CAB", "AO-CAB-CAB", "Cabinda"),
    ("AO-BGO", "AO-BGO-CAX", "Caxito"),
    ("AO-HUA", "AO-HUA-HUA", "Huambo"),
    ("AO-HUA", "AO-HUA-CUB", "Cubal"),
    ("AO-HUI", "AO-HUI-HUI", "Lubango"),
    ("AO-HUI", "AO-HUI-GEL", "Gambos"),
    ("AO-HUI", "AO-HUI-MAT", "Matala"),
    ("AO-NAM", "AO-NAM-MOC", "Moçâmedes"),
    ("AO-NAM", "AO-NAM-TOM", "Tômbwa"),
    ("AO-CNN", "AO-CNN-OND", "Ondjiva"),
    ("AO-CNN", "AO-CNN-XAN", "Xangongo"),
    ("AO-CNO", "AO-CNO-CCU", "Cuito Cuanavale"),
    ("AO-CNO2", "AO-CNO2-MEN", "Menongue"),
    ("AO-MOX", "AO-MOX-LUI", "Luena"),
    ("AO-MOX", "AO-MOX-ZAM", "Zambezi"),
    ("AO-MAL", "AO-MAL-MAL", "Malanje"),
    ("AO-MAL", "AO-MAL-CAC", "Cacuso"),
    ("AO-BIE", "AO-BIE-KWI", "Kuito"),
    ("AO-BIE", "AO-BIE-CAMAN", "Camacupa"),
    ("AO-UIG", "AO-UIG-UIG", "Uíge"),
    ("AO-UIG", "AO-UIG-MA", "Maquela do Zombo"),
    ("AO-ZAI", "AO-ZAI-MBO", "Mbanza-Kongo"),
    ("AO-ZAI", "AO-ZAI-SO", "Soyo"),
    ("AO-LNO", "AO-LNO-DOL", "Dundo"),
    ("AO-LNO", "AO-LNO-SAC", "Sacando"),
    ("AO-LSU", "AO-LSU-SAU", "Saurimo"),
    ("AO-LSU", "AO-LSU-DIC", "Dique"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
