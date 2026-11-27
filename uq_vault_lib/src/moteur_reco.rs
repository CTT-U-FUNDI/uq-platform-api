// ============================================================
// MOTEUR DE RECOMMANDATION UQ — VERSION PARTAGÉE
// ============================================================
// UN SEUL MOTEUR, DEUX DÉPLOIEMENTS :
//   • serveur  : uq_platform_bin l'appelle via ce crate
//   • APK      : libuq_vault.so l'expose en FFI (uq_reco_json)
//
// Principe : les DÉTAILS DE LA RECHERCHE passent avant tout.
// Filtre par critères cochés (sujet, catégorie, prix, qualité),
// tri par intérêt / qualité / prix bas — la distance module la
// priorité locale sans jamais bloquer. Élargissement progressif
// avec explication de ce qui manque.
// ============================================================

use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

// ------------------------------------------------------------
// CRITÈRES
// ------------------------------------------------------------

/// Critères extraits d'une recherche (texte libre ou JSON).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Criteres {
    pub mots_cles: Vec<String>,
    pub categorie: Option<String>,
    pub prix_min: Option<f64>,
    pub prix_max: Option<f64>,
    pub rayon_km: Option<f64>,
    pub qualite_min: Option<f64>,
}

fn normaliser(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Extrait les bornes de prix : « entre X et Y », « moins de N »,
/// « max N », « au moins N », « N FC ».
fn extraire_prix(texte: &str) -> (Option<f64>, Option<f64>, String) {
    let mut min = None;
    let mut max = None;
    let mut reste = texte.to_string();

    let re_entre = regex::Regex::new(
        r"(?i)entre\s+(\d[\d\s.,]*)\s*(?:fc|usd|borb)?\s+et\s+(\d[\d\s.,]*)",
    )
    .unwrap();
    if let Some(c) = re_entre.captures(&reste) {
        let a: f64 = c[1].replace([' ', ','], "").parse().unwrap_or(0.0);
        let b: f64 = c[2].replace([' ', ','], "").parse().unwrap_or(0.0);
        if a > 0.0 && b > a {
            min = Some(a);
            max = Some(b);
        }
        reste = re_entre.replace(&reste, " ").to_string();
    }

    let re_max = regex::Regex::new(
        r"(?i)(?:moins\s+de|jusqu['’]?\s*a|maximum|max|inferieur|inférieur|<)\s*(?:a|à|de)?\s*(\d[\d\s.,]*)",
    )
    .unwrap();
    if let Some(c) = re_max.captures(&reste) {
        let v: f64 = c[1].replace([' ', ','], "").parse().unwrap_or(0.0);
        if v > 0.0 {
            max = Some(match max {
                Some(m) => m.min(v),
                None => v,
            });
        }
        reste = re_max.replace(&reste, " ").to_string();
    }

    let re_min = regex::Regex::new(
        r"(?i)(?:au\s+moins|minimum|min|plus\s+de|>)\s*(?:de|a|à)?\s*(\d[\d\s.,]*)",
    )
    .unwrap();
    if let Some(c) = re_min.captures(&reste) {
        let v: f64 = c[1].replace([' ', ','], "").parse().unwrap_or(0.0);
        if v > 0.0 {
            min = Some(match min {
                Some(m) => m.max(v),
                None => v,
            });
        }
        reste = re_min.replace(&reste, " ").to_string();
    }

    let re_prix_seul = regex::Regex::new(r"(?i)\b\d[\d\s.,]*\s*(?:fc|usd|borb)\b").unwrap();
    reste = re_prix_seul.replace_all(&reste, " ").to_string();

    (min, max, reste)
}

/// Analyse un texte de recherche en critères structurés.
pub fn analyser_texte(recherche: &str) -> Criteres {
    let (prix_min, prix_max, reste) = extraire_prix(&recherche.to_lowercase());
    let mut mots = Vec::new();
    let mut vus = HashSet::new();
    for mot in normaliser(&reste)
        .split_whitespace()
        .filter(|w| w.len() >= 3 && w.chars().any(|c| c.is_alphabetic()))
    {
        if vus.insert(mot.to_string()) {
            mots.push(mot.to_string());
        }
        if mots.len() >= 12 {
            break;
        }
    }
    Criteres {
        mots_cles: mots,
        prix_min,
        prix_max,
        ..Default::default()
    }
}

/// Fusionne plusieurs recherches : union des mots-clés, bornes
/// de prix les plus restrictives.
pub fn fusionner(mut a: Criteres, b: Criteres) -> Criteres {
    let mut vus: HashSet<String> = a.mots_cles.iter().cloned().collect();
    for m in b.mots_cles {
        if vus.insert(m.clone()) {
            a.mots_cles.push(m);
        }
    }
    a.mots_cles.truncate(16);
    a.prix_min = match (a.prix_min, b.prix_min) {
        (Some(x), Some(y)) => Some(x.max(y)),
        (x, y) => x.or(y),
    };
    a.prix_max = match (a.prix_max, b.prix_max) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (x, y) => x.or(y),
    };
    if a.categorie.is_none() {
        a.categorie = b.categorie;
    }
    if a.rayon_km.is_none() {
        a.rayon_km = b.rayon_km;
    }
    if a.qualite_min.is_none() {
        a.qualite_min = b.qualite_min;
    }
    a
}

