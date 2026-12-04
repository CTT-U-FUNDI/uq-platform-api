// src/geo_lock/egypte.rs — Données Égypte
// 27 gouvernorats + villes.
// Indicatif +20, Livre égyptienne (EGP) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : capmas.gov.eg / governorates).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn egypte() -> Self {
        Self {
            country_iso3: "EGY",
            country_iso2: "EG",
            name_fr: "Égypte",
            region_level: "region",
            region_label_fr: "Gouvernorat",
            phone_prefix: "+20",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::egypte();

/// Les 27 gouvernorats d'Égypte
pub const REGIONS: &[(&str, &str)] = &[
    ("EG-CAI", "Le Caire"),
    ("EG-GIZ", "Gizeh"),
    ("EG-ALE", "Alexandrie"),
    ("EG-QAL", "Qalyubia"),
    ("EG-SHA", "Sharqia"),
    ("EG-DAK", "Dakahlia"),
    ("EG-GHA", "Gharbia"),
    ("EG-MON", "Monufia"),
    ("EG-BEH", "Beheira"),
    ("EG-KAF", "Kafr el-Cheikh"),
    ("EG-DAM", "Damiette"),
    ("EG-PSA", "Port-Saïd"),
    ("EG-ISM", "Ismaïlia"),
    ("EG-SUE", "Suez"),
    ("EG-FAY", "Fayyum"),
    ("EG-BEN", "Beni Soueif"),
    ("EG-MIN", "Minya"),
    ("EG-ASS", "Assiout"),
    ("EG-SOH", "Sohag"),
    ("EG-QEN", "Qena"),
    ("EG-LOU", "Louxor"),
    ("EG-ASW", "Assouan"),
    ("EG-RED", "Rouge"),
    ("EG-NSI", "Nord-Sinaï"),
    ("EG-SSI", "Sud-Sinaï"),
    ("EG-MAT", "Matrouh"),
    ("EG-NVA", "Nouvelle-Vallée"),
];

/// Villes par gouvernorat — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("EG-CAI", "EG-CAI-CAI", "Le Caire"),
    ("EG-CAI", "EG-CAI-HEL", "Héliopolis"),
    ("EG-CAI", "EG-CAI-MAADI", "Maadi"),
    ("EG-GIZ", "EG-GIZ-GIZ", "Gizeh"),
    ("EG-GIZ", "EG-GIZ-6OC", "6 Octobre"),
    ("EG-ALE", "EG-ALE-ALE", "Alexandrie"),
    ("EG-ALE", "EG-ALE-BORG", "Borg El Arab"),
    ("EG-QAL", "EG-QAL-QAL", "Qalyubia"),
    ("EG-QAL", "EG-QAL-SHA", "Shubra El Kheima"),
    ("EG-SHA", "EG-SHA-SHA", "Zagazig"),
    ("EG-SHA", "EG-SHA-BEL", "Belbeis"),
    ("EG-DAK", "EG-DAK-MAN", "Mansoura"),
    ("EG-DAK", "EG-DAK-DEK", "Dekernes"),
    ("EG-GHA", "EG-GHA-TAN", "Tanta"),
    ("EG-GHA", "EG-GHA-MAH", "Mahalla"),
    ("EG-MON", "EG-MON-MON", "Shibin El Kom"),
    ("EG-MON", "EG-MON-MEN", "Menouf"),
    ("EG-BEH", "EG-BEH-DAM", "Damanhour"),
    ("EG-BEH", "EG-BEH-ROU", "Rosetta"),
    ("EG-KAF", "EG-KAF-KAF", "Kafr el-Sheikh"),
    ("EG-KAF", "EG-KAF-BEA", "Beheira"),
    ("EG-DAM", "EG-DAM-DAM", "Damiette"),
    ("EG-DAM", "EG-DAM-RAI", "Ras El Bar"),
    ("EG-PSA", "EG-PSA-PSA", "Port-Saïd"),
    ("EG-PSA", "EG-PSA-POF", "Port Fouad"),
    ("EG-ISM", "EG-ISM-ISM", "Ismaïlia"),
    ("EG-ISM", "EG-ISM-FAY", "Fayed"),
    ("EG-SUE", "EG-SUE-SUE", "Suez"),
    ("EG-SUE", "EG-SUE-ARE", "Arish"),
    ("EG-FAY", "EG-FAY-FAY", "Fayyum"),
    ("EG-FAY", "EG-FAY-TUT", "Tutha"),
    ("EG-BEN", "EG-BEN-BEN", "Beni Soueif"),
    ("EG-BEN", "EG-BEN-NAS", "Nasser"),
    ("EG-MIN", "EG-MIN-MIN", "Minya"),
    ("EG-MIN", "EG-MIN-MAL", "Mallawi"),
    ("EG-ASS", "EG-ASS-ASS", "Assiout"),
    ("EG-ASS", "EG-ASS-LUX", "Luxor"),
    ("EG-SOH", "EG-SOH-SOH", "Sohag"),
    ("EG-SOH", "EG-SOH-AKH", "Akhmim"),
    ("EG-QEN", "EG-QEN-QEN", "Qena"),
    ("EG-QEN", "EG-QEN-LUX", "Louxor"),
    ("EG-LOU", "EG-LOU-LOU", "Louxor"),
    ("EG-LOU", "EG-LOU-ASW", "Assouan"),
    ("EG-ASW", "EG-ASW-ASW", "Assouan"),
    ("EG-ASW", "EG-ASW-EDF", "Edfou"),
    ("EG-RED", "EG-RED-HUR", "Hurghada"),
    ("EG-RED", "EG-RED-SAF", "Safaga"),
    ("EG-NSI", "EG-NSI-EL", "El Arich"),
    ("EG-NSI", "EG-NSI-RAS", "Ras Sedr"),
    ("EG-SSI", "EG-SSI-SHN", "Sharm el-Sheikh"),
    ("EG-SSI", "EG-SSI-DAH", "Dahab"),
    ("EG-MAT", "EG-MAT-MAT", "Marsa Matruh"),
    ("EG-MAT", "EG-MAT-SAW", "Salloum"),
    ("EG-NVA", "EG-NVA-NVA", "Nouvelle-Vallée"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
