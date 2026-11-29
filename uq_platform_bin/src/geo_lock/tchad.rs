// src/geo_lock/tchad.rs — Données Tchad
// 22 provinces (decoupage 2018) + villes/communes.
// Zone FCFA (XAF), indicatif +235.
// NOTE : TD-BA2 "Bahr El Gazel" et TD-BG "Barh el Gazel" etaient la meme
// province en double dans la source — TD-BG a ete fusionne dans TD-BA2.

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn tchad() -> Self {
        Self {
            country_iso3: "TCD",
            country_iso2: "TD",
            name_fr: "Tchad",
            region_level: "province",
            region_label_fr: "Province",
            phone_prefix: "+235",
            is_fcfa: true,
            fcfa_zone: Some("XAF"),
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::tchad();

/// Provinces du Tchad (decoupage de 2018)
/// Source : loi n° 2018-027 du 30 novembre 2018
pub const REGIONS: &[(&str, &str)] = &[
    ("TD-BA", "Batha"),
    ("TD-BA2", "Bahr El Gazel"),
    ("TD-BO", "Borkou"),
    ("TD-EN", "Ennedi-Est"),
    ("TD-EO", "Ennedi-Ouest"),
    ("TD-GU", "Guéra"),
    ("TD-HA", "Hadjer-Lamis"),
    ("TD-KA", "Kanem"),
    ("TD-LA", "Lac"),
    ("TD-LO", "Logone-Occidental"),
    ("TD-LR", "Logone-Oriental"),
    ("TD-MA", "Mandoul"),
    ("TD-ME", "Mayo-Kebbi-Est"),
    ("TD-MO", "Mayo-Kebbi-Ouest"),
    ("TD-MC", "Moyen-Chari"),
    ("TD-OD", "Ouaddaï"),
    ("TD-SA", "Salamat"),
    ("TD-SI", "Sila"),
    ("TD-TA", "Tandjilé"),
    ("TD-TI", "Tibesti"),
    ("TD-WA", "Wadi-Fira"),
    ("TD-ND", "N'Djamena"),
];

/// Villes et communes par province
/// (code_province, code_ville, nom_ville)
pub const CITIES: &[(&str, &str, &str)] = &[
    // ===== N'DJAMENA =====
    ("TD-ND", "TD-ND-NDJ", "N'Djamena"),
    ("TD-ND", "TD-ND-FAR", "Farcha"),
    ("TD-ND", "TD-ND-NDJ2", "N'Djamena Centre"),
    ("TD-ND", "TD-ND-MOU", "Moursal"),
    ("TD-ND", "TD-ND-CHO", "Chokoyan"),

    // ===== BATHA =====
    ("TD-BA", "TD-BA-ATI", "Ati"),
    ("TD-BA", "TD-BA-KOU", "Koumra"),
    ("TD-BA", "TD-BA-BAT", "Batha"),
    ("TD-BA", "TD-BA-DJA", "Djedaa"),
    ("TD-BA", "TD-BA-OUA", "Ouadi-Rimé"),
    ("TD-BA", "TD-BA-YAO", "Yao"),
    ("TD-BA", "TD-BA-ABO", "Abou-Deïa"),
    ("TD-BA", "TD-BA-BIR", "Birni"),
    ("TD-BA", "TD-BA-BAR", "Barh-Azoum"),

    // ===== BAHR EL GAZEL =====
    ("TD-BA2", "TD-BA2-MOU", "Moussoro"),
    ("TD-BA2", "TD-BA2-BAR", "Barh El Gazel"),
    ("TD-BA2", "TD-BA2-SAL", "Salal"),
    ("TD-BA2", "TD-BA2-DJ", "Djermaya"),
    ("TD-BA2", "TD-BA2-MOU2", "Moussoro Centre"),

    // ===== BORKOU =====
    ("TD-BO", "TD-BO-FAY", "Faya-Largeau"),
    ("TD-BO", "TD-BO-BOR", "Borkou"),
    ("TD-BO", "TD-BO-KOU", "Kouba"),
    ("TD-BO", "TD-BO-TIB", "Tibesti"),
    ("TD-BO", "TD-BO-OUA", "Ouadi-Doum"),

    // ===== ENNEDI-EST =====
    ("TD-EN", "TD-EN-BIL", "Biltine"),
    ("TD-EN", "TD-EN-AMI", "Amdjarass"),
    ("TD-EN", "TD-EN-BAH", "Bahaï"),
    ("TD-EN", "TD-EN-IBA", "Iriba"),
    ("TD-EN", "TD-EN-GUE", "Guéréda"),

    // ===== ENNEDI-OUEST =====
    ("TD-EO", "TD-EO-FAD", "Fada"),
    ("TD-EO", "TD-EO-ENN", "Ennedi"),
    ("TD-EO", "TD-EO-GOU", "Gouro"),
    ("TD-EO", "TD-EO-KAL", "Kalait"),

    // ===== GUÉRA =====
    ("TD-GU", "TD-GU-MON", "Mongo"),
    ("TD-GU", "TD-GU-BIT", "Bitkine"),
    ("TD-GU", "TD-GU-MAN", "Mangalmé"),
    ("TD-GU", "TD-GU-BAR", "Baro"),
    ("TD-GU", "TD-GU-MEL", "Melfi"),
    ("TD-GU", "TD-GU-KOU", "Koumra"),

    // ===== HADJER-LAMIS =====
    ("TD-HA", "TD-HA-MAS", "Massakory"),
    ("TD-HA", "TD-HA-NGO", "Ngouri"),
    ("TD-HA", "TD-HA-BOK", "Bokoro"),
    ("TD-HA", "TD-HA-MAN", "Mani"),
    ("TD-HA", "TD-HA-DAG", "Dagana"),
    ("TD-HA", "TD-HA-NDJ", "N'Djamena Farcha"),

    // ===== KANEM =====
    ("TD-KA", "TD-KA-MAO", "Mao"),
    ("TD-KA", "TD-KA-MON", "Mondo"),
    ("TD-KA", "TD-KA-NOK", "Nokou"),
    ("TD-KA", "TD-KA-KEK", "Kekedina"),
    ("TD-KA", "TD-KA-RIG", "Rig-Rig"),

    // ===== LAC =====
    ("TD-LA", "TD-LA-BOL", "Bol"),
    ("TD-LA", "TD-LA-BAG", "Bagasola"),
    ("TD-LA", "TD-LA-NGO", "Ngouri"),
    ("TD-LA", "TD-LA-KIN", "Kindjiria"),
    ("TD-LA", "TD-LA-LIY", "Liya"),

    // ===== LOGONE-OCCIDENTAL =====
    ("TD-LO", "TD-LO-MOU", "Moundou"),
    ("TD-LO", "TD-LO-BEB", "Bébédjia"),
    ("TD-LO", "TD-LO-BEN", "Benoye"),
    ("TD-LO", "TD-LO-DEL", "Délémbé"),
    ("TD-LO", "TD-LO-DOU", "Doudja"),
    ("TD-LO", "TD-LO-KRI", "Krim-Krim"),
    ("TD-LO", "TD-LO-LAC", "Lac Wey"),

    // ===== LOGONE-ORIENTAL =====
    ("TD-LR", "TD-LR-DOB", "Doba"),
    ("TD-LR", "TD-LR-GOR", "Goré"),
    ("TD-LR", "TD-LR-BAE", "Baïbokoum"),
    ("TD-LR", "TD-LR-LAR", "Laramanaye"),
    ("TD-LR", "TD-LR-BES", "Bessao"),
    ("TD-LR", "TD-LR-BOU", "Boum-Kebir"),

    // ===== MANDOUL =====
    ("TD-MA", "TD-MA-KOU", "Koumra"),
    ("TD-MA", "TD-MA-SAR", "Sarh"),
    ("TD-MA", "TD-MA-BED", "Bédjondo"),
    ("TD-MA", "TD-MA-BOU", "Boum-Kebir"),
    ("TD-MA", "TD-MA-MOE", "Moïssala"),
    ("TD-MA", "TD-MA-NAN", "Ndam"),
    ("TD-MA", "TD-MA-PEN", "Pendé"),

    // ===== MAYO-KEBBI-EST =====
    ("TD-ME", "TD-ME-BON", "Bongor"),
    ("TD-ME", "TD-ME-GUE", "Guélendeng"),
    ("TD-ME", "TD-ME-DJO", "Djodo Gassa"),
    ("TD-ME", "TD-ME-MAY", "Mayo-Kebbi"),
    ("TD-ME", "TD-ME-KAT", "Katoa"),

    // ===== MAYO-KEBBI-OUEST =====
    ("TD-MO", "TD-MO-PAL", "Pala"),
    ("TD-MO", "TD-MO-LER", "Léré"),
    ("TD-MO", "TD-MO-GOU", "Gounou-Gaya"),
    ("TD-MO", "TD-MO-TOR", "Torrock"),
    ("TD-MO", "TD-MO-BOU", "Boumou"),

    // ===== MOYEN-CHARI =====
    ("TD-MC", "TD-MC-SAR", "Sarh"),
    ("TD-MC", "TD-MC-KOU", "Koumra"),
    ("TD-MC", "TD-MC-BAL", "Bali"),
    ("TD-MC", "TD-MC-BOU", "Boum-Kebir"),
    ("TD-MC", "TD-MC-KOR", "Korbol"),
    ("TD-MC", "TD-MC-MAY", "Mayo"),
    ("TD-MC", "TD-MC-NIA", "Niaro"),

    // ===== OUADDAÏ =====
    ("TD-OD", "TD-OD-ABE", "Abéché"),
    ("TD-OD", "TD-OD-ADO", "Adré"),
    ("TD-OD", "TD-OD-BIL", "Biltine"),
    ("TD-OD", "TD-OD-OUA", "Ouara"),
    ("TD-OD", "TD-OD-AMI", "Amdjarass"),
    ("TD-OD", "TD-OD-BAH", "Bahaï"),
    ("TD-OD", "TD-OD-GUE", "Guéréda"),

    // ===== SALAMAT =====
    ("TD-SA", "TD-SA-AME", "Am Timan"),
    ("TD-SA", "TD-SA-ABO", "Abou-Deïa"),
    ("TD-SA", "TD-SA-BAH", "Bahr Azoum"),
    ("TD-SA", "TD-SA-HAR", "Haraze Mangueigne"),

    // ===== SILA =====
    ("TD-SI", "TD-SI-GOZ", "Goz Beïda"),
    ("TD-SI", "TD-SI-TIS", "Tissi"),
    ("TD-SI", "TD-SI-KOU", "Koukou"),
    ("TD-SI", "TD-SI-ADJ", "Adja"),
    ("TD-SI", "TD-SI-KIM", "Kimiti"),

    // ===== TANDJILÉ =====
    ("TD-TA", "TD-TA-LAI", "Laï"),
    ("TD-TA", "TD-TA-BER", "Béré"),
    ("TD-TA", "TD-TA-DON", "Donia"),
    ("TD-TA", "TD-TA-KEL", "Kelo"),
    ("TD-TA", "TD-TA-MAN", "Mangalmé"),
    ("TD-TA", "TD-TA-BOU", "Boum"),

    // ===== TIBESTI =====
    ("TD-TI", "TD-TI-BAR", "Bardaï"),
    ("TD-TI", "TD-TI-AOZ", "Aouzou"),
    ("TD-TI", "TD-TI-ZOU", "Zouar"),
    ("TD-TI", "TD-TI-TIB", "Tibesti"),

    // ===== WADI-FIRA =====
    ("TD-WA", "TD-WA-BIL", "Biltine"),
    ("TD-WA", "TD-WA-IBI", "Iriba"),
    ("TD-WA", "TD-WA-AMI", "Amdjarass"),
    ("TD-WA", "TD-WA-GUE", "Guéréda"),
    ("TD-WA", "TD-WA-KAL", "Kalait"),
    ("TD-WA", "TD-WA-BAH", "Bahaï"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