/// Critères depuis un JSON structuré (future UI à cases cochées).
pub fn depuis_json(v: &Value) -> Criteres {
    let mut c = Criteres::default();
    if let Some(m) = v.get("categorie").and_then(|x| x.as_str()) {
        let m = normaliser(m);
        if !m.is_empty() {
            c.categorie = Some(m);
        }
    }
    c.prix_min = v.get("prix_min").and_then(|x| x.as_f64());
    c.prix_max = v.get("prix_max").and_then(|x| x.as_f64());
    c.rayon_km = v.get("rayon_km").and_then(|x| x.as_f64());
    c.qualite_min = v.get("qualite_min").and_then(|x| x.as_f64());
    if let Some(mots) = v.get("mots_cles").and_then(|x| x.as_array()) {
        let mut vus = HashSet::new();
        for m in mots.iter().filter_map(|x| x.as_str()) {
            let m = normaliser(m);
            if !m.is_empty() && vus.insert(m.clone()) {
                c.mots_cles.push(m);
            }
        }
        c.mots_cles.truncate(16);
    }
    if let Some(kw) = v.get("mots_cles_texte").and_then(|x| x.as_str()) {
        c = fusionner(c, analyser_texte(kw));
    }
    c
}

// ------------------------------------------------------------
// ÉVALUATION D'UN ÉLÉMENT
// ------------------------------------------------------------

#[derive(Debug, Clone, serde::Serialize)]
pub struct Evaluation {
    pub correspondance: f64,
    pub remplis: Vec<String>,
    pub manquants: Vec<String>,
    pub detail: String,
    pub distance_km: Option<f64>,
}

fn texte_item(it: &Value) -> String {
    let mut t = String::new();
    for k in ["title", "subtitle", "description", "category", "type_produit", "type"] {
        if let Some(s) = it.get(k).and_then(|v| v.as_str()) {
            t.push(' ');
            t.push_str(s);
        }
    }
    normaliser(&t)
}

fn prix_item(it: &Value) -> Option<f64> {
    it.get("price_usd")
        .and_then(|v| v.as_f64())
        .filter(|p| *p > 0.0)
        .or_else(|| {
            it.get("price_borb")
                .and_then(|v| v.as_f64())
                .filter(|p| *p > 0.0)
        })
}

fn distance_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    const R: f64 = 6371.0;
    let dlat = (lat2 - lat1).to_radians();
    let dlon = (lon2 - lon1).to_radians();
    let a = (dlat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (dlon / 2.0).sin().powi(2);
    2.0 * R * a.sqrt().asin()
}

