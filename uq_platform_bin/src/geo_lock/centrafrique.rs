// src/geo_lock/centrafrique.rs — Données Centrafrique
// Préfectures + villes.
// Indicatif +236, Franc CFA BEAC (XAF) — zone CEMAC.
// TODO : completer CITIES avec les villes/communes officielles
// (source : instat.cf / dgdst.cf).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn centrafrique() -> Self {
        Self {
            country_iso3: "CAF",
            country_iso2: "CF",
            name_fr: "Centrafrique",
            region_level: "region",
            region_label_fr: "Préfecture",
            phone_prefix: "+236",
            is_fcfa: true,
            fcfa_zone: Some("XAF"),
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::centrafrique();

/// Préfectures de Centrafrique
pub const REGIONS: &[(&str, &str)] = &[
    ("CF-BAM", "Bamingui-Bangoran"),
    ("CF-BAS", "Basse-Kotto"),
    ("CF-HAU", "Haute-Kotto"),
    ("CF-LOB", "Lobaye"),
    ("CF-MAM", "Mambéré-Kadéï"),
    ("CF-MBO", "Mbomou"),
    ("CF-NAN", "Nana-Mambéré"),
    ("CF-NAM", "Namenta"),
    ("CF-OMB", "Ombella-M'Poko"),
    ("CF-OUA", "Ouaka"),
    ("CF-OUH", "Ouham"),
    ("CF-OUP", "Ouham-Pendé"),
    ("CF-SAN", "Sangha-Mbaéré"),
    ("CF-VAK", "Vakaga"),
    ("CF-HMB", "Haut-Mbomou"),
    ("CF-KEM", "Kémo"),
];

/// Villes par préfecture — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("CF-OMB", "CF-OMB-BAN", "Bangui"),
    ("CF-NAN", "CF-NAN-BER", "Berbérati"),
    ("CF-NAN", "CF-NAN-BOU", "Bouar"),
    ("CF-OUH", "CF-OUH-BOS", "Bossangoa"),
    ("CF-OUH", "CF-OUH-BOS2", "Bambari"),
    ("CF-OUH", "CF-OUH-BAM", "Bambari"),
    ("CF-LOB", "CF-LOB-BOD", "Boda"),
    ("CF-MAM", "CF-MAM-BER", "Berbérati"),
    ("CF-MAM", "CF-MAM-BOU", "Bouar"),
    ("CF-MBO", "CF-MBO-ZIM", "Zimio"),
    ("CF-MBO", "CF-MBO-BRI", "Bria"),
    ("CF-HAU", "CF-HAU-BRI", "Bria"),
    ("CF-HAU", "CF-HAU-YAL", "Yalinga"),
    ("CF-BAS", "CF-BAS-ALI", "Alindao"),
    ("CF-BAS", "CF-BAS-BRI", "Bria"),
    ("CF-BAS", "CF-BAS-KEM", "Kémo"),
    ("CF-KEM", "CF-KEM-KEM", "Kémo"),
    ("CF-OUA", "CF-OUA-BOS", "Bossangoa"),
    ("CF-OUA", "CF-OUA-BAM", "Bambari"),
    ("CF-BAM", "CF-BAM-ND", "Ndélé"),
    ("CF-BAM", "CF-BAM-BAT", "Batangafo"),
    ("CF-VAK", "CF-VAK-NDA", "N'Délé"),
    ("CF-VAK", "CF-VAK-BIA", "Birao"),
    ("CF-VAK", "CF-VAK-OUA", "Ouadda"),
    ("CF-SAN", "CF-SAN-BOD", "Boda"),
    ("CF-HMB", "CF-HMB-OUA", "Ouatia"),
    ("CF-HMB", "CF-HMB-BAN", "Bangassou"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
