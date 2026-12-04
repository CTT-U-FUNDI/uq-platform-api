// src/geo_lock/tanzanie.rs — Données Tanzanie
// 31 régions (26 continent + 5 Zanzibar) + villes.
// Indicatif +255, Shilling tanzanien (TZS) — pas de zone FCFA.
// TODO : completer CITIES avec les districts/villes complets par région
// (source :Commission for Lands Planning / localisation.gov.tz).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn tanzanie() -> Self {
        Self {
            country_iso3: "TZA",
            country_iso2: "TZ",
            name_fr: "Tanzanie",
            region_level: "region",
            region_label_fr: "Region",
            phone_prefix: "+255",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::tanzanie();

/// Les 31 régions de Tanzanie (26 continent + 5 Zanzibar)
pub const REGIONS: &[(&str, &str)] = &[
    ("TZ-ARA", "Arusha"),
    ("TZ-DSM", "Dar es Salaam"),
    ("TZ-DOD", "Dodoma"),
    ("TZ-GEI", "Geita"),
    ("TZ-IRI", "Iringa"),
    ("TZ-KAT", "Katavi"),
    ("TZ-KAG", "Kagera"),
    ("TZ-KIG", "Kigoma"),
    ("TZ-KIL", "Kilimanjaro"),
    ("TZ-LIN", "Lindi"),
    ("TZ-MAN", "Manyara"),
    ("TZ-MAR", "Mara"),
    ("TZ-MBE", "Mbeya"),
    ("TZ-MOR", "Morogoro"),
    ("TZ-MTW", "Mtwara"),
    ("TZ-NJO", "Njombe"),
    ("TZ-PWA", "Pwani"),
    ("TZ-RUK", "Rukwa"),
    ("TZ-RUV", "Ruvuma"),
    ("TZ-SHI", "Shinyanga"),
    ("TZ-SIM", "Simiyu"),
    ("TZ-SIN", "Singida"),
    ("TZ-SON", "Songwe"),
    ("TZ-TAB", "Tabora"),
    ("TZ-TAN", "Tanga"),
    ("TZ-ZNB", "Kaskazini A"),
    ("TZ-ZNC", "Kaskazini B"),
    ("TZ-ZNS", "Kusini A"),
    ("TZ-ZNW", "Kusini B"),
    ("TZ-ZNU", "Unguja Magharibi"),
];

/// Villes par région
/// (code_region, code_ville, nom_ville) — chef-lieu + villes principales.
/// TODO : completer avec les districts urbains/ruraux complets.
pub const CITIES: &[(&str, &str, &str)] = &[
    // ===== ARUSHA =====
    ("TZ-ARA", "TZ-ARA-ARU", "Arusha"),
    ("TZ-ARA", "TZ-ARA-KAR", "Karatu"),
    ("TZ-ARA", "TZ-ARA-LON", "Longido"),
    ("TZ-ARA", "TZ-ARA-MON", "Monduli"),
    ("TZ-ARA", "TZ-ARA-NGA", "Ngorongoro"),

    // ===== DAR ES SALAAM =====
    ("TZ-DSM", "TZ-DSM-DAR", "Dar es Salaam"),
    ("TZ-DSM", "TZ-DSM-UBU", "Ubungo"),
    ("TZ-DSM", "TZ-DSM-ILA", "Ilala"),
    ("TZ-DSM", "TZ-DSM-KI", "Kinondoni"),

    // ===== DODOMA =====
    ("TZ-DOD", "TZ-DOD-DOD", "Dodoma"),
    ("TZ-DOD", "TZ-DOD-KIB", "Kibaha"),
    ("TZ-DOD", "TZ-DOD-KON", "Kondoa"),
    ("TZ-DOD", "TZ-DOD-MAN", "Manyoni"),

    // ===== GEITA =====
    ("TZ-GEI", "TZ-GEI-GEI", "Geita"),
    ("TZ-GEI", "TZ-GEI-NYA", "Nyang'hwale"),
    ("TZ-GEI", "TZ-GEI-NZE", "Nzerengereni"),

    // ===== IRINGA =====
    ("TZ-IRI", "TZ-IRI-IRI", "Iringa"),
    ("TZ-IRI", "TZ-IRI-MAF", "Mafinga"),
    ("TZ-IRI", "TZ-IRI-MUF", "Mufindi"),
    ("TZ-IRI", "TZ-IRI-KIL", "Kilolo"),

    // ===== KATAVI =====
    ("TZ-KAT", "TZ-KAT-MPA", "Mpanda"),
    ("TZ-KAT", "TZ-KAT-MFU", "Mlele"),
    ("TZ-KAT", "TZ-KAT-NKA", "Nkasi"),
    ("TZ-KAT", "TZ-KAT-TAN", "Tanganyika"),

    // ===== KAGERA =====
    ("TZ-KAG", "TZ-KAG-BUK", "Bukoba"),
    ("TZ-KAG", "TZ-KAG-BUI", "Buhigwe"),
    ("TZ-KAG", "TZ-KAG-CHA", "Chato"),
    ("TZ-KAG", "TZ-KAG-KYA", "Kyerwa"),

    // ===== KIGOMA =====
    ("TZ-KIG", "TZ-KIG-KIG", "Kigoma"),
    ("TZ-KIG", "TZ-KIG-BEN", "Bena"),
    ("TZ-KIG", "TZ-KIG-UBW", "Ubwizi"),
    ("TZ-KIG", "TZ-KIG-KAS", "Kasulu"),

    // ===== KILIMANJARO =====
    ("TZ-KIL", "TZ-KIL-MOS", "Moshi"),
    ("TZ-KIL", "TZ-KIL-HIA", "Hai"),
    ("TZ-KIL", "TZ-KIL-ROM", "Rombo"),
    ("TZ-KIL", "TZ-KIL-SIA", "Siha"),

    // ===== LINDI =====
    ("TZ-LIN", "TZ-LIN-LIN", "Lindi"),
    ("TZ-LIN", "TZ-LIN-NAN", "Nachingwea"),
    ("TZ-LIN", "TZ-LIN-RTU", "Ruatanda"),

    // ===== MANYARA =====
    ("TZ-MAN", "TZ-MAN-BAB", "Babati"),
    ("TZ-MAN", "TZ-MAN-MBU", "Mbulu"),
    ("TZ-MAN", "TZ-MAN-HAN", "Hanang"),
    ("TZ-MAN", "TZ-MAN-SIM", "Simanjiro"),

    // ===== MARA =====
    ("TZ-MAR", "TZ-MAR-MUS", "Musoma"),
    ("TZ-MAR", "TZ-MAR-BAL", "Baleo"),
    ("TZ-MAR", "TZ-MAR-BUI", "Bunda"),
    ("TZ-MAR", "TZ-MAR-RI", "Ria"),

    // ===== MBEYA =====
    ("TZ-MBE", "TZ-MBE-MBE", "Mbeya"),
    ("TZ-MBE", "TZ-MBE-CHL", "Chunya"),
    ("TZ-MBE", "TZ-MBE-KY", "Kyela"),
    ("TZ-MBE", "TZ-MBE-MBA", "Mbarali"),

    // ===== MOROGORO =====
    ("TZ-MOR", "TZ-MOR-MOR", "Morogoro"),
    ("TZ-MOR", "TZ-MOR-KIL", "Kilosa"),
    ("TZ-MOR", "TZ-MOR-MAL", "Malinyi"),
    ("TZ-MOR", "TZ-MOR-MVU", "Mvuvani"),

    // ===== MTWARA =====
    ("TZ-MTW", "TZ-MTW-MTW", "Mtwara"),
    ("TZ-MTW", "TZ-MTW-MAS", "Masasi"),
    ("TZ-MTW", "TZ-MTW-NAN", "Nanyumbu"),
    ("TZ-MTW", "TZ-MTW-TAN", "Tandahimba"),

    // ===== NJOMBE =====
    ("TZ-NJO", "TZ-NJO-NJO", "Njombe"),
    ("TZ-NJO", "TZ-NJO-LU", "Ludewa"),
    ("TZ-NJO", "TZ-NJO-MAG", "Makambako"),

    // ===== PWANI =====
    ("TZ-PWA", "TZ-PWA-KIB", "Kibaha"),
    ("TZ-PWA", "TZ-PWA-BAG", "Bagamoyo"),
    ("TZ-PWA", "TZ-PWA-CHU", "Chukwani"),
    ("TZ-PWA", "TZ-PWA-MAF", "Mafia"),

    // ===== RUKWA =====
    ("TZ-RUK", "TZ-RUK-SUM", "Sumbawanga"),
    ("TZ-RUK", "TZ-RUK-KAL", "Kalambo"),
    ("TZ-RUK", "TZ-RUK-NKA", "Nkasi"),

    // ===== RUVUMA =====
    ("TZ-RUV", "TZ-RUV-SO", "Songea"),
    ("TZ-RUV", "TZ-RUV-MBA", "Mbinga"),
    ("TZ-RUV", "TZ-RUV-NAM", "Namtumbo"),
    ("TZ-RUV", "TZ-RUV-TAN", "Tunduru"),

    // ===== SHINYANGA =====
    ("TZ-SHI", "TZ-SHI-SHA", "Shinyanga"),
    ("TZ-SHI", "TZ-SHI-KAH", "Kahama"),
    ("TZ-SHI", "TZ-SHI-KAL", "Kaliua"),

    // ===== SIMIYU =====
    ("TZ-SIM", "TZ-SIM-BAR", "Bariadi"),
    ("TZ-SIM", "TZ-SIM-BUN", "Bungi"),
    ("TZ-SIM", "TZ-SIM-ITU", "Itumbi"),

    // ===== SINGIDA =====
    ("TZ-SIN", "TZ-SIN-SIN", "Singida"),
    ("TZ-SIN", "TZ-SIN-IKU", "Ikungi"),
    ("TZ-SIN", "TZ-SIN-MANY", "Manyoni"),
    ("TZ-SIN", "TZ-SIN-MAG", "Magho"),

    // ===== SONGWE =====
    ("TZ-SON", "TZ-SON-VW", "Vwawa"),
    ("TZ-SON", "TZ-SON-TUN", "Tunduma"),
    ("TZ-SON", "TZ-SON-ILE", "Ileje"),

    // ===== TABORA =====
    ("TZ-TAB", "TZ-TAB-TAB", "Tabora"),
    ("TZ-TAB", "TZ-TAB-KAK", "Kakonko"),
    ("TZ-TAB", "TZ-TAB-IGU", "Igunga"),
    ("TZ-TAB", "TZ-TAB-NYA", "Nyahua"),

    // ===== TANGA =====
    ("TZ-TAN", "TZ-TAN-TAN", "Tanga"),
    ("TZ-TAN", "TZ-TAN-AMA", "Handeni"),
    ("TZ-TAN", "TZ-TAN-KOR", "Korogwe"),
    ("TZ-TAN", "TZ-TAN-LUS", "Lushoto"),

    // ===== ZANZIBAR (villes principales) =====
    ("TZ-ZNB", "TZ-ZNB-STO", "Stone Town"),
    ("TZ-ZNB", "TZ-ZNB-MKO", "Mkoani"),
    ("TZ-ZNC", "TZ-ZNC-WAN", "Wete"),
    ("TZ-ZNC", "TZ-ZNC-CHA", "Chake Chake"),
    ("TZ-ZNS", "TZ-ZNS-CHO", "Chaani"),
    ("TZ-ZNS", "TZ-ZNS-UCJ", "Ucjorgo"),
    ("TZ-ZNW", "TZ-ZNW-KIJ", "Kijini"),
    ("TZ-ZNU", "TZ-ZNU-SDA", "Sda"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
