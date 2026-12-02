// ====================
// GESTIONNAIRE DE PIN UQ
// 4-6 chiffres | 3 essais | Cooldown 24h | Blocage 15min
// ====================

use chrono::Utc;
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};

// ===== Constantes =====
pub const PIN_MIN_LENGTH: usize = 4;
pub const PIN_MAX_LENGTH: usize = 6;
pub const MAX_ATTEMPTS: i64 = 3;
pub const LOCKOUT_MINUTES: i64 = 15;
pub const COOLDOWN_HOURS: i64 = 0; // Désactivé pour dev

// ===== Statut du PIN =====
#[derive(Debug, Clone, serde::Serialize)]
pub enum PinStatus {
    /// PIN utilisable
    Ready,
    /// PIN non configure
    NotConfigured,
    /// En cooldown apres modification
    Cooldown { hours_remaining: i64 },
    /// Bloque apres trop d'echecs
    Locked { minutes_remaining: i64 },
    /// Desactive par l'utilisateur
    Disabled,
}

// ===== Verification du format PIN =====
pub fn is_valid_pin_format(pin: &str) -> bool {
    let len = pin.len();
    len >= PIN_MIN_LENGTH && len <= PIN_MAX_LENGTH && pin.chars().all(|c| c.is_ascii_digit())
}

// ===== Hashage PIN =====
pub fn hash_pin(pin: &str, salt: &str) -> String {
    // Hash robuste : SHA-256(UQ_PIN_V2:pin:salt)
    let mut hasher = Sha256::new();
    hasher.update(format!("UQ_PIN_V2:{}:{}", pin, salt).as_bytes());
    format!("{:x}", hasher.finalize())
}

/// Hash de l'ANCIEN système (settings.pin_hash, handlers v1 aujourd'hui
/// supprimés) : 1000 itérations SHA-256 de "pin+salt", hexadécimal.
/// Conservé uniquement pour vérifier les PIN hérités — jamais pour en créer.
pub fn hash_pin_legacy(pin: &str, salt: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(format!("{}{}", pin, salt).as_bytes());
    for _ in 0..1000 {
        let mut h = Sha256::new();
        h.update(hasher.finalize());
        hasher = h;
    }
    hex::encode(hasher.finalize())
}

// ====================
// FONCTIONS DB
// ====================

/// Cree la table pin_status si elle n'existe pas
pub fn init_pin_table(conn: &Connection) -> Result<(), String> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS pin_status (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            pin_hash TEXT DEFAULT '',
            pin_enabled INTEGER DEFAULT 0,
            pin_length INTEGER DEFAULT 4,
            modified_at INTEGER DEFAULT 0,
            pin_salt TEXT DEFAULT '',
            attempts INTEGER DEFAULT 0,
            locked_until INTEGER DEFAULT 0,
            created_at INTEGER DEFAULT 0
        )",
        [],
    )
    .map_err(|e| e.to_string())?;

    // Migration : colonne pin_salt explicite (le sel n'est plus déduit
    // de modified_at — un UPDATE tiers ne peut plus casser les PIN).
    let has_salt: bool = conn
        .prepare("PRAGMA table_info(pin_status)")
        .and_then(|mut s| {
            s.query_map([], |r| r.get::<_, String>(1))
                .map(|rows| rows.filter_map(|r| r.ok()).any(|c| c == "pin_salt"))
        })
        .unwrap_or(false);
    if !has_salt {
        let _ = conn.execute("ALTER TABLE pin_status ADD COLUMN pin_salt TEXT DEFAULT ''", []);
    }

    // S'assurer qu'une ligne existe
    conn.execute(
        "INSERT OR IGNORE INTO pin_status (id, created_at) VALUES (1, ?1)",
        params![Utc::now().timestamp()],
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}

/// Recupere le statut actuel du PIN
pub fn get_pin_status(conn: &Connection) -> Result<PinStatus, String> {
    let now = Utc::now().timestamp();

    let result: Result<(i64, i64, i64, i64, i64), _> = conn.query_row(
        "SELECT pin_enabled, modified_at, attempts, locked_until, created_at
         FROM pin_status WHERE id = 1",
        [],
        |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        },
    );

    let (enabled, modified_at, _attempts, locked_until, _created_at) = match result {
        Ok(r) => r,
        Err(_) => return Ok(PinStatus::NotConfigured),
    };

    // 1. Desactive ?
    if enabled == 0 {
        return Ok(PinStatus::NotConfigured);
    }

    // 2. Bloque ?
    if locked_until > now {
        return Ok(PinStatus::Locked {
            minutes_remaining: (locked_until - now) / 60,
        });
    }

    // 3. Cooldown apres modification ?
    // ✅ COOLDOWN DÉSACTIVÉ
    // if modified_at > 0 {
    //     let hours_since = (now - modified_at) / 3600;
    //     if hours_since < COOLDOWN_HOURS {
    //         return Ok(PinStatus::Cooldown {
    //             hours_remaining: COOLDOWN_HOURS - hours_since,
    //         });
    //     }
    // }

    Ok(PinStatus::Ready)
}