/// Évalue un élément contre les critères (prix_actif/mots_actifs
/// permettent l'élargissement progressif).
pub fn evaluer(
    it: &Value,
    c: &Criteres,
    prix_actif: bool,
    mots_actifs: bool,
    user_lat: Option<f64>,
    user_lon: Option<f64>,
) -> Evaluation {
    let mut remplis = Vec::new();
    let mut manquants = Vec::new();
    let mut total = 0u32;
    let mut ok = 0u32;

    // --- SUJET : les mots-clés de la recherche ---
    if mots_actifs && !c.mots_cles.is_empty() {
        total += 1;
        let hay = texte_item(it);
        let trouves: Vec<&String> = c
            .mots_cles
            .iter()
            .filter(|m| hay.contains(m.as_str()))
            .collect();
        let seuil = ((c.mots_cles.len() as f64) * 0.5).ceil() as usize;
        if trouves.len() >= seuil.max(1) {
            ok += 1;
            remplis.push(format!("sujet ({}/{} mots)", trouves.len(), c.mots_cles.len()));
        } else {
            let manq: Vec<&str> = c
                .mots_cles
                .iter()
                .filter(|m| !trouves.contains(m))
                .map(|s| s.as_str())
                .collect();
            manquants.push(format!("sujet hors critères ({})", manq.join(", ")));
        }
    }

    // --- CATÉGORIE ---
    if let Some(cat) = &c.categorie {
        total += 1;
        let item_cat = normaliser(
            it.get("category")
                .and_then(|v| v.as_str())
                .or_else(|| it.get("type_produit").and_then(|v| v.as_str()))
                .unwrap_or(""),
        );
        if item_cat.contains(cat.as_str()) || cat.contains(&item_cat) {
            ok += 1;
            remplis.push("catégorie".to_string());
        } else {
            manquants.push(format!("catégorie « {} »", cat));
        }
    }

    // --- PRIX ---
    if prix_actif && (c.prix_min.is_some() || c.prix_max.is_some()) {
        total += 1;
        match prix_item(it) {
            Some(p) => {
                let dans_min = c.prix_min.map(|m| p >= m).unwrap_or(true);
                let dans_max = c.prix_max.map(|m| p <= m).unwrap_or(true);
                if dans_min && dans_max {
                    ok += 1;
                    remplis.push("prix".to_string());
                } else {
                    let msg = if !dans_max {
                        format!("prix au-dessus de {}", c.prix_max.unwrap())
                    } else if !dans_min {
                        format!("prix en dessous de {}", c.prix_min.unwrap())
                    } else {
                        "prix hors fourchette".to_string()
                    };
                    manquants.push(msg);
                }
            }
            None => manquants.push("prix non communiqué".to_string()),
        }
    }

    // --- QUALITÉ MINIMALE ---
    if let Some(qmin) = c.qualite_min {
        total += 1;
        let rating = it.get("rating").and_then(|v| v.as_f64()).unwrap_or(0.0);
        let avis = it.get("review_count").and_then(|v| v.as_i64()).unwrap_or(0);
        if avis > 0 && rating >= qmin {
            ok += 1;
            remplis.push(format!("qualité {:.1}★", rating));
        } else {
            manquants.push(format!("qualité < {:.1}★", qmin));
        }
    }

    // --- DISTANCE (modulateur, pas un critère dur) ---
    let mut dist: Option<f64> = None;
    if let (Some(la), Some(lo)) = (user_lat, user_lon) {
        if let (Some(ila), Some(ilo)) = (
            it.get("latitude").and_then(|v| v.as_f64()),
            it.get("longitude").and_then(|v| v.as_f64()),
        ) {
            dist = Some(distance_km(la, lo, ila, ilo));
            if let Some(r) = c.rayon_km {
                if dist.unwrap() <= r {
                    remplis.push(format!("dans ta zone ({:.0} km)", dist.unwrap()));
                } else {
                    manquants.push(format!(
                        "hors zone ({:.0} km > {:.0} km)",
                        dist.unwrap(),
                        r
                    ));
                }
            }
        }
    }

    let correspondance = if total == 0 {
        1.0
    } else {
        ok as f64 / total as f64
    };
    let detail = if total == 0 {
        "aucun critère — tri par intérêt".to_string()
    } else {
        format!("{}/{} critères", ok, total)
    };

    Evaluation {
        correspondance,
        remplis,
        manquants,
        detail,
        distance_km: dist,
    }
}

