// Handlers GeoLock — /api/geo/* et /api/otp/* (spec ACCOUNT_V2_SPEC.md)

use actix_web::{web, HttpResponse};
use serde_json::json;

/// GET /api/geo/countries — pays ouverts + policies.
pub async fn geo_countries() -> HttpResponse {
    let g = crate::geo_lock::conn();
    let c = g.as_ref().unwrap();
    let rows = c
        .prepare(
            "SELECT country_code, country_code_2, name_fr, enabled, age_majority,
                    age_min_service, accepted_documents, phone_prefix,
                    is_fcfa, fcfa_zone, region_level, region_label_fr
             FROM country_policy WHERE enabled=1 ORDER BY name_fr",
        )
        .ok()
        .map(|mut st| {
            st.query_map([], |r| {
                Ok(json!({
                    "code": r.get::<_, String>(0)?,
                    "code2": r.get::<_, String>(1)?,
                    "nom": r.get::<_, String>(2)?,
                    "enabled": r.get::<_, i64>(3)? == 1,
                    "age_majority": r.get::<_, i64>(4)?,
                    "age_min": r.get::<_, i64>(5)?,
                    "documents": serde_json::from_str::<serde_json::Value>(
                        &r.get::<_, String>(6)?
                    ).unwrap_or(json!([])),
                    "phone_prefix": r.get::<_, String>(7)?,
                    "is_fcfa": r.get::<_, i64>(8)? == 1,
                    "fcfa_zone": r.get::<_, Option<String>>(9)?,
                    "region_level": r.get::<_, String>(10)?,
                    "region_label_fr": r.get::<_, String>(11)?,
                }))
            })
            .map(|it| it.filter_map(|r| r.ok()).collect::<Vec<_>>())
            .unwrap_or_default()
        })
        .unwrap_or_default();
    HttpResponse::Ok().json(json!({"status": "success", "pays": rows}))
}

/// GET /api/geo/regions?country=CMR — niveau parent selon country_policy
/// (region_level = 'region' pour le Cameroun, 'province' pour la RDC/Tchad).
/// Les clients appellent toujours /regions ; le backend choisit le bon niveau.
pub async fn geo_regions(q: web::Query<std::collections::HashMap<String, String>>) -> HttpResponse {
    let pays = q.get("country").cloned().unwrap_or_default();
    if !crate::geo_lock::country_is_enabled(&pays) {
        return HttpResponse::BadRequest().json(json!({
            "status": "error", "raison": "pays_ferme"
        }));
    }
    let policy = crate::geo_lock::pays_enabled(&pays);
    let level = policy
        .as_ref()
        .and_then(|p| p["region_level"].as_str())
        .unwrap_or("region");
    let parents = if level == "province" {
        crate::geo_lock::provinces(&pays)
    } else {
        crate::geo_lock::regions(&pays)
    };
    HttpResponse::Ok().json(json!({
        "status": "success",
        "region_level": level,
        "region_label_fr": policy.as_ref().and_then(|p| p["region_label_fr"].as_str()),
        "regions": parents,
    }))
}

/// GET /api/geo/provinces?country=COD
pub async fn geo_provinces(
    q: web::Query<std::collections::HashMap<String, String>>,
) -> HttpResponse {
    let pays = q.get("country").cloned().unwrap_or_default();
    if !crate::geo_lock::country_is_enabled(&pays) {
        return HttpResponse::BadRequest().json(json!({
            "status": "error", "raison": "pays_ferme"
        }));
    }
    HttpResponse::Ok().json(json!({
        "status": "success",
        "provinces": crate::geo_lock::provinces(&pays),
    }))
}

/// GET /api/geo/cities?region_id=12 (province_id retained for compatibility)
pub async fn geo_cities(q: web::Query<std::collections::HashMap<String, String>>) -> HttpResponse {
    let pid: i64 = q
        .get("region_id")
        .or_else(|| q.get("province_id"))
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    if pid <= 0 {
        return HttpResponse::BadRequest().json(json!({
            "status": "error", "raison": "province_id_requis"
        }));
    }
    if !crate::geo_lock::geo_parent_enabled(pid) {
        return HttpResponse::BadRequest().json(json!({
            "status": "error", "raison": "region_invalide"
        }));
    }
    HttpResponse::Ok().json(json!({
        "status": "success",
        "villes": crate::geo_lock::villes(pid),
    }))
}

/// POST /api/otp/send — envoi OTP phase 1.
/// Verrouille : pays de residence + unicite du telephone (identity_lock).
pub async fn otp_send(body: web::Json<serde_json::Value>) -> HttpResponse {
    let telephone = body
        .get("telephone")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let pays = body
        .get("pays_residence")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_uppercase();

    if telephone.is_empty() || pays.is_empty() {
        return HttpResponse::BadRequest().json(json!({
            "status": "error", "raison": "telephone_et_pays_requis"
        }));
    }

    // 1. Valider le numero pour le pays de residence (prefixe + iso)
    let (e164, _iso2) = match crate::geo_lock::valider_telephone_pays(&pays, &telephone) {
        Ok(v) => v,
        Err(r) => {
            return HttpResponse::BadRequest().json(json!({
                "status": "error", "raison": r
            }))
        }
    };

    // 2. Unicite dure : le numero ne doit pas etre deja verrouille
    if let Some(uq) = crate::geo_lock::telephone_deja_utilise(&e164) {
        return HttpResponse::Conflict().json(json!({
            "status": "error",
            "raison": "telephone_deja_utilise",
            "message": "Ce numéro est déjà associé à un compte UQ.",
            "uq": uq,
        }));
    }

    // 3. Delegue a la machine a etats OTP existante (challenge)
    //    — l'app connait deja le pays qu'elle a envoye.
    crate::verify_routes::verify_challenge(web::Json(json!({
        "portee": "telephone",
        "valeur": e164,
    })))
    .await
}

/// POST /api/otp/verify — confirmation du code → jeton de preuve.
/// Delegue a /api/verify/confirm existant.
pub async fn otp_verify(body: web::Json<serde_json::Value>) -> HttpResponse {
    crate::verify_routes::verify_confirm(body).await
}
