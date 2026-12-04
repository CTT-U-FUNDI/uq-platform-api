// src/geo_lock/burundi.rs — Données Burundi
// 18 provinces (decoupage 2015) + communes/chef-lieux.
// Indicatif +257, Franc burundais (BIF) — pas de zone FCFA.
// TODO : completer CITIES avec les ~147 communes officielles
// (source : decret communal ITABARI / communeadmin.gov.bi).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn burundi() -> Self {
        Self {
            country_iso3: "BDI",
            country_iso2: "BI",
            name_fr: "Burundi",
            region_level: "province",
            region_label_fr: "Province",
            phone_prefix: "+257",
            is_fcfa: false,
            fcfa_zone: None,
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::burundi();

/// Les 18 provinces du Burundi (decoupage de 2015)
pub const REGIONS: &[(&str, &str)] = &[
    ("BI-BUB", "Bubanza"),
    ("BI-BMA", "Bujumbura Mairie"),
    ("BI-BRU", "Bujumbura Rural"),
    ("BI-BUR", "Bururi"),
    ("BI-CAN", "Cankuzo"),
    ("BI-CIB", "Cibitoke"),
    ("BI-GIT", "Gitega"),
    ("BI-KAR", "Karuzi"),
    ("BI-KAY", "Kayanza"),
    ("BI-KIR", "Kirundo"),
    ("BI-MAK", "Makamba"),
    ("BI-MUR", "Muramvya"),
    ("BI-MUY", "Muyinga"),
    ("BI-MWA", "Mwaro"),
    ("BI-NGO", "Ngozi"),
    ("BI-RUM", "Rumonge"),
    ("BI-RUT", "Rutana"),
    ("BI-RUY", "Ruyigi"),
];

/// Villes et communes par province
/// (code_province, code_commune, nom_commune)
/// Chef-lieu de province en premier pour chaque bloc.
pub const CITIES: &[(&str, &str, &str)] = &[
    // ===== BUBANZA =====
    ("BI-BUB", "BI-BUB-BUB", "Bubanza"),
    ("BI-BUB", "BI-BUB-GIH", "Giharu"),
    ("BI-BUB", "BI-BUB-MAR", "Marigambi"),
    ("BI-BUB", "BI-BUB-MPA", "Mpanda"),
    ("BI-BUB", "BI-BUB-MUS", "Musigati"),
    ("BI-BUB", "BI-BUB-RUG", "Rugomero"),
    ("BI-BUB", "BI-BUB-RUP", "Rupiga"),

    // ===== BUJUMBURA MAIRIE (ville de Bujumbura) =====
    ("BI-BMA", "BI-BMA-BUJ", "Bujumbura"),
    ("BI-BMA", "BI-BMA-KIN", "Kinama"),
    ("BI-BMA", "BI-BMA-KAN", "Kanyosha"),
    ("BI-BMA", "BI-BMA-MUS", "Musaga"),
    ("BI-BMA", "BI-BMA-NGA", "Ngagara"),
    ("BI-BMA", "BI-BMA-NYA", "Nyakabiga"),
    ("BI-BMA", "BI-BMA-GIS", "Gisozi"),
    ("BI-BMA", "BI-BMA-BWI", "Bwiza"),
    ("BI-BMA", "BI-BMA-BUY", "Buyenzi"),
    ("BI-BMA", "BI-BMA-ROH", "Rohero"),

    // ===== BUJUMBURA RURAL =====
    ("BI-BRU", "BI-BRU-BRU", "Bujumbura Rural"),
    ("BI-BRU", "BI-BRU-ISA", "Isare"),
    ("BI-BRU", "BI-BRU-KAB", "Kabezi"),
    ("BI-BRU", "BI-BRU-MUT", "Mutambu"),
    ("BI-BRU", "BI-BRU-RUS", "Rusoro"),
    ("BI-BRU", "BI-BRU-RUZ", "Ruziba"),
    ("BI-BRU", "BI-BRU-KAZ", "Kazeventh"),

    // ===== BURURI =====
    ("BI-BUR", "BI-BUR-BUR", "Bururi"),
    ("BI-BUR", "BI-BUR-MAB", "Mabayi"),
    ("BI-BUR", "BI-BUR-RUT", "Rutaru"),
    ("BI-BUR", "BI-BUR-SON", "Songa"),
    ("BI-BUR", "BI-BUR-VYA", "Vyanda"),

    // ===== CANKUZO =====
    ("BI-CAN", "BI-CAN-CAN", "Cankuzo"),
    ("BI-CAN", "BI-CAN-CEN", "Cendajurwe"),
    ("BI-CAN", "BI-CAN-BUK", "Bukeinzi"),
    ("BI-CAN", "BI-CAN-MUR", "Murore"),
    ("BI-CAN", "BI-CAN-BUS", "Busiga"),
    ("BI-CAN", "BI-CAN-MIF", "Mifurire"),

    // ===== CIBITOKE =====
    ("BI-CIB", "BI-CIB-CIB", "Cibitoke"),
    ("BI-CIB", "BI-CIB-BUG", "Buganda"),
    ("BI-CIB", "BI-CIB-BUK", "Bukinanyana"),
    ("BI-CIB", "BI-CIB-GIS", "Gisuru"),
    ("BI-CIB", "BI-CIB-GIS2", "Gisemba"),
    ("BI-CIB", "BI-CIB-MUR", "Murwi"),
    ("BI-CIB", "BI-CIB-RUG", "Rugombo"),

    // ===== GITEGA =====
    ("BI-GIT", "BI-GIT-GIT", "Gitega"),
    ("BI-GIT", "BI-GIT-BUG", "Bugendana"),
    ("BI-GIT", "BI-GIT-BUK", "Bukeye"),
    ("BI-GIT", "BI-GIT-BUN", "Bunongwe"),
    ("BI-GIT", "BI-GIT-GIH", "Giheta"),
    ("BI-GIT", "BI-GIT-GIS", "Gisuru"),
    ("BI-GIT", "BI-GIT-ITA", "Itaba"),
    ("BI-GIT", "BI-GIT-MAT", "Matongo"),
    ("BI-GIT", "BI-GIT-MUS", "Mushangapère"),
    ("BI-GIT", "BI-GIT-RUT", "Rutegama"),

    // ===== KARUZI =====
    ("BI-KAR", "BI-KAR-KAR", "Karuzi"),
    ("BI-KAR", "BI-KAR-BUG", "Bugenyuza"),
    ("BI-KAR", "BI-KAR-GIT", "Gitaramuka"),
    ("BI-KAR", "BI-KAR-GIS", "Gisozi"),
    ("BI-KAR", "BI-KAR-GIT2", "Gitobe"),

    // ===== KAYANZA =====
    ("BI-KAY", "BI-KAY-KAY", "Kayanza"),
    ("BI-KAY", "BI-KAY-BUT", "Butaganzwa"),
    ("BI-KAY", "BI-KAY-GAH", "Gahombo"),
    ("BI-KAY", "BI-KAY-GAS", "Gasha"),
    ("BI-KAY", "BI-KAY-KAB", "Kabarore"),
    ("BI-KAY", "BI-KAY-KAY2", "Kayokwe"),
    ("BI-KAY", "BI-KAY-KUB", "Kubira"),
    ("BI-KAY", "BI-KAY-MAT", "Matongo"),
    ("BI-KAY", "BI-KAY-MUR", "Muruta"),
    ("BI-KAY", "BI-KAY-MWU", "Mwumba"),

    // ===== KIRUNDO =====
    ("BI-KIR", "BI-KIR-KIR", "Kirundo"),
    ("BI-KIR", "BI-KIR-BUG", "Bugabira"),
    ("BI-KIR", "BI-KIR-BUS", "Busoni"),
    ("BI-KIR", "BI-KIR-GIT", "Gitobe"),
    ("BI-KIR", "BI-KIR-GWE", "Gwemba"),
    ("BI-KIR", "BI-KIR-KEZ", "Keza"),
    ("BI-KIR", "BI-KIR-NTE", "Ntega"),
    ("BI-KIR", "BI-KIR-VUM", "Vumbi"),

    // ===== MAKAMBA =====
    ("BI-MAK", "BI-MAK-MAK", "Makamba"),
    ("BI-MAK", "BI-MAK-KAY", "Kayogoro"),
    ("BI-MAK", "BI-MAK-KIB", "Kibago"),
    ("BI-MAK", "BI-MAK-MAB", "Mabande"),
    ("BI-MAK", "BI-MAK-MAB2", "Mabogora"),
    ("BI-MAK", "BI-MAK-MAC", "Macika"),
    ("BI-MAK", "BI-MAK-MAR", "Marangara"),
    ("BI-MAK", "BI-MAK-MAR2", "Marumongo"),
    ("BI-MAK", "BI-MAK-MUG", "Mugamba"),
    ("BI-MAK", "BI-MAK-NYA", "Nyanza-Lac"),
    ("BI-MAK", "BI-MAK-VUG", "Vugizo"),

    // ===== MURAMVYA =====
    ("BI-MUR", "BI-MUR-MUR", "Muramvya"),
    ("BI-MUR", "BI-MUR-BUR", "Buringa"),
    ("BI-MUR", "BI-MUR-BUR2", "Buraza"),
    ("BI-MUR", "BI-MUR-KIG", "Kiganda"),
    ("BI-MUR", "BI-MUR-MBU", "Mbuye"),

    // ===== MUYINGA =====
    ("BI-MUY", "BI-MUY-MUY", "Muyinga"),
    ("BI-MUY", "BI-MUY-BUT", "Butihinda"),
    ("BI-MUY", "BI-MUY-GAJ", "Gajanze"),
    ("BI-MUY", "BI-MUY-GAS", "Gasorwe"),
    ("BI-MUY", "BI-MUY-GIT", "Giteranyi"),
    ("BI-MUY", "BI-MUY-GIS", "Gisagara"),
    ("BI-MUY", "BI-MUY-MUR", "Murago"),

    // ===== MWARO =====
    ("BI-MWA", "BI-MWA-MWA", "Mwaro"),
    ("BI-MWA", "BI-MWA-BIS", "Bisoro"),
    ("BI-MWA", "BI-MWA-BUR", "Burambi"),
    ("BI-MWA", "BI-MWA-GIH", "Giharo"),
    ("BI-MWA", "BI-MWA-GIS", "Gishyita"),
    ("BI-MWA", "BI-MWA-NYA", "Nyabikenke"),

    // ===== NGOZI =====
    ("BI-NGO", "BI-NGO-NGO", "Ngozi"),
    ("BI-NGO", "BI-NGO-BUS", "Busiga"),
    ("BI-NGO", "BI-NGO-DUN", "Dunguranye"),
    ("BI-NGO", "BI-NGO-KIR", "Kiremba"),
    ("BI-NGO", "BI-NGO-MAR", "Marangara"),
    ("BI-NGO", "BI-NGO-MUH", "Muhanga"),
    ("BI-NGO", "BI-NGO-RUH", "Ruhororo"),
    ("BI-NGO", "BI-NGO-TAN", "Tangara"),

    // ===== RUMONGE =====
    ("BI-RUM", "BI-RUM-RUM", "Rumonge"),
    ("BI-RUM", "BI-RUM-BUG", "Bugarama"),
    ("BI-RUM", "BI-RUM-BUH", "Buhiga"),
    ("BI-RUM", "BI-RUM-RUN", "Runyonyi"),

    // ===== RUTANA =====
    ("BI-RUT", "BI-RUT-RUT", "Rutana"),
    ("BI-RUT", "BI-RUT-BUK", "Bukemba"),
    ("BI-RUT", "BI-RUT-GON", "Gonka"),
    ("BI-RUT", "BI-RUT-MPI", "Mpinga"),
    ("BI-RUT", "BI-RUT-MUS", "Musasa"),
    ("BI-RUT", "BI-RUT-RUN", "Runyinya"),
    ("BI-RUT", "BI-RUT-SHO", "Shombo"),

    // ===== RUYIGI =====
    ("BI-RUY", "BI-RUY-RUY", "Ruyigi"),
    ("BI-RUY", "BI-RUY-BWE", "Bweru"),
    ("BI-RUY", "BI-RUY-BUT", "Butezi"),
    ("BI-RUY", "BI-RUY-BUT2", "Butesi"),
    ("BI-RUY", "BI-RUY-GIF", "Gifurwe"),
    ("BI-RUY", "BI-RUY-GIT", "Gitanga"),
    ("BI-RUY", "BI-RUY-MAG", "Magara"),
    ("BI-RUY", "BI-RUY-MUN", "Munini"),
    ("BI-RUY", "BI-RUY-NDA", "Ndarusoke"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