// ------------------------------------------------------------
// SIGNALS D'INTÉRÊT / QUALITÉ / PRIX
// ------------------------------------------------------------

/// Intérêt utilisateur pré-calculé : likes ×3 + vues ×0.3 par
/// article, plus l'intérêt sur les autres articles de la boutique.
/// Les maps sont fournies par l'appelant (serveur : SQL,
/// APK : cache local).
fn interet_utilisateur(
    it: &Value,
    par_item: &HashMap<String, f64>,
    par_shop: &HashMap<String, f64>,
) -> f64 {
    let mut s = it
        .get("id")
        .and_then(|v| v.as_str())
        .and_then(|id| par_item.get(id))
        .copied()
        .unwrap_or(0.0);
    if let Some(shop) = it.get("shop_id").and_then(|v| v.as_str()) {
        s += par_shop.get(shop).copied().unwrap_or(0.0) * 0.3;
    }
    (s / 4.0).min(1.0)
}

/// Qualité : note × confiance (nombre d'avis). Sans avis → 0.4
/// (inconnu, légèrement sous le neutre — humilité).
fn qualite(it: &Value) -> f64 {
    let rating = it.get("rating").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let avis = it.get("review_count").and_then(|v| v.as_i64()).unwrap_or(0);
    if avis <= 0 {
        return 0.4;
    }
    let confiance = 1.0 - (-avis as f64 / 5.0).exp();
    (rating / 5.0) * confiance
}

/// Prix bas normalisé à l'intérieur de la même catégorie.
fn prix_score(items: &[Value]) -> HashMap<String, f64> {
    let mut bornes: HashMap<String, (f64, f64)> = HashMap::new();
    for it in items {
        let Some(p) = prix_item(it) else { continue };
        let cat = normaliser(it.get("category").and_then(|v| v.as_str()).unwrap_or("autre"));
        bornes
            .entry(cat)
            .and_modify(|(mn, mx)| {
                *mn = mn.min(p);
                *mx = mx.max(p);
            })
            .or_insert((p, p));
    }
    let mut out = HashMap::new();
    for it in items {
        let Some(id) = it.get("id").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(p) = prix_item(it) else {
            out.insert(id.to_string(), 0.5);
            continue;
        };
        let cat = normaliser(it.get("category").and_then(|v| v.as_str()).unwrap_or("autre"));
        let (mn, mx) = bornes.get(&cat).copied().unwrap_or((p, p));
        let score = if mx > mn { 1.0 - (p - mn) / (mx - mn) } else { 0.5 };
        out.insert(id.to_string(), score.clamp(0.0, 1.0));
    }
    out
}

/// Proximité : bonus modulateur par paliers (jamais bloquant).
fn proximite(dist: Option<f64>, user_a_position: bool) -> f64 {
    match (user_a_position, dist) {
        (false, _) => 4.0, // pas de position : neutre
        (true, None) => 2.0, // position mais item sans GPS
        (true, Some(d)) if d <= 5.0 => 10.0,
        (true, Some(d)) if d <= 15.0 => 7.0,
        (true, Some(d)) if d <= 50.0 => 3.0,
        (true, Some(_)) => 1.0,
    }
}

// ------------------------------------------------------------
// MOTEUR — API UNIQUE PARTAGÉE
// ------------------------------------------------------------

/// Options d'appel : position + signaux d'intérêt pré-calculés.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Options {
    pub user_lat: Option<f64>,
    pub user_lon: Option<f64>,
    /// item_id → score d'intérêt (likes×3 + vues×0.3…).
    pub interet_par_item: HashMap<String, f64>,
    /// shop_id → score d'intérêt agrégé.
    pub interet_par_shop: HashMap<String, f64>,
    /// Nombre minimum de complets avant d'élargir (défaut 3).
    pub seuil_min: Option<usize>,
}

