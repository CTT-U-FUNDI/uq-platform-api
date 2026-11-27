// ====================
// INVOICE STORE — Écriture des factures BORB
// ====================
// Une facture est créée à chaque mouvement BORB confirmé :
//   - virement wallet  → type "virement"
//   - libération escrow P2P → type "escrow_p2p"
// INSERT OR IGNORE sur invoice_id → idempotent, jamais de doublon.
// Best-effort : un échec d'écriture ne doit JAMAIS faire échouer
// la transaction financière déjà commitée.

use rusqlite::{params, Connection};

/// Enregistre une facture dans uq_index.db. Ne retourne rien :
/// les erreurs sont loguées, pas propagées.
#[allow(clippy::too_many_arguments)]
pub fn enregistrer(
    invoice_id: &str,
    tx_id: &str,
    kind: &str,
    description: Option<&str>,
    from_user: Option<&str>,
    to_user: Option<&str>,
    amount_borb: f64,
    fee_borb: f64,
    signature: Option<&str>,
    tx_hash: Option<&str>,
    created_at: i64,
) {
    if let Err(e) = tenter_enregistrer(
        invoice_id, tx_id, kind, description, from_user, to_user,
        amount_borb, fee_borb, signature, tx_hash, created_at,
    ) {
        eprintln!("⚠️  Facture {} non enregistrée : {}", invoice_id, e);
    }
}

fn tenter_enregistrer(
    invoice_id: &str,
    tx_id: &str,
    kind: &str,
    description: Option<&str>,
    from_user: Option<&str>,
    to_user: Option<&str>,
    amount_borb: f64,
    fee_borb: f64,
    signature: Option<&str>,
    tx_hash: Option<&str>,
    created_at: i64,
) -> Result<(), String> {
    let conn = Connection::open("uq_index.db").map_err(|e| e.to_string())?;

    // Même définition que db/schema.rs — IF NOT EXISTS rend l'appel
    // idempotent même si le schéma complet n'a pas encore été appliqué.
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS invoices (
            id INTEGER PRIMARY KEY,
            invoice_id TEXT UNIQUE NOT NULL,
            tx_id TEXT NOT NULL,
            created_at INTEGER DEFAULT (strftime('%s', 'now')),
            confirmed_at INTEGER,
            signature TEXT,
            tx_hash TEXT,
            block_number INTEGER,
            fee_borb REAL DEFAULT 0,
            fee_usd REAL DEFAULT 0,
            fee_type TEXT,
            rate_at_tx REAL NOT NULL,
            rate_source TEXT DEFAULT 'blockchain',
            amount_borb REAL NOT NULL,
            amount_usd REAL NOT NULL,
            total_debited_borb REAL,
            total_received_borb REAL,
            type TEXT NOT NULL,
            description TEXT,
            from_user TEXT,
            to_user TEXT,
            from_name TEXT,
            to_name TEXT,
            pdf_path TEXT,
            pdf_hash TEXT,
            status TEXT DEFAULT 'confirmed'
        );",
    )
    .map_err(|e| e.to_string())?;

    // Contre-valeur USD : uniquement si un prix BORB est réellement réglé.
    // Sans prix, on écrit 0.0 — jamais de « 1 BORB = 1 USD » inventé.
    let prix = crate::public_routes::prix_borb_usd();
    let amount_usd = prix.map(|p| amount_borb * p).unwrap_or(0.0);
    let rate = prix.unwrap_or(0.0);
    let rate_source = if prix.is_some() { "oracle" } else { "non_regle" };

    conn.execute(
        "INSERT OR IGNORE INTO invoices
            (invoice_id, tx_id, created_at, confirmed_at, signature, tx_hash,
             fee_borb, fee_usd, rate_at_tx, rate_source,
             amount_borb, amount_usd,
             total_debited_borb, total_received_borb,
             type, description, from_user, to_user, status)
         VALUES (?1, ?2, ?3, ?3, ?4, ?5, ?6, 0.0, ?7, ?8,
                 ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, 'confirmed')",
        params![
            invoice_id,
            tx_id,
            created_at,
            signature,
            tx_hash,
            fee_borb,
            rate,
            rate_source,
            amount_borb,
            amount_usd,
            Some(amount_borb + fee_borb),
            Some(amount_borb),
            kind,
            description,
            from_user,
            to_user,
        ],
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}
