//! Deep links paiement UQ — pont web → app.
//!
//! Le QR « Recevoir » du wallet encode `https://api.uqplatform.com/pay?…`.
//! Deux cas :
//!  - app installée → Android App Link (assetlinks.json vérifié) ouvre
//!    l'app directement sur le bon écran, sans navigateur ;
//!  - app absente   → cette page /pay tente le schéma `uqz://` puis
//!    propose le téléchargement de l'APK officiel.

use actix_web::{HttpRequest, HttpResponse};

/// /.well-known/assetlinks.json — déclaration Android App Links.
/// Les DEUX certificats sont listés : debug (APK de test) et release
/// (uqz-latest.apk distribué). Android vérifie la signature de l'app
/// installée contre cette liste.
pub async fn assetlinks(_req: HttpRequest) -> HttpResponse {
    let body = r#"[{
  "relation": ["delegate_permission/common.handle_all_urls"],
  "target": {
    "namespace": "android_app",
    "package_name": "com.uq.platform",
    "sha256_cert_fingerprints": [
      "F9:DF:C9:39:C9:17:84:00:63:DD:89:21:00:6D:23:38:62:41:E4:CD:45:54:83:AE:F0:27:7C:53:09:AD:DE:A6",
      "26:04:8D:66:1B:06:5F:C7:29:B0:94:19:08:BD:C5:66:BF:9F:4E:75:18:0D:BF:2B:9B:3C:BE:26:38:16:19:EF"
    ]
  }
}]"#;
    HttpResponse::Ok()
        .content_type("application/json")
        .insert_header(("Cache-Control", "public, max-age=3600"))
        .body(body)
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// GET /pay?to=<destinataire>&key=<clé pub>&amount=<montant>&cur=<devise>&memo=<texte>
/// Page pont : tente d'ouvrir l'app (uqz://), sinon propose le téléchargement.
pub async fn pay_page(req: HttpRequest) -> HttpResponse {
    let q = req.query_string();
    let params = parse_query(q);
    let get = |k: &str| params.get(k).cloned().unwrap_or_default();

    let to = get("to");
    let key = get("key");
    let amount = get("amount");
    let cur = get("cur");
    let memo = get("memo");

    // Requête vers l'app : uqz://pay?to=..&key=..&amount=..&cur=..&memo=..
    let mut app_url = String::from("uqz://pay?");
    let mut first = true;
    for (k, v) in [("to", &to), ("key", &key), ("amount", &amount), ("cur", &cur), ("memo", &memo)] {
        if v.is_empty() {
            continue;
        }
        if !first {
            app_url.push('&');
        }
        first = false;
        app_url.push_str(k);
        app_url.push('=');
        app_url.push_str(&url_encode(v));
    }

    let montant = if amount.is_empty() {
        String::new()
    } else {
        format!("{} {}", esc(&amount), esc(&cur))
    };

    let html = format!(r##"<!DOCTYPE html>
<html lang="fr"><head>
<meta charset="UTF-8"/>
<meta name="viewport" content="width=device-width,initial-scale=1"/>
<title>Paiement UQZ</title>
<style>
  body{{margin:0;min-height:100vh;display:flex;align-items:center;justify-content:center;
       background:#0a0e14;color:#e8ecf1;font-family:system-ui,sans-serif;padding:20px}}
  .card{{max-width:400px;width:100%;background:#121826;border:1px solid #26314a;
        border-radius:20px;padding:28px;text-align:center}}
  .logo{{font-size:28px;font-weight:800;letter-spacing:.5px}}
  .logo span{{color:#5aa2ff}}
  h1{{font-size:18px;margin:18px 0 6px}}
  .dest{{font-size:14px;color:#9fb0cc;word-break:break-all}}
  .amt{{font-size:26px;font-weight:800;margin:14px 0}}
  .btn{{display:block;width:100%;padding:15px;border-radius:14px;border:0;
       font-size:16px;font-weight:700;cursor:pointer;text-decoration:none;margin-top:12px}}
  .primary{{background:#2f7bff;color:#fff}}
  .ghost{{background:transparent;color:#9fb0cc;border:1px solid #26314a}}
  .tiny{{font-size:12px;color:#5d6b85;margin-top:16px;line-height:1.5}}
  code{{background:#0a0e14;padding:2px 6px;border-radius:6px;font-size:11px;word-break:break-all}}
</style></head><body>
<div class="card">
  <div class="logo">UQ<span>Z</span></div>
  <h1>Paiement UQZ</h1>
  <div class="dest">{to}</div>
  {amt_block}
  <a class="btn primary" id="openapp" href="{app_url}">Ouvrir dans l'app UQZ</a>
  <a class="btn ghost" href="https://play.google.com/store/apps/details?id=com.uq.platform" target="_blank" rel="noopener">Google Play</a>
  <a class="btn ghost" href="https://uqplatform.com/apkstore.html#apple">App Store</a>
  <a class="btn ghost" href="https://uqplatform.com/apkstore.html">UQ APK Store</a>
  <p class="tiny">Si l'app est installée, elle s'ouvre directement sur l'écran de paiement.
  Sinon, installe UQZ depuis le store de ton choix puis scanne à nouveau ce QR code.<br/>
  <a href="https://uqplatform.com" style="color:#5aa2ff">uqplatform.com</a> ·
  <a href="https://uq-borb-node.onrender.com/sante" style="color:#5aa2ff">santé nœud</a></p>
</div>
<script>
  // Tente d'ouvrir l'app automatiquement (Android : intent uqz://).
  // Si l'app n'est pas installée, le navigateur reste sur cette page.
  (function(){{
    var url = {app_url_js};
    var t = setTimeout(function(){{}}, 1500);
    try {{ window.location.href = url; }} catch(e){{}}
  }})();
</script>
</body></html>"##,
        to = esc(&to),
        app_url = esc(&app_url),
        app_url_js = serde_json::to_string(&app_url).unwrap_or_else(|_| "\"uqz://pay\"".into()),
        amt_block = if montant.is_empty() {
            String::new()
        } else {
            format!(r#"<div class="amt">{}</div>"#, montant)
        },
    );

    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .insert_header(("Cache-Control", "no-store"))
        .body(html)
}

fn parse_query(q: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    for pair in q.split('&') {
        let mut it = pair.splitn(2, '=');
        let k = it.next().unwrap_or("");
        let v = it.next().unwrap_or("");
        map.insert(url_decode(k), url_decode(v));
    }
    map
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        if bytes[i] == b'+' {
            out.push(b' ');
        } else {
            out.push(bytes[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
