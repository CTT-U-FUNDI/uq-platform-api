// ============================================================
// UQ BORB — build.rs : embarque l'app React (src/wallet_app/)
// Le dossier contient le `dist/` de uq_borb_wallet copié avant
// compilation. On génère une table (chemin → bytes) dans OUT_DIR.
// ============================================================
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) {
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, base, out);
            } else {
                let rel = p
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((rel, p));
            }
        }
    }
}

fn main() {
    let manifest = env::var("CARGO_MANIFEST_DIR").unwrap();
    let src = Path::new(&manifest).join("src/wallet_app");
    println!("cargo:rerun-if-changed=src/wallet_app");

    let mut files = Vec::new();
    if src.exists() {
        walk(&src, &src, &mut files);
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut code = String::from("pub static FILES: &[(&str, &[u8])] = &[\n");
    for (rel, _abs) in &files {
        // include_bytes! portable : concat!(env!("CARGO_MANIFEST_DIR"), ...)
        // fonctionne sur Windows, Linux et dans le conteneur Docker Render.
        let rel_esc = rel.replace('"', "\\\"");
        let rel_slash = format!("/src/wallet_app/{}", rel).replace('\\', "/");
        let rel_slash_esc = rel_slash.replace('"', "\\\"");
        code.push_str(&format!(
            "    (\"{}\", include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"{}\"))),\n",
            rel_esc, rel_slash_esc
        ));
    }
    code.push_str("];\n");

    let out_dir = env::var("OUT_DIR").unwrap();
    fs::write(Path::new(&out_dir).join("wallet_app.rs"), code).unwrap();
}
