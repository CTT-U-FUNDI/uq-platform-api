// src/geo_lock/benin.rs — Données Bénin
// 12 départements + villes.
// Indicatif +229, Franc CFA BCEAO (XOF) — zone UEMOA.
// TODO : completer CITIES avec les communes officielles
// (source : api.gouv.bj / instat.bj).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn benin() -> Self {
        Self {
            country_iso3: "BEN",
            country_iso2: "BJ",
            name_fr: "Bénin",
            region_level: "region",
            region_label_fr: "Département",
            phone_prefix: "+229",
            is_fcfa: true,
            fcfa_zone: Some("XOF"),
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::benin();

/// Les 12 départements du Bénin
pub const REGIONS: &[(&str, &str)] = &[
    ("BJ-ALI", "Alibori"),
    ("BJ-ATA", "Atacora"),
    ("BJ-ATL", "Atlantique"),
    ("BJ-BOR", "Borgou"),
    ("BJ-COL", "Collines"),
    ("BJ-COU", "Couffo"),
    ("BJ-DON", "Donga"),
    ("BJ-KOU", "Kouffo"),
    ("BJ-MON", "Mono"),
    ("BJ-OUE", "Ouémé"),
    ("BJ-PLA", "Plateau"),
    ("BJ-ZOU", "Zou"),
];

/// Villes par département — chef-lieu + villes principales.
/// TODO : completer avec les communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("BJ-ATL", "BJ-ATL-COT", "Cotonou"),
    ("BJ-ATL", "BJ-ATL-ABO", "Abomey-Calavi"),
    ("BJ-OUE", "BJ-OUE-POR", "Porto-Novo"),
    ("BJ-OUE", "BJ-OUE-ADO", "Adjarra"),
    ("BJ-ALI", "BJ-ALI-PAR", "Parakou"),
    ("BJ-ATA", "BJ-ATA-DJO", "Djougou"),
    ("BJ-ATA", "BJ-ATA-NAT", "Natitingou"),
    ("BJ-ZOU", "BJ-ZOU-ABO", "Abomey"),
    ("BJ-MON", "BJ-MON-OUI", "Ouidah"),
    ("BJ-MON", "BJ-MON-GLO", "Grand-Popo"),
    ("BJ-COU", "BJ-COU-LOB", "Lokossa"),
    ("BJ-COU", "BJ-COU-KET", "Ketou"),
    ("BJ-KOU", "BJ-KOU-SOT", "Savalou"),
    ("BJ-KOU", "BJ-KOU-DOG", "Dogbo"),
    ("BJ-COL", "BJ-COL-DAS", "Dassa-Zoumé"),
    ("BJ-COL", "BJ-COL-SAK", "Sakété"),
    ("BJ-BOR", "BJ-BOR-PAR", "Parakou"),
    ("BJ-BOR", "BJ-BOR-NIK", "Nikki"),
    ("BJ-BOR", "BJ-BOR-KAR", "Kandi"),
    ("BJ-DON", "BJ-DON-BAS", "Bassila"),
    ("BJ-PLA", "BJ-PLA-SAV", "Savé"),
    ("BJ-PLA", "BJ-PLA-BOH", "Bohicon"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