/// Configure le PIN (premiere fois ou modification)
pub fn set_pin(conn: &Connection, pin: &str) -> Result<(), String> {
    if !is_valid_pin_format(pin) {
        return Err(format!(
            "PIN invalide : doit faire {} a {} chiffres",
            PIN_MIN_LENGTH, PIN_MAX_LENGTH
        ));
    }

    let now = Utc::now().timestamp();
    // Sel aléatoire réel — il est stocké explicitement dans pin_salt.
    let salt = format!("{:016x}", rand::random::<u64>());
    let hash = hash_pin(pin, &salt);

    conn.execute(
        "UPDATE pin_status
         SET pin_hash = ?1,
             pin_salt = ?2,
             pin_enabled = 1,
             pin_length = ?3,
             modified_at = ?4,
             attempts = 0,
             locked_until = 0
         WHERE id = 1",
        params![hash, salt, pin.len() as i64, now],
    )
    .map_err(|e| e.to_string())?;

    // Un PIN pin_status remplace tout PIN legacy : on purge settings pour
    // qu'un ancien code ne reste pas valide en repli.
    let _ = conn.execute(
        "DELETE FROM settings WHERE key IN ('pin_hash', 'pin_salt', 'pin_enabled')",
        [],
    );

    Ok(())
}

/// Supprime le PIN
pub fn remove_pin(conn: &Connection) -> Result<(), String> {
    conn.execute(
        "UPDATE pin_status
         SET pin_hash = '',
             pin_enabled = 0,
             attempts = 0,
             locked_until = 0
         WHERE id = 1",
        [],
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}

/// Verifie le PIN
pub fn verify_pin(conn: &Connection, pin: &str) -> Result<bool, String> {
    let now = Utc::now().timestamp();

    // Recuperer les infos
    let result: Result<(String, String, i64, i64, i64), _> = conn.query_row(
        "SELECT pin_hash, pin_salt, pin_enabled, modified_at, locked_until
         FROM pin_status WHERE id = 1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
    );

    let (stored_hash, stored_salt, enabled, modified_at, locked_until) = match result {
        Ok(r) => r,
        Err(_) => return Ok(false),
    };

    // PIN desactive ou absent : jamais de verification, jamais de compteur.
    if enabled == 0 || stored_hash.is_empty() {
        return Ok(false);
    }

    // 1. Verifier si bloque
    if locked_until > now {
        return Err("PIN bloque. Attends 15 minutes.".into());
    }

    // 2. Verifier le PIN — sel explicite, fallback derivation legacy
    //    (uq_pin_salt_{modified_at}) pour les PIN crees avant la colonne.
    let salt = if stored_salt.is_empty() {
        format!("uq_pin_salt_{}", modified_at)
    } else {
        stored_salt
    };
    let computed_hash = hash_pin(pin, &salt);

    if computed_hash == stored_hash {
        // Succes : reset attempts
        conn.execute("UPDATE pin_status SET attempts = 0 WHERE id = 1", [])
            .map_err(|e| e.to_string())?;
        Ok(true)
    } else {
        // Echec : increment atomique (RETURNING) — pas de race entre
        // requetes concurrentes qui dépasseraient MAX_ATTEMPTS.
        let new_attempts: i64 = conn
            .query_row(
                "UPDATE pin_status SET attempts = attempts + 1 WHERE id = 1 RETURNING attempts",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);

        if new_attempts >= MAX_ATTEMPTS {
            // Bloquer
            let locked_until = now + (LOCKOUT_MINUTES * 60);
            conn.execute(
                "UPDATE pin_status SET attempts = 0, locked_until = ?1 WHERE id = 1",
                params![locked_until],
            )
            .map_err(|e| e.to_string())?;
            return Err(format!("PIN bloque pendant {} minutes.", LOCKOUT_MINUTES));
        }
        Ok(false) // PIN incorrect
    }
}

// ====================
// PIN LEGACY (settings.pin_hash — ancien algorithme 1000 iterations)
// et detection unifiee « un PIN interne existe-t-il ? »
// ====================

/// Vrai si un PIN legacy est configure dans settings.
pub fn legacy_pin_configured(conn: &Connection) -> bool {
    conn.query_row(
        "SELECT (SELECT COUNT(*) FROM settings WHERE key = 'pin_hash' AND COALESCE(value,'') <> '') > 0
            AND (SELECT COALESCE(value,'false') FROM settings WHERE key = 'pin_enabled') = 'true'",
        [],
        |row| row.get::<_, bool>(0),
    )
    .unwrap_or(false)
}

/// Vrai si pin_status contient un PIN actif.
pub fn pin_manager_configured(conn: &Connection) -> bool {
    conn.query_row(
        "SELECT (COALESCE(pin_hash,'') <> '' AND pin_enabled = 1) FROM pin_status WHERE id = 1",
        [],
        |row| row.get::<_, bool>(0),
    )
    .unwrap_or(false)
}

/// Un PIN interne (coffre) est-il configure, quel que soit le systeme ?
pub fn pin_configured_any(conn: &Connection) -> bool {
    pin_manager_configured(conn) || legacy_pin_configured(conn)
}

/// Verifie un PIN legacy settings avec le BON algorithme (1000 iterations).
/// Appele uniquement quand pin_status n'a pas de PIN — le nouveau systeme
/// prime toujours. Pas de compteur de tentatives (comportement herite).
pub fn verify_legacy_pin(conn: &Connection, uq_number: &str, pin: &str) -> bool {
    let salt: String = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'pin_salt'",
            [],
            |row| row.get(0),
        )
        .unwrap_or_else(|_| format!("uq_pin_{}", uq_number));

    let stored_hash: String = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'pin_hash'",
            [],
            |row| row.get(0),
        )
        .unwrap_or_default();

    !stored_hash.is_empty() && hash_pin_legacy(pin, &salt) == stored_hash
}

