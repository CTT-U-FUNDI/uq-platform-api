// src/geo_lock/ouganda.rs — Données Ouganda
// 14 regions traditionnelles + villes principales.
// Indicatif +256, Shilling ougandais (UGX) — pas de zone FCFA.
// TODO : affiner avec les districts officiels (135 districts,
// source : ubos.org / mla.go.ug).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn ouganda() -> Self {
        Self {
            country_iso3: "UGA",
            country_iso2: "UG",
            name_fr: "Ouganda",
            region_level: "region",
            region_label_fr: "Region",
            phone_prefix: "+256",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::ouganda();

/// Regions traditionnelles de l'Ouganda (UBOS)
pub const REGIONS: &[(&str, &str)] = &[
    ("UG-ACH", "Acholi"),
    ("UG-ANK", "Ankole"),
    ("UG-BUG", "Buganda"),
    ("UG-BUK", "Bukedi"),
    ("UG-BUN", "Bunyoro"),
    ("UG-BUS", "Busoga"),
    ("UG-ELG", "Elgon"),
    ("UG-KIG", "Kigezi"),
    ("UG-KAR", "Karamojong"),
    ("UG-LAN", "Lango"),
    ("UG-NIL", "Nile"),
    ("UG-TES", "Teso"),
    ("UG-TOO", "Tooro"),
    ("UG-WNI", "West Nile"),
];

/// Villes principales par region — chef-lieu + grandes villes.
/// TODO : completer avec les districts officiels.
pub const CITIES: &[(&str, &str, &str)] = &[
    // ===== ACHOLI =====
    ("UG-ACH", "UG-ACH-GUL", "Gulu"),
    ("UG-ACH", "UG-ACH-LAM", "Lamwo"),
    ("UG-ACH", "UG-ACH-KIT", "Kitgum"),
    ("UG-ACH", "UG-ACH-PAC", "Pader"),

    // ===== ANKOLE =====
    ("UG-ANK", "UG-ANK-MBA", "Mbarara"),
    ("UG-ANK", "UG-ANK-BUS", "Bushenyi"),
    ("UG-ANK", "UG-ANK-RUK", "Rukungiri"),
    ("UG-ANK", "UG-ANK-NTU", "Ntungamo"),

    // ===== BUGANDA =====
    ("UG-BUG", "UG-BUG-KAM", "Kampala"),
    ("UG-BUG", "UG-BUG-ENT", "Entebbe"),
    ("UG-BUG", "UG-BUG-MUK", "Mukono"),
    ("UG-BUG", "UG-BUG-MAS", "Masaka"),
    ("UG-BUG", "UG-BUG-WAK", "Wakiso"),
    ("UG-BUG", "UG-BUG-MPG", "Mpigi"),
    ("UG-BUG", "UG-BUG-LUW", "Luwero"),
    ("UG-BUG", "UG-BUG-MIT", "Mityana"),
    ("UG-BUG", "UG-BUG-KIB", "Kiboga"),
    ("UG-BUG", "UG-BUG-KYE", "Kyankwanzi"),
    ("UG-BUG", "UG-BUG-RAK", "Rakai"),
    ("UG-BUG", "UG-BUG-KAL", "Kalangala"),
    ("UG-BUG", "UG-BUG-LWI", "Lwengo"),

    // ===== BUKEDI =====
    ("UG-BUK", "UG-BUK-SIR", "Sironko"),
    ("UG-BUK", "UG-BUK-KAP", "Kapchorwa"),
    ("UG-BUK", "UG-BUK-NAK", "Nakapiripirit"),
    ("UG-BUK", "UG-BUK-KOT", "Kotido"),
    ("UG-BUK", "UG-BUK-ABU", "Abim"),
    ("UG-BUK", "UG-BUK-NAK2", "Nabilatuk"),

    // ===== BUNYORO =====
    ("UG-BUN", "UG-BUN-HOI", "Hoima"),
    ("UG-BUN", "UG-BUN-KAB", "Kabarole"),
    ("UG-BUN", "UG-BUN-FOR", "Fort Portal"),
    ("UG-BUN", "UG-BUN-KIB2", "Kibale"),
    ("UG-BUN", "UG-BUN-KYE", "Kyegegwa"),
    ("UG-BUN", "UG-BUN-KYO", "Kyotera"),
    ("UG-BUN", "UG-BUN-IBU", "Ibanda"),

    // ===== BUSOGA =====
    ("UG-BUS", "UG-BUS-JIN", "Jinja"),
    ("UG-BUS", "UG-BUS-KAM", "Kamuli"),
    ("UG-BUS", "UG-BUS-BUY", "Buyende"),
    ("UG-BUS", "UG-BUS-IGG", "Iganga"),
    ("UG-BUS", "UG-BUS-MAY", "Mayuge"),
    ("UG-BUS", "UG-BUS-NAM", "Namayingo"),
    ("UG-BUS", "UG-BUS-NAM2", "Namisindwa"),
    ("UG-BUS", "UG-BUS-NAM3", "Namutumba"),

    // ===== ELGON =====
    ("UG-ELG", "UG-ELG-MBA", "Mbale"),
    ("UG-ELG", "UG-ELG-SOR", "Soroti"),
    ("UG-ELG", "UG-ELG-KUM", "Kumi"),
    ("UG-ELG", "UG-ELG-KAT", "Katakwi"),
    ("UG-ELG", "UG-ELG-AMI", "Amuria"),
    ("UG-ELG", "UG-ELG-PAL", "Pallisa"),
    ("UG-ELG", "UG-ELG-BUD", "Budaka"),
    ("UG-ELG", "UG-ELG-BUD2", "Budyego"),
    ("UG-ELG", "UG-ELG-BUD3", "Bududa"),
    ("UG-ELG", "UG-ELG-BUD4", "Bugiri"),
    ("UG-ELG", "UG-ELG-TER2", "Tirinyi"),

    // ===== KIGEZI =====
    ("UG-KIG", "UG-KIG-KAB", "Kabale"),
    ("UG-KIG", "UG-KIG-KIS", "Kisoro"),
    ("UG-KIG", "UG-KIG-KAN", "Kanungu"),
    ("UG-KIG", "UG-KIG-RUK", "Rukungiri"),

    // ===== KARAMOJONG =====
    ("UG-KAR", "UG-KAR-MOR", "Moroto"),
    ("UG-KAR", "UG-KAR-KOT", "Kotido"),
    ("UG-KAR", "UG-KAR-ABU", "Abim"),
    ("UG-KAR", "UG-KAR-NAK", "Nakapiripirit"),

    // ===== LANGO =====
    ("UG-LAN", "UG-LAN-LIR", "Lira"),
    ("UG-LAN", "UG-LAN-APO", "Apac"),
    ("UG-LAN", "UG-LAN-OYA", "Oyam"),
    ("UG-LAN", "UG-LAN-AGW", "Agago"),
    ("UG-LAN", "UG-LAN-NWO", "Nwoya"),
    ("UG-LAN", "UG-LAN-ALI", "Alito"),
    ("UG-LAN", "UG-LAN-OTU", "Otuke"),
    ("UG-LAN", "UG-LAN-KAB2", "Kaberamaido"),

    // ===== NILE =====
    ("UG-NIL", "UG-NIL-ARU", "Arua"),
    ("UG-NIL", "UG-NIL-ADJ", "Adjumani"),
    ("UG-NIL", "UG-NIL-PAK", "Pakwach"),
    ("UG-NIL", "UG-NIL-KOB", "Koboko"),
    ("UG-NIL", "UG-NIL-MOY", "Moyo"),
    ("UG-NIL", "UG-NIL-YUM", "Yumbe"),
    ("UG-NIL", "UG-NIL-OBW", "Obongi"),

    // ===== TESO =====
    ("UG-TES", "UG-TES-SOR", "Soroti"),
    ("UG-TES", "UG-TES-AMI", "Amuria"),
    ("UG-TES", "UG-TES-KAT", "Katakwi"),
    ("UG-TES", "UG-TES-KUM", "Kumi"),
    ("UG-TES", "UG-TES-PAL", "Pallisa"),
    ("UG-TES", "UG-TES-BUD", "Budaka"),
    ("UG-TES", "UG-TES-BUD2", "Budyego"),
    ("UG-TES", "UG-TES-BUD3", "Bududa"),
    ("UG-TES", "UG-TES-BUG", "Bugiri"),
    ("UG-TES", "UG-TES-TIR", "Tirinyi"),

    // ===== TOORO =====
    ("UG-TOO", "UG-TOO-KAB", "Kabarole"),
    ("UG-TOO", "UG-TOO-FOR", "Fort Portal"),
    ("UG-TOO", "UG-TOO-KIB", "Kibale"),
    ("UG-TOO", "UG-TOO-KYE", "Kyegegwa"),
    ("UG-TOO", "UG-TOO-KYO", "Kyotera"),
    ("UG-TOO", "UG-TOO-IBU", "Ibanda"),

    // ===== WEST NILE =====
    ("UG-WNI", "UG-WNI-ARU", "Arua"),
    ("UG-WNI", "UG-WNI-ADJ", "Adjumani"),
    ("UG-WNI", "UG-WNI-PAK", "Pakwach"),
    ("UG-WNI", "UG-WNI-KOB", "Koboko"),
    ("UG-WNI", "UG-WNI-MOY", "Moyo"),
    ("UG-WNI", "UG-WNI-YUM", "Yumbe"),
    ("UG-WNI", "UG-WNI-OBW", "Obongi"),
    ("UG-WNI", "UG-WNI-ALI", "Alito"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
