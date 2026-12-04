// src/geo_lock/nigeria.rs — Données Nigeria
// 36 états + FCT + villes principales.
// Indicatif +234, Naira (NGN) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : npc.gov.ng / states).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn nigeria() -> Self {
        Self {
            country_iso3: "NGA",
            country_iso2: "NG",
            name_fr: "Nigeria",
            region_level: "region",
            region_label_fr: "État",
            phone_prefix: "+234",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::nigeria();

/// Les 36 états + FCT du Nigeria
pub const REGIONS: &[(&str, &str)] = &[
    ("NG-ABJ", "Abuja (FCT)"),
    ("NG-ABU", "Abia"),
    ("NG-ADU", "Adamawa"),
    ("NG-AKI", "Akwa Ibom"),
    ("NG-ANA", "Anambra"),
    ("NG-BAU", "Bauchi"),
    ("NG-BAY", "Bayelsa"),
    ("NG-BEN", "Benue"),
    ("NG-BOR", "Borno"),
    ("NG-CRO", "Cross River"),
    ("NG-DEU", "Delta"),
    ("NG-EBY", "Ebonyi"),
    ("NG-EDO", "Edo"),
    ("NG-EKT", "Ekiti"),
    ("NG-ENU", "Enugu"),
    ("NG-GOM", "Gombe"),
    ("NG-IMA", "Imo"),
    ("NG-JIG", "Jigawa"),
    ("NG-KAD", "Kaduna"),
    ("NG-KAN", "Kano"),
    ("NG-KAT", "Katsina"),
    ("NG-KEB", "Kebbi"),
    ("NG-KOG", "Kogi"),
    ("NG-KWA", "Kwara"),
    ("NG-LAG", "Lagos"),
    ("NG-NAS", "Nasarawa"),
    ("NG-NIG", "Niger"),
    ("NG-OGU", "Ogun"),
    ("NG-OND", "Ondo"),
    ("NG-OSU", "Osun"),
    ("NG-OYO", "Oyo"),
    ("NG-PLA", "Plateau"),
    ("NG-RIV", "Rivers"),
    ("NG-SOK", "Sokoto"),
    ("NG-TAU", "Taraba"),
    ("NG-YOB", "Yobe"),
    ("NG-ZAM", "Zamfara"),
];

/// Villes par état — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("NG-LAG", "NG-LAG-LAG", "Lagos"),
    ("NG-LAG", "NG-LAG-IKJ", "Ikeja"),
    ("NG-ABJ", "NG-ABJ-ABJ", "Abuja"),
    ("NG-KAN", "NG-KAN-KAN", "Kano"),
    ("NG-KAN", "NG-KAN-ZAR", "Zaria"),
    ("NG-OYO", "NG-OYO-OYO", "Ibadan"),
    ("NG-OYO", "NG-OYO-OGB", "Ogbomosho"),
    ("NG-BEN", "NG-BEN-MAK", "Makurdi"),
    ("NG-EDO", "NG-EDO-BEN", "Benin City"),
    ("NG-EDO", "NG-EDO-APO", "Apapa"),
    ("NG-ANA", "NG-ANA-AWA", "Awka"),
    ("NG-ANA", "NG-ANA-ONI", "Onitsha"),
    ("NG-ENU", "NG-ENU-NSU", "Nsukka"),
    ("NG-IMA", "NG-IMA-OWE", "Owerri"),
    ("NG-IMA", "NG-IMA-ABA", "Aba"),
    ("NG-ABU", "NG-ABU-UMA", "Umuahia"),
    ("NG-AKI", "NG-AKI-UYO", "Uyo"),
    ("NG-CRO", "NG-CRO-CAL", "Calabar"),
    ("NG-RIV", "NG-RIV-POR", "Port Harcourt"),
    ("NG-RIV", "NG-RIV-OMO", "Omoku"),
    ("NG-DEU", "NG-DEU-BUR", "Asaba"),
    ("NG-DEU", "NG-DEU-BUR2", "Burutu"),
    ("NG-OND", "NG-OND-AKI", "Akure"),
    ("NG-OND", "NG-OND-ORE", "Ondo"),
    ("NG-OSU", "NG-OSU-OSH", "Osogbo"),
    ("NG-OSU", "NG-OSU-IFE", "Ife"),
    ("NG-KAD", "NG-KAD-KAD", "Kaduna"),
    ("NG-KAD", "NG-KAD-ZAR", "Zaria"),
    ("NG-KAT", "NG-KAT-KAT", "Katsina"),
    ("NG-SOK", "NG-SOK-SOK", "Sokoto"),
    ("NG-KEB", "NG-KEB-ARG", "Argungu"),
    ("NG-KOG", "NG-KOG-LOK", "Lokaja"),
    ("NG-KWA", "NG-KWA-ILO", "Ilorin"),
    ("NG-PLA", "NG-PLA-JOS", "Jos"),
    ("NG-PLA", "NG-PLA-BUC", "Bukuru"),
    ("NG-NIG", "NG-NIG-MIN", "Minna"),
    ("NG-BOR", "NG-BOR-MAI", "Maiduguri"),
    ("NG-ADU", "NG-ADU-YOL", "Yola"),
    ("NG-BAU", "NG-BAU-BAU", "Bauchi"),
    ("NG-GOM", "NG-GOM-GOM", "Gombe"),
    ("NG-YOB", "NG-YOB-DAM", "Damaturu"),
    ("NG-JIG", "NG-JIG-DUT", "Dutse"),
    ("NG-ZAM", "NG-ZAM-GUS", "Gusau"),
    ("NG-TAU", "NG-TAU-JAL", "Jalingo"),
    ("NG-NAS", "NG-NAS-ASF", "Akwanga"),
    ("NG-BAY", "NG-BAY-YEN", "Yenagoa"),
    ("NG-EBY", "NG-EBY-ABA", "Abakaliki"),
    ("NG-OGU", "NG-OGU-ABE", "Abeokuta"),
    ("NG-OGU", "NG-OGU-IGE", "Ilaro"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
