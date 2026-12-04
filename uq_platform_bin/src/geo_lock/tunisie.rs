// src/geo_lock/tunisie.rs — Données Tunisie
// 24 gouvernorats + villes.
// Indicatif +216, Dinar tunisien (TND) — pas de zone FCFA.
// TODO : completer CITIES avec les villes/communes officielles
// (source : ins.tn / rgph.tn).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn tunisie() -> Self {
        Self {
            country_iso3: "TUN",
            country_iso2: "TN",
            name_fr: "Tunisie",
            region_level: "region",
            region_label_fr: "Gouvernorat",
            phone_prefix: "+216",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::tunisie();

/// Les 24 gouvernorats de Tunisie
pub const REGIONS: &[(&str, &str)] = &[
    ("TN-TUN", "Tunis"),
    ("TN-ARI", "Ariana"),
    ("TN-BEN", "Ben Arous"),
    ("TN-MAN", "Manouba"),
    ("TN-NAB", "Nabeul"),
    ("TN-ZAG", "Zaghouan"),
    ("TN-BIZ", "Bizerte"),
    ("TN-BEJ", "Béja"),
    ("TN-JEN", "Jendouba"),
    ("TN-KEF", "Kef"),
    ("TN-SIL", "Siliana"),
    ("TN-KAI", "Kairouan"),
    ("TN-KAS", "Kasserine"),
    ("TN-SBO", "Sidi Bouzid"),
    ("TN-SOU", "Sousse"),
    ("TN-MON", "Monastir"),
    ("TN-MAH", "Mahdia"),
    ("TN-SFA", "Sfax"),
    ("TN-GAB", "Gabès"),
    ("TN-MED", "Médenine"),
    ("TN-TAT", "Tataouine"),
    ("TN-GAF", "Gafsa"),
    ("TN-TOZ", "Tozeur"),
    ("TN-KEB", "Kébili"),
];

/// Villes par gouvernorat — chef-lieu + villes principales.
/// TODO : completer avec les villes/communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("TN-TUN", "TN-TUN-TUN", "Tunis"),
    ("TN-TUN", "TN-TUN-LAC", "La Marsa"),
    ("TN-TUN", "TN-TUN-CAR", "Carthage"),
    ("TN-ARI", "TN-ARI-ARI", "Ariana"),
    ("TN-ARI", "TN-ARI-ENNA", "Ennasr"),
    ("TN-BEN", "TN-BEN-BEN", "Ben Arous"),
    ("TN-BEN", "TN-BEN-RAD", "Radès"),
    ("TN-MAN", "TN-MAN-MAN", "Manouba"),
    ("TN-MAN", "TN-MAN-DOU", "Douar Hicher"),
    ("TN-NAB", "TN-NAB-NAB", "Nabeul"),
    ("TN-NAB", "TN-NAB-HAM", "Hammamet"),
    ("TN-NAB", "TN-NAB-KEL", "Kélibia"),
    ("TN-ZAG", "TN-ZAG-ZAG", "Zaghouan"),
    ("TN-BIZ", "TN-BIZ-BIZ", "Bizerte"),
    ("TN-BIZ", "TN-BIZ-MEN", "Menzel Bourguiba"),
    ("TN-BIZ", "TN-BIZ-SEJ", "Sejenane"),
    ("TN-BEJ", "TN-BEJ-BEJ", "Béja"),
    ("TN-BEJ", "TN-BEJ-MED", "Medjez el-Bab"),
    ("TN-JEN", "TN-JEN-JEN", "Jendouba"),
    ("TN-JEN", "TN-JEN-BSA", "Bou Salem"),
    ("TN-KEF", "TN-KEF-KEF", "Kef"),
    ("TN-KEF", "TN-KEF-SAK", "Sakiet Ezzit"),
    ("TN-SIL", "TN-SIL-SIL", "Siliana"),
    ("TN-SIL", "TN-SIL-KAS", "Kasserine"),
    ("TN-KAI", "TN-KAI-KAI", "Kairouan"),
    ("TN-KAI", "TN-KAI-BOU", "Boumhal"),
    ("TN-KAS", "TN-KAS-KAS", "Kasserine"),
    ("TN-KAS", "TN-KAS-THA", "Thala"),
    ("TN-SBO", "TN-SBO-SBO", "Sidi Bouzid"),
    ("TN-SBO", "TN-SBO-MAK", "Maktar"),
    ("TN-SOU", "TN-SOU-SOU", "Sousse"),
    ("TN-SOU", "TN-SOU-HAM", "Hammam Sousse"),
    ("TN-MON", "TN-MON-MON", "Monastir"),
    ("TN-MON", "TN-MON-SAH", "Sahline"),
    ("TN-MAH", "TN-MAH-MAH", "Mahdia"),
    ("TN-MAH", "TN-MAH-CHE", "Chebba"),
    ("TN-SFA", "TN-SFA-SFA", "Sfax"),
    ("TN-SFA", "TN-SFA-SKI", "Skhira"),
    ("TN-SFA", "TN-SFA-THY", "Thyna"),
    ("TN-GAB", "TN-GAB-GAB", "Gabès"),
    ("TN-GAB", "TN-GAB-HOU", "Houmt Souk"),
    ("TN-MED", "TN-MED-MED", "Médenine"),
    ("TN-MED", "TN-MED-BEN", "Ben Guerdane"),
    ("TN-TAT", "TN-TAT-TAT", "Tataouine"),
    ("TN-TAT", "TN-TAT-GOM", "Ghomrassen"),
    ("TN-GAF", "TN-GAF-GAF", "Gafsa"),
    ("TN-GAF", "TN-GAF-ELG", "El Guettar"),
    ("TN-TOZ", "TN-TOZ-TOZ", "Tozeur"),
    ("TN-TOZ", "TN-TOZ-NFT", "Nefta"),
    ("TN-KEB", "TN-KEB-KEB", "Kébili"),
    ("TN-KEB", "TN-KEB-DUZ", "Douz"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
