// src/geo_lock/rwanda.rs — Données Rwanda
// Districts (2e niveau admin, utilises comme regions geo) + villes.
// Indicatif +250, Franc rwandais (RWF) — pas de zone FCFA.
// TODO : completer la liste officielle des 30 districts + villes/secteurs
// (source : NISR / gov.rw).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn rwanda() -> Self {
        Self {
            country_iso3: "RWA",
            country_iso2: "RW",
            name_fr: "Rwanda",
            region_level: "region",
            region_label_fr: "District",
            phone_prefix: "+250",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::rwanda();

/// Districts du Rwanda — chef-lieux en premier pour chaque bloc.
/// TODO : verifier la liste officielle complete (30 districts).
pub const REGIONS: &[(&str, &str)] = &[
    ("RW-GAS", "Gasabo"),
    ("RW-KIC", "Kicukiro"),
    ("RW-NYAR", "Nyarugenge"),
    ("RW-BUG", "Bugesera"),
    ("RW-BUR", "Burera"),
    ("RW-GIS", "Gisagara"),
    ("RW-HUY", "Huye"),
    ("RW-KAM", "Kamonyi"),
    ("RW-KAR", "Karongi"),
    ("RW-KIR", "Kirehe"),
    ("RW-MUH", "Muhanga"),
    ("RW-MUS", "Musanze"),
    ("RW-NGO", "Ngoma"),
    ("RW-NGOR", "Ngororero"),
    ("RW-NYAB", "Nyabihu"),
    ("RW-NYAG", "Nyagatare"),
    ("RW-NYAM", "Nyamagabe"),
    ("RW-NYAS", "Nyamasheke"),
    ("RW-NYAN", "Nyanza"),
    ("RW-NYAGR", "Nyaruguru"),
    ("RW-RUB", "Rubavu"),
    ("RW-RUH", "Ruhango"),
    ("RW-RUL", "Rulindo"),
    ("RW-RUS", "Rusizi"),
    ("RW-RUT", "Rutsiro"),
    ("RW-RWA", "Rwamagana"),
    ("RW-KAY", "Kayonza"),
];

/// Villes par district — chef-lieu + villes principales.
/// TODO : completer avec les villes/secteurs officiels.
pub const CITIES: &[(&str, &str, &str)] = &[
    // ===== KIGALI (3 districts) =====
    ("RW-GAS", "RW-GAS-KGL", "Kigali"),
    ("RW-GAS", "RW-GAS-KIM", "Kimironko"),
    ("RW-KIC", "RW-KIC-KGL", "Kigali"),
    ("RW-NYAR", "RW-NYAR-KGL", "Kigali"),
    ("RW-NYAR", "RW-NYAR-NYR", "Nyamirambo"),

    // ===== BUGESERA =====
    ("RW-BUG", "RW-BUG-BUG", "Bugesera"),
    ("RW-BUG", "RW-BUG-MAY", "Mayange"),

    // ===== BURERA =====
    ("RW-BUR", "RW-BUR-BUR", "Burera"),
    ("RW-BUR", "RW-BUR-RUG", "Rugoyi"),

    // ===== GISAGARA =====
    ("RW-GIS", "RW-GIS-GIS", "Gisagara"),
    ("RW-GIS", "RW-GIS-KIB", "Kibungo"),

    // ===== HUYE =====
    ("RW-HUY", "RW-HUY-HUY", "Huye"),
    ("RW-HUY", "RW-HUY-NZA", "Nyanza"),

    // ===== KAMONYI =====
    ("RW-KAM", "RW-KAM-KAM", "Kamonyi"),
    ("RW-KAM", "RW-KAM-RUG", "Rugarama"),

    // ===== KARONGI =====
    ("RW-KAR", "RW-KAR-KAR", "Karongi"),
    ("RW-KAR", "RW-KAR-KAB", "Kabuye"),

    // ===== KIREHE =====
    ("RW-KIR", "RW-KIR-KIR", "Kirehe"),
    ("RW-KIR", "RW-KIR-GAT", "Gatore"),

    // ===== MUHANGA =====
    ("RW-MUH", "RW-MUH-MUH", "Muhanga"),
    ("RW-MUH", "RW-MUH-NYG", "Nyaruguru"),

    // ===== MUSANZE =====
    ("RW-MUS", "RW-MUS-MUS", "Musanze"),
    ("RW-MUS", "RW-MUS-BUR", "Burinzi"),
    ("RW-MUS", "RW-MUS-RWG", "Rwesero"),

    // ===== NGOMA =====
    ("RW-NGO", "RW-NGO-NGO", "Ngoma"),
    ("RW-NGO", "RW-NGO-GIS", "Gisenyi"),

    // ===== NGORORERO =====
    ("RW-NGOR", "RW-NGOR-NGOR", "Ngororero"),
    ("RW-NGOR", "RW-NGOR-RUB", "Rubavu"),

    // ===== NYABIHI =====
    ("RW-NYAB", "RW-NYAB-NYAB", "Nyabihu"),
    ("RW-NYAB", "RW-NYAB-GAT", "Gatunda"),

    // ===== NYAGATARE =====
    ("RW-NYAG", "RW-NYAG-NYAG", "Nyagatare"),
    ("RW-NYAG", "RW-NYAG-KIR", "Kiramuruzi"),

    // ===== NYAMAGABE =====
    ("RW-NYAM", "RW-NYAM-NYAM", "Nyamagabe"),
    ("RW-NYAM", "RW-NYAM-NYAN", "Nyanza"),

    // ===== NYAMASHEKE =====
    ("RW-NYAS", "RW-NYAS-NYAS", "Nyamasheke"),
    ("RW-NYAS", "RW-NYAS-CYA", "Cyangugu"),

    // ===== NYANZA =====
    ("RW-NYAN", "RW-NYAN-NYAN", "Nyanza"),
    ("RW-NYAN", "RW-NYAN-NYAR", "Nyaruguru"),

    // ===== NYARUGURU =====
    ("RW-NYAGR", "RW-NYAGR-NYAGR", "Nyaruguru"),
    ("RW-NYAGR", "RW-NYAGR-NYAS", "Nyabihu"),

    // ===== RUBAVU =====
    ("RW-RUB", "RW-RUB-RUB", "Rubavu"),
    ("RW-RUB", "RW-RUB-GIS", "Gisenyi"),

    // ===== RUHANGO =====
    ("RW-RUH", "RW-RUH-RUH", "Ruhango"),
    ("RW-RUH", "RW-RUH-NY", "Nyamagabe"),

    // ===== RULINDO =====
    ("RW-RUL", "RW-RUL-RUL", "Rulindo"),
    ("RW-RUL", "RW-RUL-BYA", "Byumba"),

    // ===== RUSIZI =====
    ("RW-RUS", "RW-RUS-RUS", "Rusizi"),
    ("RW-RUS", "RW-RUS-CYA", "Cyangugu"),

    // ===== RUTSIRO =====
    ("RW-RUT", "RW-RUT-RUT", "Rutsiro"),
    ("RW-RUT", "RW-RUT-NGOR", "Ngororero"),

    // ===== RWAMAGANA =====
    ("RW-RWA", "RW-RWA-RWA", "Rwamagana"),
    ("RW-RWA", "RW-RWA-FW", "Fwabayabo"),

    // ===== KAYONZA =====
    ("RW-KAY", "RW-KAY-KAY", "Kayonza"),
    ("RW-KAY", "RW-KAY-MUK", "Mukamira"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
