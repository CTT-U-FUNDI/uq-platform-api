// ============================================================
// HANDLER RECOMMANDATION — le moteur vit dans uq_vault_lib
// ============================================================
// uq_vault::moteur_reco = LA formule unique, partagée avec
// l'APK via libuq_vault.so (uq_reco_json). Ce fichier ne fait
// que : authentifier, charger les recherches enregistrées,
// calculer les signaux d'intérêt (SQL) et appeler le moteur.
// ============================================================

use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::{json, Value};
use std::collections::HashMap;

use crate::database::Database;
use uq_vault::moteur_reco::{analyser_texte, depuis_json, fusionner, recommander, Criteres, Options};

/// GET /api/zando/items/recommandes
/// ?lat=&lon=  position utilisateur (modulateur de proximité)
/// ?limite=    nb max d'items (défaut 30)
/// ?recherche= recherche ponctuelle (fusionnée aux enregistrées)
/// ?criteres=  JSON structuré {categorie,prix_min,prix_max,...}
/// ?mots_cles= texte libre complémentaire
/// ?rayon_km=  rayon de zone explicite
pub async fn recommande(
    req: HttpRequest,
    query: web::Query<HashMap<String, String>>,
) -> HttpResponse {
    let claims = match crate::auth_guard::exiger_auth(&req) {
        Ok(c) => c,
        Err(r) => return r,
    };

    let db = Database::shared("uq_platform_db.json");
    let Ok(conn) = db.conn() else {
        return HttpResponse::InternalServerError().json(json!({"status":"error"}));
    };

    // ===== CRITÈRES : recherches enregistrées (non expirées) =====
    let maintenant = chrono::Utc::now().timestamp();
    let mut criteres = Criteres::default();
    let recherches: Vec<String> = conn
        .prepare(
            "SELECT recherche FROM demandes WHERE uq = ?1 AND expire_at > ?2 ORDER BY created_at DESC LIMIT 10",
        )
        .ok()
        .and_then(|mut st| {
            st.query_map(rusqlite::params![claims.sub, maintenant], |row| {
                row.get::<_, String>(0)
            })
            .ok()
            .map(|rows| rows.flatten().collect())
        })
        .unwrap_or_default();
    for r in &recherches {
        criteres = fusionner(criteres, analyser_texte(r));
    }

    // ===== + recherche ponctuelle / critères JSON explicites =====
    if let Some(r) = query.get("recherche") {
        criteres = fusionner(criteres, analyser_texte(r));
    }
    if let Some(cj) = query.get("criteres") {
        if let Ok(v) = serde_json::from_str::<Value>(cj) {
            criteres = fusionner(criteres, depuis_json(&v));
        }
    }
    if let Some(kw) = query.get("mots_cles") {
        criteres = fusionner(criteres, analyser_texte(kw));
    }
    if let Some(rayon) = query.get("rayon_km").and_then(|v| v.parse::<f64>().ok()) {
        criteres.rayon_km = Some(rayon);
    }

    // ===== POSITION =====
    let user_lat = query.get("lat").and_then(|v| v.parse::<f64>().ok());
    let user_lon = query.get("lon").and_then(|v| v.parse::<f64>().ok());
    let limite: usize = query
        .get("limite")
        .and_then(|v| v.parse().ok())
        .unwrap_or(30)
        .clamp(1, 100);

    // ===== ÉLÉMENTS publiables =====
    let mut items = db.get_all_shop_items();
    items.retain(|it| {
        if it.get("published").and_then(|v| v.as_bool()) == Some(false) {
            return false;
        }
        if it.get("sold").and_then(|v| v.as_bool()) == Some(true) {
            return false;
        }
        true
    });

    // ===== SIGNALS D'INTÉRÊT (SQL → maps pour le moteur) =====
    let mut opts = Options {
        user_lat,
        user_lon,
        ..Default::default()
    };
    if let Ok(mut st) = conn.prepare(
        "SELECT item_id, type, COUNT(*) FROM item_interactions
         WHERE UPPER(user_id) = UPPER(?1) GROUP BY item_id, type",
    ) {
        let shop_of: HashMap<String, String> = items
            .iter()
            .filter_map(|it| {
                Some((
                    it.get("id")?.as_str()?.to_string(),
                    it.get("shop_id")?.as_str()?.to_string(),
                ))
            })
            .collect();
        if let Ok(rows) = st.query_map(rusqlite::params![claims.sub], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
            ))
        }) {
            for row in rows.flatten() {
                let (item_id, kind, n) = row;
                let poids = match kind.as_str() {
                    "like" => 3.0,
                    "view" => 0.3,
                    _ => 0.1,
                };
                let score = poids * n as f64;
                *opts.interet_par_item.entry(item_id.clone()).or_insert(0.0) += score;
                if let Some(shop) = shop_of.get(&item_id) {
                    *opts.interet_par_shop.entry(shop.clone()).or_insert(0.0) += score;
                }
            }
        }
    }

    // ===== LE MOTEUR PARTAGÉ =====
    let resultat = recommander(&items, &criteres, &opts);
    let mut items_out = resultat.items;
    items_out.truncate(limite);

    // ===== EXPLICATION GLOBALE (honnête sur l'élargissement) =====
    let sans_criteres = criteres.mots_cles.is_empty()
        && criteres.categorie.is_none()
        && criteres.prix_min.is_none()
        && criteres.prix_max.is_none()
        && criteres.qualite_min.is_none();
    let explication = if sans_criteres {
        "Aucune recherche enregistrée — voici les créations les plus pertinentes pour toi.".to_string()
    } else if resultat.nb_exacts == 0 && resultat.elargi != "non" {
        format!(
            "Aucun élément ne coche tous tes critères — élargissement ({}) appliqué, les manques sont indiqués sur chaque carte.",
            resultat.elargi
        )
    } else if resultat.elargi != "non" {
        format!(
            "Critères assouplis ({}) pour trouver assez de résultats — les écarts sont signalés sur chaque carte.",
            resultat.elargi
        )
    } else {
        format!(
            "{} création{} correspondent à tes critères de recherche.",
            resultat.nb_exacts,
            if resultat.nb_exacts > 1 { "s" } else { "" }
        )
    };

    HttpResponse::Ok().json(json!({
        "status": "success",
        "items": items_out,
        "total": items_out.len(),
        "criteres": resultat.criteres,
        "elargi": resultat.elargi,
        "explication": explication,
    }))
}
