// ====================
// ROUTES — Routes HTTP pour les reçus
// ====================

use actix_web::{web, HttpResponse, Responder};
use serde_json::json;

use super::{embed, generator, treasury_key, verifier, ReceiptData};

/// GET /api/transactions/{id}/receipt.png
/// Génère et retourne le reçu PNG d'une transaction
pub async fn get_receipt_png(path: web::Path<(String, i64)>) -> impl Responder {
    let (uq_number, tx_id) = path.into_inner();

    // 1. Ouvrir la DB du compte
    let db_path = format!(
        "data/users/{}.db",
        uq_number.replace("-", "_").to_lowercase()
    );

    if !std::path::Path::new(&db_path).exists() {
        return HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Compte introuvable"
        }));
    }

    let conn = match rusqlite::Connection::open(&db_path) {
        Ok(c) => c,
        Err(e) => {
            return HttpResponse::InternalServerError().json(json!({
                "status": "error",
                "message": format!("DB error: {}", e)
            }))
        }
    };

    // 2. Récupérer la transaction
    let result: Result<
        (
            String,
            i64,
            i64,
            String,
            String,
            i64,
            String,
            String,
            String,
            String,
        ),
        _,
    > = conn.query_row(
        "SELECT tx_type, amount, fee, counterparty, memo, created_at,
                COALESCE(sender_uq, ''), COALESCE(recipient_uq, ''),
                COALESCE(reference, ''), COALESCE(device, '')
         FROM transactions WHERE id = ?1",
        rusqlite::params![tx_id],
        |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
                row.get(7)?,
                row.get(8)?,
                row.get(9)?,
            ))
        },
    );

    let (
        tx_type,
        amount,
        fee,
        counterparty,
        memo,
        created_at,
        sender_uq,
        recipient_uq,
        reference,
        device,
    ) = match result {
        Ok(r) => r,
        Err(e) => {
            return HttpResponse::NotFound().json(json!({
                "status": "error",
                "message": format!("Transaction {} introuvable: {}", tx_id, e)
            }))
        }
    };

    // 3. Charger le cadenas du sender
    let sender_cadenas = conn
        .query_row(
            "SELECT hash_transforme FROM cadenas_verification WHERE id = 1",
            [],
            |row| row.get::<_, String>(0),
        )
        .unwrap_or_else(|_| "NON_POSE".to_string());

    // 4. Construire les données du reçu
    // Contre-valeur USD : le prix réellement réglé par le régulateur. Sans
    // prix réglé, le reçu n'imprime aucune équivalence et aucun « taux 1.0 » —
    // ces deux lignes affirmaient « 1 BORB = 1 USD » sans aucune observation.
    let prix_borb = crate::public_routes::prix_borb_usd();
    let amount_borb = amount as f64 / 100.0;
    let receipt_data = ReceiptData {
        reference: if reference.is_empty() {
            format!("UQ-TX-{}", tx_id)
        } else {
            reference
        },
        tx_hash: memo.clone(),
        sender_uq: sender_uq.clone(),
        sender_display: sender_uq.clone(),
        sender_cadenas,
        sender_ip: "unknown".to_string(),
        recipient_uq: recipient_uq.clone(),
        recipient_display: recipient_uq.clone(),
        amount_borb,
        amount_usd: prix_borb.map(|p| amount_borb * p),
        fee_borb: fee as f64 / 100.0,
        taux_usd: match prix_borb {
            Some(p) => format!("{:.6}", p),
            None => "non réglé".to_string(),
        },
        device,
        os: "".to_string(),
        browser: "".to_string(),
        created_at,
        signature: memo.clone(),
        public_key: "".to_string(),
        status: "success".to_string(),
    };

    // 5. Générer le PNG
    let png_bytes = match generator::receipt_to_png_bytes(&receipt_data) {
        Ok(b) => b,
        Err(e) => {
            return HttpResponse::InternalServerError().json(json!({
                "status": "error",
                "message": format!("Génération PNG: {}", e)
            }))
        }
    };

    // 6. Embarquer les métadonnées signées
    let signed_png = match embed::embed_receipt_metadata(&png_bytes, &receipt_data) {
        Ok(b) => b,
        Err(e) => {
            return HttpResponse::InternalServerError().json(json!({
                "status": "error",
                "message": format!("Embed: {}", e)
            }))
        }
    };

    // 7. Retourner le PNG
    HttpResponse::Ok()
        .content_type("image/png")
        .insert_header((
            "Content-Disposition",
            format!("attachment; filename=\"receipt-{}.png\"", tx_id),
        ))
        .body(signed_png)
}

/// GET /api/verify/receipt/{hash}
/// Un hash seul ne suffit pas à vérifier un reçu : les métadonnées
/// signées vivent dans le PNG. On redirige vers la vraie méthode.
pub async fn verify_receipt_json(path: web::Path<String>) -> impl Responder {
    let hash = path.into_inner();

    HttpResponse::BadRequest().json(json!({
        "status": "error",
        "code": "PNG_REQUIS",
        "message": "La vérification exige le fichier PNG du reçu (métadonnées signées embarquées).",
        "hash_recu": hash,
        "comment_verifier": "POST /api/verify/receipt avec le PNG en body (application/octet-stream)"
    }))
}

