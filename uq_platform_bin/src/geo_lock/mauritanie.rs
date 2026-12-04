// src/geo_lock/mauritanie.rs — Données Mauritanie
// 15 wilayas + villes.
// Indicatif +222, Ouguiya (MRU) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : ocm.mr / ins.mr).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn mauritanie() -> Self {
        Self {
            country_iso3: "MRT",
            country_iso2: "MR",
            name_fr: "Mauritanie",
            region_level: "region",
            region_label_fr: "Wilaya",
            phone_prefix: "+222",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::mauritanie();

/// Les 15 wilayas de Mauritanie
pub const REGIONS: &[(&str, &str)] = &[
    ("MR-NOU", "Nouakchott"),
    ("MR-TRZ", "Trarza"),
    ("MR-BRA", "Brakna"),
    ("MR-GOR", "Gorgol"),
    ("MR-GUI", "Guidimaka"),
    ("MR-ASS", "Assaba"),
    ("MR-TAG", "Tagant"),
    ("MR-HOD", "Hodh Ech Chargui"),
    ("MR-HOD2", "Hodh El Gharbi"),
    ("MR-ADR", "Adrar"),
    ("MR-DHN", "Dakhlet Nouadhibou"),
    ("MR-TIR", "Tiris Zemmour"),
    ("MR-INCH", "Inchiri"),
];

/// Villes par wilaya — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("MR-NOU", "MR-NOU-NOU", "Nouakchott"),
    ("MR-NOU", "MR-NOU-NOU2", "Nouakchott-Nord"),
    ("MR-TRZ", "MR-TRZ-ROS", "Rosso"),
    ("MR-TRZ", "MR-TRZ-BAG", "Bogué"),
    ("MR-BRA", "MR-BRA-KAE", "Kaédi"),
    ("MR-BRA", "MR-BRA-BOG", "Boghé"),
    ("MR-GOR", "MR-GOR-LEX", "Lexeiba"),
    ("MR-GOR", "MR-GOR-KAE", "Kaédi"),
    ("MR-GUI", "MR-GUI-SEB", "Sélibaby"),
    ("MR-ASS", "MR-ASS-KIF", "Kiffa"),
    ("MR-ASS", "MR-ASS-KRO", "Kroussal"),
    ("MR-TAG", "MR-TAG-TID", "Tidjikja"),
    ("MR-TAG", "MR-TAG-AYE", "Aoujeft"),
    ("MR-HOD", "MR-HOD-NEM", "Néma"),
    ("MR-HOD", "MR-HOD-AYO", "Aïoun el Atrouss"),
    ("MR-HOD2", "MR-HOD2-AYO", "Aïoun el Atrouss"),
    ("MR-HOD2", "MR-HOD2-TIN", "Tintane"),
    ("MR-ADR", "MR-ADR-ATAR", "Atar"),
    ("MR-ADR", "MR-ADR-CHING", "Chinguetti"),
    ("MR-DHN", "MR-DHN-NOU", "Nouadhibou"),
    ("MR-DHN", "MR-DHN-ZOU", "Zouérat"),
    ("MR-TIR", "MR-TIR-FDE", "F'Dérick"),
    ("MR-TIR", "MR-TIR-OUA", "Ouadane"),
    ("MR-INCH", "MR-INCH-AKU", "Akjoujt"),
    ("MR-INCH", "MR-INCH-NOU", "Nouakchott"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