/// Verification unifiee du PIN interne : pin_status (avec lockout) puis
/// legacy settings en repli. Ne touche JAMAIS au login_pin_* qui est un
/// systeme separe (PIN de connexion owner, step-login-pin).
///
/// Retourne Ok(false) si aucun PIN interne n'est configure — l'appelant
/// decide alors du repli (login_pin ou accès libre).
pub fn verify_account_pin(
    conn: &Connection,
    uq_number: &str,
    pin: &str,
) -> Result<bool, String> {
    if pin_manager_configured(conn) {
        return verify_pin(conn, pin);
    }
    if legacy_pin_configured(conn) {
        return Ok(verify_legacy_pin(conn, uq_number, pin));
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db_test() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        init_pin_table(&conn).unwrap();
        conn.execute(
            "CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT, updated_at INTEGER)",
            [],
        )
        .unwrap();
        conn
    }

    fn set_legacy_pin(conn: &Connection, uq: &str, pin: &str) {
        let salt = format!("uq_pin_{}", uq);
        let hash = hash_pin_legacy(pin, &salt);
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('pin_hash', ?1)",
            params![hash],
        )
        .unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('pin_enabled', 'true')",
            [],
        )
        .unwrap();
    }

    #[test]
    fn test_valid_format() {
        assert!(is_valid_pin_format("1234"));
        assert!(is_valid_pin_format("123456"));
        assert!(!is_valid_pin_format("123"));
        assert!(!is_valid_pin_format("1234567"));
        assert!(!is_valid_pin_format("abcd"));
    }

    #[test]
    fn test_set_verify_lockout() {
        let conn = db_test();
        assert!(!pin_manager_configured(&conn));
        set_pin(&conn, "4821").unwrap();
        assert!(pin_manager_configured(&conn));
        assert_eq!(verify_pin(&conn, "4821").unwrap(), true);
        assert_eq!(verify_pin(&conn, "9999").unwrap(), false);
        assert_eq!(verify_pin(&conn, "9998").unwrap(), false);
        // 3e échec → lockout
        assert!(verify_pin(&conn, "9997").is_err());
        assert!(verify_pin(&conn, "4821").is_err()); // même le bon PIN est bloqué
    }

    #[test]
    fn test_legacy_pin_verifie_avec_bon_algorithme() {
        let conn = db_test();
        set_legacy_pin(&conn, "UQ-TEST", "7777");
        assert!(legacy_pin_configured(&conn));
        assert!(pin_configured_any(&conn));
        // Le PIN legacy doit vérifier — c'était BUG 1 (mauvais hash)
        assert_eq!(verify_account_pin(&conn, "UQ-TEST", "7777").unwrap(), true);
        assert_eq!(verify_account_pin(&conn, "UQ-TEST", "0000").unwrap(), false);
    }

    #[test]
    fn test_pin_status_prime_sur_legacy_et_purge() {
        let conn = db_test();
        set_legacy_pin(&conn, "UQ-TEST", "7777");
        set_pin(&conn, "1357").unwrap();
        // set_pin purge le legacy
        assert!(!legacy_pin_configured(&conn));
        // Le nouveau PIN passe, l'ancien non
        assert_eq!(verify_account_pin(&conn, "UQ-TEST", "1357").unwrap(), true);
        assert_eq!(verify_account_pin(&conn, "UQ-TEST", "7777").unwrap(), false);
    }

    #[test]
    fn test_pin_desactive_ne_verifie_pas() {
        let conn = db_test();
        set_pin(&conn, "2468").unwrap();
        conn.execute("UPDATE pin_status SET pin_enabled = 0 WHERE id = 1", [])
            .unwrap();
        assert!(!pin_manager_configured(&conn));
        assert_eq!(verify_pin(&conn, "2468").unwrap(), false);
    }
}

// ====================
// VÉRIFIER LE MOT DE PASSE DU COMPTE (uq_index.db)
// ====================
pub fn verify_account_password(uq_number: &str, password: &str) -> bool {
    let idx = crate::uq_index::UqIndex::shared("uq_index.db");
    match idx.get_account(uq_number) {
        Some(info) => {
            let email = info.get("uq_email").and_then(|v| v.as_str()).unwrap_or("");
            idx.verify_credentials(uq_number, email, password).is_some()
        }
        None => false,
    }
}
