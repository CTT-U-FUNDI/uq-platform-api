// src/geo_lock/burkina_faso.rs — Données Burkina Faso
// 13 régions + villes.
// Indicatif +226, Franc CFA BCEAO (XOF) — zone UEMOA.
// TODO : completer CITIES avec les communes officielles
// (source : insd.bf / analyse.bf).

use rusqlite::Connection;

use super::CountryGeoConfig;

impl CountryGeoConfig {
    pub const fn burkina_faso() -> Self {
        Self {
            country_iso3: "BFA",
            country_iso2: "BF",
            name_fr: "Burkina Faso",
            region_level: "region",
            region_label_fr: "Région",
            phone_prefix: "+226",
            is_fcfa: true,
            fcfa_zone: Some("XOF"),
            age_majority: 18,
            age_min_service: 13,
            accepted_documents: &["carte", "passeport", "permis"],
        }
    }
}

/// Configuration du pays — utilisee par `seed_country`.
pub const CONFIG: CountryGeoConfig = CountryGeoConfig::burkina_faso();

/// Les 13 régions du Burkina Faso
pub const REGIONS: &[(&str, &str)] = &[
    ("BF-BMH", "Boucle du Mouhoun"),
    ("BF-CAS", "Cascades"),
    ("BF-CEN", "Centre"),
    ("BF-CES", "Centre-Est"),
    ("BF-CNO", "Centre-Nord"),
    ("BF-COU", "Centre-Ouest"),
    ("BF-CSA", "Centre-Sud"),
    ("BF-EST", "Est"),
    ("BF-HBA", "Hauts-Bassins"),
    ("BF-NOR", "Nord"),
    ("BF-PCA", "Plateau-Central"),
    ("BF-SAH", "Sahel"),
    ("BF-SOU", "Sud-Ouest"),
];

/// Villes par région — chef-lieu + villes principales.
/// TODO : completer avec les communes officielles.
pub const CITIES: &[(&str, &str, &str)] = &[
    ("BF-CEN", "BF-CEN-OUA", "Ouagadougou"),
    ("BF-CEN", "BF-CEN-ZIN", "Ziniaré"),
    ("BF-HBA", "BF-HBA-BOB", "Bobo-Dioulasso"),
    ("BF-HBA", "BF-HBA-BAN", "Banfora"),
    ("BF-HBA", "BF-HBA-KUD", "Koudougou"),
    ("BF-CAS", "BF-CAS-BAN", "Banfora"),
    ("BF-EST", "BF-EST-FAD", "Fada N'Gourma"),
    ("BF-EST", "BF-EST-GOU", "Gourcy"),
    ("BF-EST", "BF-EST-TEN", "Tenkodogo"),
    ("BF-SOU", "BF-SOU-GAO", "Gaoua"),
    ("BF-SOU", "BF-SOU-DIE", "Diébougou"),
    ("BF-NOR", "BF-NOR-DOR", "Dori"),
    ("BF-NOR", "BF-NOR-KOU", "Koupéla"),
    ("BF-SAH", "BF-SAH-DOR", "Dori"),
    ("BF-SAH", "BF-SAH-GOR", "Gorom-Gorom"),
    ("BF-PCA", "BF-PCA-ZIN", "Ziniaré"),
    ("BF-PCA", "BF-PCA-KAY", "Kaya"),
    ("BF-CNO", "BF-CNO-KAY", "Kaya"),
    ("BF-CNO", "BF-CNO-BAR", "Barsalogho"),
    ("BF-BMH", "BF-BMH-DED", "Dédougou"),
    ("BF-BMH", "BF-BMH-SOUG", "Soum"),
    ("BF-CES", "BF-CES-FAS", "Fada N'Gourma"),
    ("BF-CES", "BF-CES-TENG", "Tengsa"),
    ("BF-COU", "BF-COU-OUA", "Ouahigouya"),
    ("BF-COU", "BF-COU-PO", "Pouytenga"),
    ("BF-CSA", "BF-CSA-GOU", "Gourcy"),
    ("BF-CSA", "BF-CSA-POU", "Pouytenga"),
];

/// Seed appele par le registre `COUNTRY_SEEDS` de geo_lock.rs.
pub fn seed(c: &Connection) -> rusqlite::Result<()> {
    super::seed_country(c, &CONFIG, REGIONS, CITIES)
}
