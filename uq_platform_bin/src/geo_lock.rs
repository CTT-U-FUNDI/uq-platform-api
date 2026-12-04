// ====================
// GEO_LOCK — verrouillage geographique + identite (anti-doublon)
// Spec : ACCOUNT_V2_SPEC.md
//
// Tables (uq_geo.db) :
//   country_policy  — pays ouverts, majorite, documents, prefixe, FCFA
//   country_geo     — régions/provinces/villes (RDC et Cameroun préconfigurés)
//   identity_lock   — HMAC anti-doublon (telephone, identite declaree, piece)
//   residence_audit — journal coherence residence/ip/phone
//
// L'OTP reutilise verify_routes (/api/verify/*) — ici on ajoute
// uniquement le verrou d'unicite du telephone + le pays de residence.
// ====================

use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use std::sync::Mutex;

pub mod afrique_sud;
pub mod algerie;
pub mod angola;
pub mod benin;
pub mod botswana;
pub mod burkina_faso;
pub mod burundi;
pub mod cameroun;
pub mod cap_vert;
pub mod centrafrique;
pub mod comores;
pub mod congo;
pub mod cote_ivoire;
pub mod djibouti;
pub mod egypte;
pub mod erythree;
pub mod eswatini;
pub mod ethiopie;
pub mod gabon;
pub mod gambie;
pub mod ghana;
pub mod guinee;
pub mod guinee_bissau;
pub mod guinee_equatoriale;
pub mod kenya;
pub mod lesotho;
pub mod liberia;
pub mod libye;
pub mod mali;
pub mod malawi;
pub mod maurice;
pub mod mauritanie;
pub mod maroc;
pub mod mozambique;
pub mod namibie;
pub mod nigeria;
pub mod niger;
pub mod ouganda;
pub mod rdc;
pub mod rwanda;
pub mod sao_tome;
pub mod seychelles;
pub mod senegal;
pub mod sierra_leone;
pub mod somalie;
pub mod soudan;
pub mod soudan_sud;
pub mod tanzanie;
pub mod tchad;
pub mod togo;
pub mod tunisie;
pub mod zambie;
pub mod zimbabwe;

/// Configuration d'un pays geo-verrouille. Chaque fichier
/// `src/geo_lock/<pays>.rs` expose `CONFIG`, `REGIONS`, `CITIES` et `seed()`.
#[derive(Debug, Clone, Copy)]
pub struct CountryGeoConfig {
    pub country_iso3: &'static str,
    pub country_iso2: &'static str,
    pub name_fr: &'static str,
    /// Niveau geographique parent des villes : 'region' ou 'province'.
    pub region_level: &'static str,
    /// Libelle affiche dans l'UI ("Region", "Province", "Etat"...).
    pub region_label_fr: &'static str,
    pub phone_prefix: &'static str,
    pub is_fcfa: bool,
    pub fcfa_zone: Option<&'static str>,
    pub age_majority: i64,
    pub age_min_service: i64,
    pub accepted_documents: &'static [&'static str],
}

fn db_path() -> String {
    std::env::var("UQ_GEO_DB").unwrap_or_else(|_| "uq_geo.db".to_string())
}

static CONN: Mutex<Option<Connection>> = Mutex::new(None);

/// Registre des pays geo-configures. Pour ajouter un pays :
///  1. creer `src/geo_lock/<pays>.rs` (CONFIG + REGIONS + CITIES + `pub fn seed`)
///  2. ajouter `pub mod <pays>;` ci-dessus
///  3. ajouter une ligne dans COUNTRY_SEEDS
/// Le pays est active automatiquement a son premier seed ; ensuite le flag
/// `enabled` de country_policy est preserve (un admin peut le fermer).
type CountrySeed = fn(&Connection) -> rusqlite::Result<()>;
static COUNTRY_SEEDS: &[(&str, CountrySeed)] = &[
    ("AGO", angola::seed),
    ("BWA", botswana::seed),
    ("DZA", algerie::seed),
    ("BFA", burkina_faso::seed),
    ("BDI", burundi::seed),
    ("BEN", benin::seed),
    ("CAF", centrafrique::seed),
    ("CIV", cote_ivoire::seed),
    ("CMR", cameroun::seed),
    ("COD", rdc::seed),
    ("COG", congo::seed),
    ("COM", comores::seed),
    ("CPV", cap_vert::seed),
    ("DJI", djibouti::seed),
    ("EGY", egypte::seed),
    ("ERI", erythree::seed),
    ("ETH", ethiopie::seed),
    ("GAB", gabon::seed),
    ("GHA", ghana::seed),
    ("GMB", gambie::seed),
    ("GIN", guinee::seed),
    ("GNB", guinee_bissau::seed),
    ("GNQ", guinee_equatoriale::seed),
    ("KEN", kenya::seed),
    ("LSO", lesotho::seed),
    ("LBR", liberia::seed),
    ("LBY", libye::seed),
    ("MAR", maroc::seed),
    ("MRT", mauritanie::seed),
    ("MUS", maurice::seed),
    ("MWI", malawi::seed),
    ("MOZ", mozambique::seed),
    ("MLI", mali::seed),
    ("NAM", namibie::seed),
    ("NER", niger::seed),
    ("NGA", nigeria::seed),
    ("RWA", rwanda::seed),
    ("SDN", soudan::seed),
    ("SEN", senegal::seed),
    ("SLE", sierra_leone::seed),
    ("SOM", somalie::seed),
    ("SSD", soudan_sud::seed),
    ("STP", sao_tome::seed),
    ("SYC", seychelles::seed),
    ("SWZ", eswatini::seed),
    ("TCD", tchad::seed),
    ("TGO", togo::seed),
    ("TUN", tunisie::seed),
    ("TZA", tanzanie::seed),
    ("UGA", ouganda::seed),
    ("ZAF", afrique_sud::seed),
    ("ZMB", zambie::seed),
    ("ZWE", zimbabwe::seed),
];