/// POST /api/verify/receipt
/// Vérifie un reçu PNG : le body est le fichier image lui-même.
pub async fn verify_receipt_upload(body: web::Bytes) -> impl Responder {
    // Garde-fou : un PNG de reçu fait quelques centaines de Ko.
    // 20 Mo laisse de la marge sans ouvrir la porte à l'abus.
    if body.is_empty() || body.len() > 20 * 1024 * 1024 {
        return HttpResponse::BadRequest().json(json!({
            "status": "error",
            "code": "PNG_INVALIDE",
            "message": "Envoyez le fichier PNG du reçu en body brut (max 20 Mo)."
        }));
    }

    // Garde-fouPNG : on vérifie la signature PNG avant de parser les chunks.
    if body.len() < 8 || &body[..8] != b"\x89PNG\r\n\x1a\n" {
        return HttpResponse::BadRequest().json(json!({
            "status": "error",
            "code": "PAS_UN_PNG",
            "message": "Le fichier envoyé n'est pas un PNG."
        }));
    }

    let result = verifier::verify_receipt_png(&body);
    HttpResponse::Ok().json(json!({
        "status": if result.valid { "success" } else { "error" },
        "valid": result.valid,
        "error": result.error,
        "verified_at": result.verified_at,
        "receipt": result.data,
    }))
}

/// GET /verify/{hash} — et /verify
/// Page HTML de vérification : l'utilisateur dépose son PNG,
/// le navigateur l'envoie à POST /api/verify/receipt.
pub async fn verify_receipt_html(path: web::Path<String>) -> impl Responder {
    let hash = path.into_inner();

    let html = format!(
        r#"<!DOCTYPE html>
<html lang="fr">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>Vérification de reçu UQ</title>
    <style>
        body {{
            background: #0A0A0F;
            color: #FFFFFF;
            font-family: -apple-system, sans-serif;
            display: flex;
            justify-content: center;
            align-items: flex-start;
            min-height: 100vh;
            margin: 0;
            padding: 24px;
        }}
        .card {{
            background: #1A1A24;
            padding: 32px;
            border-radius: 20px;
            border: 1px solid #2A2A38;
            max-width: 560px;
            width: 100%;
        }}
        h1 {{ color: #FFD700; margin-top: 0; }}
        .hash {{
            font-family: monospace;
            background: #252533;
            padding: 10px;
            border-radius: 8px;
            margin: 12px 0;
            word-break: break-all;
            font-size: 12px;
            color: #8E8E9A;
        }}
        input[type=file] {{ width: 100%; margin: 16px 0; }}
        button {{
            background: #FFD700; color: #0A0A0F; border: 0;
            padding: 12px 24px; border-radius: 10px;
            font-weight: 700; cursor: pointer; width: 100%;
        }}
        button:disabled {{ opacity: .5; cursor: wait; }}
        #resultat {{ margin-top: 20px; display: none; }}
        .ok {{ border-left: 4px solid #34D399; }}
        .ko {{ border-left: 4px solid #F87171; }}
        .info {{ background: #252533; padding: 12px; border-radius: 8px;
                 font-size: 13px; line-height: 1.6; }}
        .info b {{ color: #FFD700; }}
    </style>
</head>
<body>
    <div class="card">
        <h1>🔍 Vérification de reçu UQ</h1>
        <p style="color:#8E8E9A;font-size:14px">
            Déposez le fichier PNG du reçu. Sa signature Ed25519 et son
            empreinte SHA-256 seront vérifiés par le Trésor UQ.
        </p>
        <div class="hash">Référence : {}</div>
        <input type="file" id="png" accept="image/png,.png">
        <button id="verifier" onclick="verifier()">Vérifier le reçu</button>
        <div id="resultat"></div>
        <p style="color:#8E8E9A;font-size:12px;margin-top:24px">
            UQ Platform — Reçus signés Ed25519, infalsifiables.
        </p>
    </div>
    <script>
    async function verifier() {{
        const input = document.getElementById('png');
        const res = document.getElementById('resultat');
        const btn = document.getElementById('verifier');
        if (!input.files.length) {{
            res.style.display = 'block';
            res.className = 'ko info';
            res.textContent = 'Choisissez d\'abord un fichier PNG.';
            return;
        }}
        btn.disabled = true;
        res.style.display = 'block';
        res.className = 'info';
        res.textContent = 'Vérification en cours…';
        try {{
            const r = await fetch('/api/verify/receipt', {{
                method: 'POST',
                headers: {{ 'Content-Type': 'application/octet-stream' }},
                body: input.files[0]
            }});
            const j = await r.json();
            if (j.valid) {{
                const d = j.receipt || {{}};
                res.className = 'ok info';
                res.innerHTML =
                    '<b>✅ REÇU AUTHENTIQUE</b><br>' +
                    'Référence : ' + (d.reference || '—') + '<br>' +
                    'De : ' + (d.sender_display || d.sender_uq || '—') +
                    ' → À : ' + (d.recipient_display || d.recipient_uq || '—') + '<br>' +
                    'Montant : ' + (d.amount_borb != null ? d.amount_borb : '—') + ' BORB' +
                    (d.amount_usd != null ? ' (' + d.amount_usd.toFixed(2) + ' USD)' : '') + '<br>' +
                    'Statut : ' + (d.status || '—') + '<br>' +
                    'Vérifié le : ' + new Date(j.verified_at * 1000).toLocaleString('fr-FR');
            }} else {{
                res.className = 'ko info';
                res.innerHTML = '<b>❌ REÇU INVALIDE</b><br>' +
                    (j.error || 'Signature ou empreinte incorrecte — le reçu a pu être modifié.');
            }}
        }} catch (e) {{
            res.className = 'ko info';
            res.textContent = 'Erreur réseau : ' + e.message;
        }} finally {{
            btn.disabled = false;
        }}
    }}
    </script>
</body>
</html>"#,
        hash
    );

    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(html)
}