#[derive(Clone)]
struct ScoreItem {
    item: Value,
    eval: Evaluation,
    score: f64,
}

/// Résultat du tri : items annotés `reco` + niveau d'élargissement.
#[derive(serde::Serialize)]
pub struct Resultat {
    pub items: Vec<Value>,
    /// "non" | "prix" | "sujet"
    pub elargi: String,
    /// Nombre d'items à correspondance complète.
    pub nb_exacts: usize,
    /// Critères réellement appliqués.
    pub criteres: Criteres,
}

fn scorer(
    items: &[Value],
    c: &Criteres,
    prix_actif: bool,
    mots_actifs: bool,
    opts: &Options,
) -> Vec<ScoreItem> {
    let prix = prix_score(items);
    let mut out = Vec::with_capacity(items.len());
    for it in items {
        let eval = evaluer(it, c, prix_actif, mots_actifs, opts.user_lat, opts.user_lon);
        let id = it.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let score = 100.0 * eval.correspondance
            + 30.0 * interet_utilisateur(it, &opts.interet_par_item, &opts.interet_par_shop)
            + 25.0 * qualite(it)
            + 15.0 * prix.get(id).copied().unwrap_or(0.5)
            + proximite(
                eval.distance_km,
                opts.user_lat.is_some() && opts.user_lon.is_some(),
            );
        out.push(ScoreItem {
            item: it.clone(),
            eval,
            score,
        });
    }
    out
}

fn vers_json(si: ScoreItem, elargi: &str) -> Value {
    let mut it = si.item;
    if let Some(obj) = it.as_object_mut() {
        if let Some(d) = si.eval.distance_km {
            obj.insert("distance_km".to_string(), json!((d * 10.0).round() / 10.0));
        }
        obj.insert(
            "reco".to_string(),
            json!({
                "score": (si.score * 10.0).round() / 10.0,
                "correspondance": si.eval.correspondance,
                "detail": si.eval.detail,
                "criteres_remplis": si.eval.remplis,
                "criteres_manquants": si.eval.manquants,
                "elargi": elargi,
            }),
        );
    }
    it
}

/// LE MOTEUR : items + critères + options → flux trié et annoté.
///
/// Élargissement progressif : niveau 0 = tous les critères ;
/// si trop peu de complets → prix relâché ; puis sujet relâché.
/// Catégorie et qualité minimale ne sont jamais relâchées.
pub fn recommander(items: &[Value], criteres: &Criteres, opts: &Options) -> Resultat {
    let seuil_min = opts.seuil_min.unwrap_or(3);
    let etapes: [(bool, bool); 3] = [(true, true), (false, true), (true, false)];

    let mut resultat: Option<(Vec<ScoreItem>, &str)> = None;
    for (i, (prix_actif, mots_actifs)) in etapes.iter().enumerate() {
        let mut scores = scorer(items, criteres, *prix_actif, *mots_actifs, opts);
        scores.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let mut complets: Vec<ScoreItem> = Vec::new();
        let mut partiels: Vec<ScoreItem> = Vec::new();
        for s in scores {
            if s.eval.correspondance >= 0.999 {
                complets.push(s);
            } else {
                partiels.push(s);
            }
        }
        let nb_complets = complets.len();
        complets.extend(partiels);
        let elargi = match i {
            0 => "non",
            1 => "prix",
            _ => "sujet",
        };
        if nb_complets >= seuil_min || i == etapes.len() - 1 {
            resultat = Some((complets, elargi));
            break;
        }
    }

    let (scores, elargi) = resultat.unwrap_or_else(|| (Vec::new(), "non"));
    let nb_exacts = scores
        .iter()
        .filter(|s| s.eval.correspondance >= 0.999)
        .count();
    Resultat {
        items: scores
            .into_iter()
            .map(|s| vers_json(s, elargi))
            .collect(),
        elargi: elargi.to_string(),
        nb_exacts,
        criteres: criteres.clone(),
    }
}