pub fn conn() -> std::sync::MutexGuard<'static, Option<Connection>> {
    let mut g = CONN.lock().unwrap();
    if g.is_none() {
        let c = Connection::open(db_path()).expect("uq_geo.db");
        init_db(&c).expect("geo init");
        seed_africa(&c).expect("seed africa");
        for (iso3, seed) in COUNTRY_SEEDS {
            seed(&c).unwrap_or_else(|e| panic!("seed {iso3}: {e}"));
        }
        *g = Some(c);
    }
    g
}

pub fn init_db(c: &Connection) -> rusqlite::Result<()> {
    c.execute_batch(
        r#"
        PRAGMA foreign_keys = ON;
        CREATE TABLE IF NOT EXISTS country_policy (
            country_code TEXT PRIMARY KEY,
            country_code_2 TEXT NOT NULL UNIQUE,
            name_fr TEXT NOT NULL,
            enabled INTEGER NOT NULL DEFAULT 0,
            age_majority INTEGER NOT NULL DEFAULT 18,
            age_min_service INTEGER NOT NULL DEFAULT 13,
            accepted_documents TEXT NOT NULL DEFAULT '[]',
            phone_prefix TEXT NOT NULL,
            requires_residence_otp INTEGER NOT NULL DEFAULT 1,
            vpn_blocking INTEGER NOT NULL DEFAULT 0,
            is_fcfa INTEGER NOT NULL DEFAULT 0,
            fcfa_zone TEXT,
            source_legale TEXT,
            region_level TEXT NOT NULL DEFAULT 'province',
            region_label_fr TEXT NOT NULL DEFAULT 'Province'
        );
        CREATE TABLE IF NOT EXISTS country_geo (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            country_code TEXT NOT NULL,
            level TEXT NOT NULL CHECK (level IN ('region','province','city')),
            parent_id INTEGER REFERENCES country_geo(id),
            code TEXT NOT NULL,
            name TEXT NOT NULL,
            enabled INTEGER NOT NULL DEFAULT 1,
            UNIQUE (country_code, code),
            CHECK (
                (level IN ('region','province') AND parent_id IS NULL) OR
                (level = 'city' AND parent_id IS NOT NULL)
            )
        );
        CREATE INDEX IF NOT EXISTS idx_geo_country_level
            ON country_geo(country_code, level) WHERE enabled = 1;
        CREATE TABLE IF NOT EXISTS identity_lock (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            uq_number TEXT NOT NULL,
            hash_telephone TEXT,
            hash_identite_declaree TEXT,
            pays_residence TEXT,
            hash_piece TEXT,
            face_embedding_ref TEXT,
            verdict TEXT NOT NULL DEFAULT 'clean',
            created_at INTEGER NOT NULL
        );
        CREATE UNIQUE INDEX IF NOT EXISTS idx_lock_tel
            ON identity_lock(hash_telephone) WHERE hash_telephone IS NOT NULL;
        CREATE UNIQUE INDEX IF NOT EXISTS idx_lock_piece
            ON identity_lock(hash_piece) WHERE hash_piece IS NOT NULL;
        CREATE INDEX IF NOT EXISTS idx_lock_identite
            ON identity_lock(hash_identite_declaree);
        CREATE TABLE IF NOT EXISTS account_geo (
            uq_number TEXT PRIMARY KEY,
            nationalite TEXT, pays_residence TEXT, pays_naissance TEXT,
            province_naissance_id INTEGER, ville_naissance_id INTEGER,
            ne_etranger INTEGER, created_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS consent_log (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            uq_number TEXT NOT NULL,
            document TEXT NOT NULL,
            version TEXT NOT NULL,
            accepte INTEGER NOT NULL DEFAULT 1,
            created_at INTEGER NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_consent_uq ON consent_log(uq_number);
        CREATE TABLE IF NOT EXISTS residence_audit (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            account_id INTEGER,
            gps_country TEXT, ip_country TEXT, phone_country TEXT,
            is_vpn INTEGER, is_datacenter INTEGER,
            coherence TEXT, action TEXT, final_country TEXT,
            details TEXT, created_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS geo_lock_migrations (
            version INTEGER PRIMARY KEY,
            applied_at INTEGER NOT NULL
        );
        "#,
    )?;
    migrate_geo_schema(c)
}

fn migrate_geo_schema(c: &Connection) -> rusqlite::Result<()> {
    let mut policy_columns = c.prepare("PRAGMA table_info(country_policy)")?;
    let columns = policy_columns
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    drop(policy_columns);

    if !columns.iter().any(|column| column == "region_level") {
        c.execute(
            "ALTER TABLE country_policy ADD COLUMN region_level TEXT NOT NULL DEFAULT 'province'",
            [],
        )?;
    }
    if !columns.iter().any(|column| column == "region_label_fr") {
        c.execute(
            "ALTER TABLE country_policy ADD COLUMN region_label_fr TEXT NOT NULL DEFAULT 'Province'",
            [],
        )?;
    }

    let geo_schema: String = c.query_row(
        "SELECT sql FROM sqlite_master WHERE type='table' AND name='country_geo'",
        [],
        |row| row.get(0),
    )?;
    if !geo_schema.contains("'region'") {
        c.execute_batch(
            r#"
            PRAGMA foreign_keys = OFF;
            BEGIN IMMEDIATE;
            DROP INDEX IF EXISTS idx_geo_country_level;
            ALTER TABLE country_geo RENAME TO country_geo_legacy;
            CREATE TABLE country_geo (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                country_code TEXT NOT NULL,
                level TEXT NOT NULL CHECK (level IN ('region','province','city')),
                parent_id INTEGER REFERENCES country_geo(id),
                code TEXT NOT NULL,
                name TEXT NOT NULL,
                enabled INTEGER NOT NULL DEFAULT 1,
                UNIQUE (country_code, code),
                CHECK (
                    (level IN ('region','province') AND parent_id IS NULL) OR
                    (level = 'city' AND parent_id IS NOT NULL)
                )
            );
            INSERT INTO country_geo
                (id, country_code, level, parent_id, code, name, enabled)
            SELECT id, country_code, level, parent_id, code, name, enabled
            FROM country_geo_legacy;
            DROP TABLE country_geo_legacy;
            CREATE INDEX IF NOT EXISTS idx_geo_country_level
                ON country_geo(country_code, level) WHERE enabled = 1;
            COMMIT;
            PRAGMA foreign_keys = ON;
            "#,
        )?;
    }

    Ok(())
}

// ==================== HMAC helpers ====================

fn hmac_hex(cle: &str, valeur: &str) -> String {
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    type H = Hmac<Sha256>;
    let mut mac = H::new_from_slice(cle.as_bytes()).expect("hmac");
    mac.update(valeur.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

/// HMAC du telephone E.164 — cle d'unicite dure.
pub fn hash_telephone(e164: &str) -> String {
    hmac_hex("uq-lock-tel", &e164.trim().to_lowercase())
}

/// HMAC de l'identite declaree — detection de doublon (pas unicite dure).
pub fn hash_identite(nom: &str, prenom: &str, dob: &str, lieu: &str, nationalite: &str) -> String {
    let brut = format!(
        "{}|{}|{}|{}|{}",
        nom.trim().to_lowercase(),
        prenom.trim().to_lowercase(),
        dob.trim(),
        lieu.trim().to_lowercase(),
        nationalite.trim().to_uppercase()
    );
    hmac_hex("uq-lock-id", &brut)
}

/// HMAC du numero de piece (phase 2).
pub fn hash_piece(numero: &str, emetteur: &str) -> String {
    hmac_hex(
        "uq-lock-piece",
        &format!("{}|{}", emetteur.trim().to_uppercase(), numero.trim()),
    )
}

// ==================== identity_lock ====================

/// Le telephone est-il deja verrouille pour un autre compte ?
pub fn telephone_deja_utilise(e164: &str) -> Option<String> {
    let h = hash_telephone(e164);
    let g = conn();
    let c = g.as_ref().unwrap();
    c.query_row(
        "SELECT uq_number FROM identity_lock WHERE hash_telephone = ?1",
        params![h],
        |r| r.get(0),
    )
    .optional()
    .ok()
    .flatten()
}

/// Identite declaree deja vue ? Rend (uq_number, pays_residence).
pub fn identite_deja_vue(h: &str) -> Option<(String, Option<String>)> {
    let g = conn();
    let c = g.as_ref().unwrap();
    c.query_row(
        "SELECT uq_number, pays_residence FROM identity_lock WHERE hash_identite_declaree = ?1",
        params![h],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .optional()
    .ok()
    .flatten()
}

/// Stocke les champs geo declares a la creation (v2).
pub fn enregistrer_geo(
    uq_number: &str,
    nationalite: &str,
    pays_residence: &str,
    pays_naissance: &str,
    province_id: i64,
    ville_id: i64,
    ne_etranger: bool,
) {
    let g = conn();
    let c = g.as_ref().unwrap();
    let _ = c.execute(
        "INSERT OR REPLACE INTO account_geo
         (uq_number, nationalite, pays_residence, pays_naissance,
          province_naissance_id, ville_naissance_id, ne_etranger, created_at)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        params![
            uq_number,
            nationalite,
            pays_residence,
            pays_naissance,
            province_id,
            ville_id,
            ne_etranger as i64,
            chrono::Utc::now().timestamp()
        ],
    );
}

/// Version des CGU/politique de confidentialite acceptées à l'inscription.
/// A incrémenter à chaque changement de texte legal : les consentements
/// anterieurs restent tracés avec leur propre version.
pub const CGU_VERSION: &str = "2026-11-29.v1";

/// Preuve de consentement : une ligne par document accepte (CGU +
/// politique de confidentialite), horodatee et versionnee. Sans elle le
/// consentement n'est pas opposable.
pub fn enregistrer_consentement(uq_number: &str) {
    let g = conn();
    let c = g.as_ref().unwrap();
    let now = chrono::Utc::now().timestamp();
    for doc in ["cgu", "politique_confidentialite"] {
        let _ = c.execute(
            "INSERT INTO consent_log (uq_number, document, version, accepte, created_at)
             VALUES (?1, ?2, ?3, 1, ?4)",
            params![uq_number, doc, CGU_VERSION, now],
        );
    }
}

/// Pose le verrou apres creation reussie. Retourne le verdict.
/// 'review' si l'identite declaree existe deja avec le meme pays de residence.
pub fn verrouiller(
    uq_number: &str,
    tel_e164: Option<&str>,
    ident_hash: Option<&str>,
    pays_residence: Option<&str>,
) -> String {
    let verdict = match ident_hash.and_then(identite_deja_vue) {
        Some((_, Some(pr))) if pays_residence.map(|p| p == pr).unwrap_or(false) => {
            "review".to_string()
        }
        _ => "clean".to_string(),
    };
    let g = conn();
    let c = g.as_ref().unwrap();
    let now = chrono::Utc::now().timestamp();
    let _ = c.execute(
        "INSERT OR IGNORE INTO identity_lock
         (uq_number, hash_telephone, hash_identite_declaree, pays_residence, verdict, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            uq_number,
            tel_e164.map(hash_telephone),
            ident_hash,
            pays_residence,
            verdict,
            now
        ],
    );
    verdict
}

// ==================== country_policy ====================

pub fn pays_enabled(code_iso3: &str) -> Option<Value> {
    let g = conn();
    let c = g.as_ref().unwrap();
    c.query_row(
        "SELECT country_code, country_code_2, name_fr, enabled, age_majority,
                age_min_service, accepted_documents, phone_prefix,
                is_fcfa, fcfa_zone, region_level, region_label_fr
         FROM country_policy WHERE country_code = ?1",
        params![code_iso3.to_uppercase()],
        |r| {
            Ok(json!({
                "code": r.get::<_, String>(0)?,
                "code2": r.get::<_, String>(1)?,
                "nom": r.get::<_, String>(2)?,
                "enabled": r.get::<_, i64>(3)? == 1,
                "age_majority": r.get::<_, i64>(4)?,
                "age_min": r.get::<_, i64>(5)?,
                "documents": serde_json::from_str::<Value>(&r.get::<_, String>(6)?)
                    .unwrap_or(json!([])),
                "phone_prefix": r.get::<_, String>(7)?,
                "is_fcfa": r.get::<_, i64>(8)? == 1,
                "fcfa_zone": r.get::<_, Option<String>>(9)?,
                "region_level": r.get::<_, String>(10)?,
                "region_label_fr": r.get::<_, String>(11)?,
            }))
        },
    )
    .optional()
    .ok()
    .flatten()
}

pub fn country_is_enabled(code_iso3: &str) -> bool {
    pays_enabled(code_iso3)
        .and_then(|policy| policy["enabled"].as_bool())
        .unwrap_or(false)
}

// ==================== Geographie ====================

pub fn regions(country_iso3: &str) -> Vec<Value> {
    let g = conn();
    let c = g.as_ref().unwrap();
    let mut stmt = c
        .prepare(
            "SELECT id, code, name FROM country_geo
             WHERE country_code = ?1 AND level='region' AND enabled=1 ORDER BY name",
        )
        .unwrap();
    stmt.query_map(params![country_iso3.to_uppercase()], |r| {
        Ok(json!({"id": r.get::<_, i64>(0)?, "code": r.get::<_, String>(1)?, "nom": r.get::<_, String>(2)?}))
    })
    .map(|rows| rows.filter_map(|r| r.ok()).collect())
    .unwrap_or_default()
}

pub fn provinces(country_iso3: &str) -> Vec<Value> {
    let g = conn();
    let c = g.as_ref().unwrap();
    let mut stmt = c
        .prepare(
            "SELECT id, code, name FROM country_geo
             WHERE country_code = ?1 AND level='province' AND enabled=1 ORDER BY name",
        )
        .unwrap();
    stmt.query_map(params![country_iso3.to_uppercase()], |r| {
        Ok(json!({"id": r.get::<_, i64>(0)?, "code": r.get::<_, String>(1)?, "nom": r.get::<_, String>(2)?}))
    })
    .map(|rows| rows.filter_map(|r| r.ok()).collect())
    .unwrap_or_default()
}

pub fn geo_parent_enabled(parent_id: i64) -> bool {
    let g = conn();
    let c = g.as_ref().unwrap();
    c.query_row(
        "SELECT EXISTS(
            SELECT 1
            FROM country_geo geo
            JOIN country_policy policy ON policy.country_code = geo.country_code
            WHERE geo.id = ?1
              AND geo.level IN ('region','province')
              AND geo.enabled = 1
              AND policy.enabled = 1
        )",
        params![parent_id],
        |r| r.get(0),
    )
    .unwrap_or(false)
}

pub fn villes(province_id: i64) -> Vec<Value> {
    let g = conn();
    let c = g.as_ref().unwrap();
    let mut stmt = c
        .prepare(
            "SELECT id, code, name FROM country_geo
             WHERE parent_id = ?1 AND level='city' AND enabled=1 ORDER BY name",
        )
        .unwrap();
    stmt.query_map(params![province_id], |r| {
        Ok(json!({"id": r.get::<_, i64>(0)?, "code": r.get::<_, String>(1)?, "nom": r.get::<_, String>(2)?}))
    })
    .map(|rows| rows.filter_map(|r| r.ok()).collect())
    .unwrap_or_default()
}

/// Verifie la chaine pays → province → ville.
pub fn verify_geo_chain(country_iso3: &str, province_id: i64, ville_id: i64) -> Result<(), String> {
    let g = conn();
    let c = g.as_ref().unwrap();
    verify_geo_chain_in(c, country_iso3, province_id, ville_id)
}

fn verify_geo_chain_in(
    c: &Connection,
    country_iso3: &str,
    region_id: i64,
    ville_id: i64,
) -> Result<(), String> {
    let country_enabled = c
        .query_row(
            "SELECT enabled FROM country_policy WHERE country_code=?1",
            params![country_iso3.to_uppercase()],
            |r| r.get::<_, i64>(0),
        )
        .optional()
        .map_err(|_| "pays_invalide".to_string())?
        .unwrap_or(0)
        == 1;
    if !country_enabled {
        return Err("pays_ferme".into());
    }

    let prov: Option<(String, bool)> = c
        .query_row(
            "SELECT country_code, enabled FROM country_geo
             WHERE id=?1 AND level IN ('region','province')",
            params![region_id],
            |r| Ok((r.get(0)?, r.get::<_, i64>(1)? == 1)),
        )
        .optional()
        .ok()
        .flatten();
    match prov {
        Some((cc, true)) if cc == country_iso3.to_uppercase() => {}
        _ => return Err("province_invalide".into()),
    }
    let ville: Option<(String, Option<i64>, bool)> = c
        .query_row(
            "SELECT country_code, parent_id, enabled FROM country_geo WHERE id=?1 AND level='city'",
            params![ville_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)? == 1)),
        )
        .optional()
        .ok()
        .flatten();
    match ville {
        Some((cc, Some(pid), true)) if cc == country_iso3.to_uppercase() && pid == region_id => {
            Ok(())
        }
        _ => Err("ville_invalide".into()),
    }
}

// ==================== Seeds ====================

fn seed_pays(
    c: &Connection,
    iso3: &str,
    iso2: &str,
    nom: &str,
    enabled: bool,
    age_maj: i64,
    docs: &str,
    prefix: &str,
    fcfa: Option<&str>,
) {
    let _ = c.execute(
        "INSERT OR IGNORE INTO country_policy
         (country_code, country_code_2, name_fr, enabled, age_majority, age_min_service,
          accepted_documents, phone_prefix, is_fcfa, fcfa_zone)
         VALUES (?1,?2,?3,?4,?5,13,?6,?7,?8,?9)",
        params![
            iso3,
            iso2,
            nom,
            enabled as i64,
            age_maj,
            docs,
            prefix,
            fcfa.is_some() as i64,
            fcfa
        ],
    );
}

/// Seed generique d'un pays : country_policy + regions/provinces + villes.
/// Appele par `pub fn seed` de chaque fichier `geo_lock/<pays>.rs`.
/// Le niveau parent ('region' ou 'province') vient de `config.region_level`.
/// Au premier seed du pays (aucune ligne geo existante) il est active ;
/// ensuite `enabled` est preserve pour qu'un admin puisse le fermer.
pub fn seed_country(
    c: &Connection,
    config: &CountryGeoConfig,
    regions: &[(&'static str, &'static str)],
    cities: &[(&'static str, &'static str, &'static str)],
) -> rusqlite::Result<()> {
    let level = config.region_level;
    debug_assert!(level == "region" || level == "province");
    let docs_json = serde_json::to_string(config.accepted_documents)
        .unwrap_or_else(|_| "[]".to_string());

    // Premier seed = aucune geo existante pour ce pays.
    let first_seed = !c.query_row(
        "SELECT EXISTS(SELECT 1 FROM country_geo WHERE country_code=?1)",
        params![config.country_iso3],
        |r| r.get::<_, bool>(0),
    )?;

    seed_pays(
        c,
        config.country_iso3,
        config.country_iso2,
        config.name_fr,
        false,
        config.age_majority,
        &docs_json,
        config.phone_prefix,
        config.fcfa_zone,
    );
    c.execute(
        "UPDATE country_policy
         SET name_fr=?1, country_code_2=?2, age_majority=?3, age_min_service=?4,
             accepted_documents=?5, phone_prefix=?6, is_fcfa=?7, fcfa_zone=?8,
             region_level=?9, region_label_fr=?10
         WHERE country_code=?11",
        params![
            config.name_fr,
            config.country_iso2,
            config.age_majority,
            config.age_min_service,
            docs_json,
            config.phone_prefix,
            config.is_fcfa as i64,
            config.fcfa_zone,
            config.region_level,
            config.region_label_fr,
            config.country_iso3,
        ],
    )?;

    for (code, name) in regions {
        c.execute(
            "INSERT INTO country_geo (country_code, level, parent_id, code, name, enabled)
             VALUES (?1, ?2, NULL, ?3, ?4, 1)
             ON CONFLICT(country_code, code) DO UPDATE SET
                 level=excluded.level, parent_id=NULL, name=excluded.name, enabled=1",
            params![config.country_iso3, level, code, name],
        )?;
    }

    for (region_code, city_code, city_name) in cities {
        let region_id: i64 = c.query_row(
            "SELECT id FROM country_geo
             WHERE country_code=?1 AND code=?2 AND level=?3 AND enabled=1",
            params![config.country_iso3, region_code, level],
            |r| r.get(0),
        )?;
        c.execute(
            "INSERT INTO country_geo
                (country_code, level, parent_id, code, name, enabled)
             VALUES (?1, 'city', ?2, ?3, ?4, 1)
             ON CONFLICT(country_code, code) DO UPDATE SET
                 level='city', parent_id=excluded.parent_id, name=excluded.name, enabled=1",
            params![config.country_iso3, region_id, city_code, city_name],
        )?;
    }

    if first_seed {
        c.execute(
            "UPDATE country_policy SET enabled=1 WHERE country_code=?1",
            params![config.country_iso3],
        )?;
    }
    Ok(())
}

pub fn seed_africa(c: &Connection) -> rusqlite::Result<()> {
    // (ISO3, ISO2, nom, prefix, fcfa_zone, age_majority) — fermé sauf pays explicitement activés.
    let pays = [
        ("BEN", "BJ", "Bénin", "+229", Some("XOF"), 18),
        ("BFA", "BF", "Burkina Faso", "+226", Some("XOF"), 18),
        ("CIV", "CI", "Côte d'Ivoire", "+225", Some("XOF"), 18),
        ("GNB", "GW", "Guinée-Bissau", "+245", Some("XOF"), 18),
        ("MLI", "ML", "Mali", "+223", Some("XOF"), 18),
        ("NER", "NE", "Niger", "+227", Some("XOF"), 18),
        ("SEN", "SN", "Sénégal", "+221", Some("XOF"), 18),
        ("TGO", "TG", "Togo", "+228", Some("XOF"), 18),
        ("CMR", "CM", "Cameroun", "+237", Some("XAF"), 18),
        (
            "CAF",
            "CF",
            "République centrafricaine",
            "+236",
            Some("XAF"),
            18,
        ),
        ("TCD", "TD", "Tchad", "+235", Some("XAF"), 18),
        ("COG", "CG", "Congo (République)", "+242", Some("XAF"), 18),
        ("GNQ", "GQ", "Guinée équatoriale", "+240", Some("XAF"), 18),
        ("GAB", "GA", "Gabon", "+241", Some("XAF"), 18),
        ("COM", "KM", "Comores", "+269", None, 18),
        ("BDI", "BI", "Burundi", "+257", None, 18),
        ("DJI", "DJ", "Djibouti", "+253", None, 18),
        ("ERI", "ER", "Érythrée", "+291", None, 18),
        ("ETH", "ET", "Éthiopie", "+251", None, 18),
        ("KEN", "KE", "Kenya", "+254", None, 18),
        ("MDG", "MG", "Madagascar", "+261", None, 21),
        ("MWI", "MW", "Malawi", "+265", None, 18),
        ("MUS", "MU", "Maurice", "+230", None, 18),
        ("MOZ", "MZ", "Mozambique", "+258", None, 21),
        ("RWA", "RW", "Rwanda", "+250", None, 18),
        ("SYC", "SC", "Seychelles", "+248", None, 18),
        ("SOM", "SO", "Somalie", "+252", None, 18),
        ("SSD", "SS", "Soudan du Sud", "+211", None, 18),
        ("TZA", "TZ", "Tanzanie", "+255", None, 18),
        ("UGA", "UG", "Ouganda", "+256", None, 18),
        ("ZMB", "ZM", "Zambie", "+260", None, 18),
        ("ZWE", "ZW", "Zimbabwe", "+263", None, 18),
        ("AGO", "AO", "Angola", "+244", None, 18),
        ("BWA", "BW", "Botswana", "+267", None, 18),
        ("LSO", "LS", "Lesotho", "+266", None, 18),
        ("NAM", "NA", "Namibie", "+264", None, 18),
        ("ZAF", "ZA", "Afrique du Sud", "+27", None, 18),
        ("SWZ", "SZ", "Eswatini", "+268", None, 18),
        ("CPV", "CV", "Cap-Vert", "+238", None, 18),
        ("GHA", "GH", "Ghana", "+233", None, 18),
        ("GIN", "GN", "Guinée", "+224", None, 18),
        ("LBR", "LR", "Libéria", "+231", None, 18),
        ("NGA", "NG", "Nigéria", "+234", None, 18),
        ("SLE", "SL", "Sierra Leone", "+232", None, 18),
        ("GMB", "GM", "Gambie", "+220", None, 18),
        ("MRT", "MR", "Mauritanie", "+222", None, 18),
        ("STP", "ST", "Sao Tomé-et-Principe", "+239", None, 18),
    ];
    for (iso3, iso2, nom, prefix, fcfa, age) in pays {
        // Les pays avec un fichier geo_lock/<pays>.rs gerent eux-memes
        // leur country_policy complete — on ne cree pas de doublon.
        if COUNTRY_SEEDS.iter().any(|(seeded, _)| *seeded == iso3) {
            continue;
        }
        seed_pays(
            c,
            iso3,
            iso2,
            nom,
            false,
            age,
            "[\"carte\",\"passeport\"]",
            prefix,
            fcfa,
        );
    }
    Ok(())
}

// ==================== Validation telephone par pays de residence ====================

/// Valide un numero pour le pays de residence donne.
/// Retourne (e164, iso2) ou une erreur normalisee.
pub fn valider_telephone_pays(
    pays_residence_iso3: &str,
    saisie: &str,
) -> Result<(String, String), String> {
    let politique =
        pays_enabled(pays_residence_iso3).ok_or_else(|| "pays_residence_inconnu".to_string())?;
    if !politique["enabled"].as_bool().unwrap_or(false) {
        return Err("pays_residence_ferme".into());
    }
    let n = crate::verify_routes::analyser_telephone(saisie)
        .ok_or_else(|| "telephone_invalide".to_string())?;
    let code2 = politique["code2"].as_str().unwrap_or("");
    if n.iso != code2 {
        return Err(format!("indicatif_incoherent:{}", n.iso));
    }
    // Le prefixe doit correspondre a la politique du pays.
    let prefixe = politique["phone_prefix"].as_str().unwrap_or("");
    if !n.e164.starts_with(prefixe) {
        return Err("prefixe_incoherent".into());
    }
    Ok((n.e164, n.iso.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migration_preserves_existing_geo_and_accepts_regions() {
        let c = Connection::open_in_memory().unwrap();
        c.execute_batch(
            r#"
            CREATE TABLE country_policy (
                country_code TEXT PRIMARY KEY,
                country_code_2 TEXT NOT NULL UNIQUE,
                name_fr TEXT NOT NULL,
                enabled INTEGER NOT NULL DEFAULT 0,
                age_majority INTEGER NOT NULL DEFAULT 18,
                age_min_service INTEGER NOT NULL DEFAULT 13,
                accepted_documents TEXT NOT NULL DEFAULT '[]',
                phone_prefix TEXT NOT NULL,
                requires_residence_otp INTEGER NOT NULL DEFAULT 1,
                vpn_blocking INTEGER NOT NULL DEFAULT 0,
                is_fcfa INTEGER NOT NULL DEFAULT 0,
                fcfa_zone TEXT,
                source_legale TEXT
            );
            CREATE TABLE country_geo (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                country_code TEXT NOT NULL,
                level TEXT NOT NULL CHECK (level IN ('province','city')),
                parent_id INTEGER REFERENCES country_geo(id),
                code TEXT NOT NULL,
                name TEXT NOT NULL,
                enabled INTEGER NOT NULL DEFAULT 1,
                UNIQUE (country_code, code),
                CHECK (
                    (level = 'province' AND parent_id IS NULL) OR
                    (level = 'city' AND parent_id IS NOT NULL)
                )
            );
            INSERT INTO country_geo (id, country_code, level, code, name)
                VALUES (1, 'COD', 'province', 'CD-KN', 'Kinshasa');
            INSERT INTO country_geo
                (id, country_code, level, parent_id, code, name)
                VALUES (2, 'COD', 'city', 1, 'CD-KN-KIN', 'Kinshasa');
            "#,
        )
        .unwrap();

        init_db(&c).unwrap();
        let preserved: String = c
            .query_row("SELECT name FROM country_geo WHERE id=2", [], |r| r.get(0))
            .unwrap();
        assert_eq!(preserved, "Kinshasa");
        c.execute(
            "INSERT INTO country_geo (country_code, level, code, name)
             VALUES ('CMR', 'region', 'CM-CE', 'Centre')",
            [],
        )
        .unwrap();
    }

    #[test]
    fn cameroun_seed_is_enabled_and_geo_chain_is_enforced() {
        let c = Connection::open_in_memory().unwrap();
        init_db(&c).unwrap();
        rdc::seed(&c).unwrap();
        seed_africa(&c).unwrap();
        cameroun::seed(&c).unwrap();

        let (enabled, level, label): (i64, String, String) = c
            .query_row(
                "SELECT enabled, region_level, region_label_fr
                 FROM country_policy WHERE country_code='CMR'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!(
            (enabled, level.as_str(), label.as_str()),
            (1, "region", "Région")
        );

        let (region_id, city_id): (i64, i64) = c
            .query_row(
                "SELECT region.id, city.id
                 FROM country_geo region
                 JOIN country_geo city ON city.parent_id=region.id
                 WHERE region.code='CM-CE' AND city.code='CM-CE-YAO'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(
            c.query_row(
                "SELECT COUNT(*) FROM country_geo
                 WHERE country_code='CMR' AND level='region' AND enabled=1",
                [],
                |r| r.get::<_, usize>(0),
            )
            .unwrap(),
            cameroun::REGIONS.len()
        );
        assert_eq!(
            c.query_row(
                "SELECT COUNT(*) FROM country_geo
                 WHERE country_code='CMR' AND level='city' AND enabled=1",
                [],
                |r| r.get::<_, usize>(0),
            )
            .unwrap(),
            cameroun::CITIES.len()
        );
        assert!(verify_geo_chain_in(&c, "CMR", region_id, city_id).is_ok());
        assert_eq!(
            verify_geo_chain_in(&c, "CMR", region_id, region_id),
            Err("ville_invalide".into())
        );

        c.execute(
            "UPDATE country_policy SET enabled=0 WHERE country_code='CMR'",
            [],
        )
        .unwrap();
        cameroun::seed(&c).unwrap();
        assert!(!country_enabled_in(&c, "CMR"));
    }

    fn country_enabled_in(c: &Connection, country_iso3: &str) -> bool {
        c.query_row(
            "SELECT enabled FROM country_policy WHERE country_code=?1",
            params![country_iso3],
            |r| r.get::<_, i64>(0),
        )
        .map(|enabled| enabled == 1)
        .unwrap_or(false)
    }
}
