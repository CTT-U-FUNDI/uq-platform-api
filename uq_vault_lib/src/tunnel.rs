// ====================
// TUNNEL BOT — exposition 4G permanente du mini-serveur
// ====================
// Chaque APK-esclave exécute un mini-serveur local (localhost:PORT)
// et un client tunnel qui le rend joignable depuis internet via une
// URL publique. La connexion est TOUJOURS sortante → traverse le
// CGNAT de la 4G sans configuration.
//
// Providers supportés (tous gratuits, voir tunnel_multi.rs pour la
// gestion automatique multi-provider + failover) :
//   Cloudflare   — `cloudflared tunnel --url http://127.0.0.1:PORT`
//                  (quick tunnel GRATUIT, sans compte, *.trycloudflare.com)
//   Bore         — `bore local PORT --to bore.pub` (TCP only)
//   LocalhostRun — `ssh -R 80:localhost:PORT localhost.run` (SSH, HTTPS)
//   Pinggy       — `ssh -p 443 -R0:localhost:PORT free.pinggy.io`
//   LocalTunnel  — `npx localtunnel --port PORT` (npm, loca.lt)
//   Ngrok        — `ngrok http PORT` (nécessite UQ_NGROK_TOKEN)
//   Zrok         — `zrok share public localhost:PORT` (compte requis)
//   Custom       — gabarit libre UQ_TUNNEL_CMD="cmd {port}"
//
// Le bot surveille le processus : s'il meurt, restart avec backoff
// exponentiel (1s → 60s max). La JVM/Android peut tuer le process —
// le bot doit être relancé par un foreground service.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// Spécification d'un provider de tunnel — gabarit + indices d'URL
#[derive(Debug, Clone)]
pub struct SpecTunnel {
    /// Nom lisible (logs, registre)
    pub nom: String,
    /// Gabarit de commande, `{port}` est remplacé par le port local
    /// Ex: "cloudflared tunnel --url http://127.0.0.1:{port} --no-autoupdate"
    pub gabarit: String,
    /// Domaines/sous-chaînes qui identifient l'URL publique dans les logs
    /// (ex: ["trycloudflare.com"]). Vide = accepter toute URL http(s).
    pub motifs_url: Vec<String>,
}

impl SpecTunnel {
    /// Providers intégrés, dans l'ordre de préférence par défaut
    pub fn providers_int(gratuit_sans_compte: bool) -> Vec<SpecTunnel> {
        let mut v = vec![
            SpecTunnel {
                nom: "cloudflare".into(),
                gabarit: "cloudflared tunnel --url http://127.0.0.1:{port} --no-autoupdate".into(),
                motifs_url: vec!["trycloudflare.com".into()],
            },
            SpecTunnel {
                nom: "localhost.run".into(),
                gabarit: "ssh -o StrictHostKeyChecking=no -o ServerAliveInterval=30 -R 80:localhost:{port} localhost.run".into(),
                motifs_url: vec!["lhr.life".into(), "localhost.run".into()],
            },
            SpecTunnel {
                nom: "pinggy".into(),
                gabarit: "ssh -p 443 -o StrictHostKeyChecking=no -o ServerAliveInterval=30 -R0:localhost:{port} free.pinggy.io".into(),
                motifs_url: vec!["pinggy".into()],
            },
            SpecTunnel {
                nom: "localtunnel".into(),
                gabarit: "npx -y localtunnel --port {port}".into(),
                motifs_url: vec!["loca.lt".into(), "localtunnel".into()],
            },
            SpecTunnel {
                nom: "bore".into(),
                gabarit: "bore local {port} --to bore.pub".into(),
                motifs_url: vec!["bore.pub".into()],
            },
        ];
        if !gratuit_sans_compte {
            // ngrok : seulement si un authtoken est configuré
            if let Ok(token) = std::env::var("UQ_NGROK_TOKEN") {
                if !token.is_empty() {
                    v.push(SpecTunnel {
                        nom: "ngrok".into(),
                        gabarit: format!("ngrok http {{port}} --authtoken {}", token),
                        motifs_url: vec!["ngrok".into(), "ngrok-free".into()],
                    });
                }
            }
            // zrok : seulement si un compte est configuré (UQ_ZROK_TOKEN
            // sert de flag — l'identité zrok est enrôlée une fois via `zrok invite`)
            if std::env::var("UQ_ZROK_TOKEN").map(|t| !t.is_empty()).unwrap_or(false) {
                v.push(SpecTunnel {
                    nom: "zrok".into(),
                    gabarit: "zrok share public localhost:{port}".into(),
                    motifs_url: vec!["zrok".into()],
                });
            }
        }
        v
    }
}

#[derive(Clone)]
pub struct TunnelBot {
    inner: Arc<Mutex<EtatInterne>>,
}

struct EtatInterne {
    spec: SpecTunnel,
    port: u16,
    child: Option<Child>,
    url: Option<String>,
    arreter: bool,
    echecs: u32,
}

impl TunnelBot {
    /// Démarre le tunnel sur `port` avec le provider de UQ_TUNNEL_PROVIDER
    /// ou la spec donnée. Pour le multi-provider, utiliser tunnel_multi.
    pub fn demarrer(port: u16) -> Self {
        let nom = std::env::var("UQ_TUNNEL_PROVIDER").unwrap_or_else(|_| "cloudflare".into());
        let spec = SpecTunnel::providers_int(false)
            .into_iter()
            .find(|s| s.nom == nom)
            .unwrap_or_else(|| SpecTunnel {
                nom: "custom".into(),
                gabarit: std::env::var("UQ_TUNNEL_CMD")
                    .unwrap_or_else(|_| "cloudflared tunnel --url http://127.0.0.1:{port} --no-autoupdate".into()),
                motifs_url: vec![],
            });
        Self::demarrer_spec(spec, port)
    }

    /// Démarre un tunnel avec une spec arbitraire (registre, découverte IA…)
    pub fn demarrer_spec(spec: SpecTunnel, port: u16) -> Self {
        let bot = TunnelBot {
            inner: Arc::new(Mutex::new(EtatInterne {
                spec,
                port,
                child: None,
                url: None,
                arreter: false,
                echecs: 0,
            })),
        };
        let inner = bot.inner.clone();
        thread::spawn(move || boucle_vie(inner));
        bot
    }

    pub fn nom(&self) -> String {
        self.inner.lock().map(|e| e.spec.nom.clone()).unwrap_or_default()
    }

    /// URL publique actuelle (None tant que le tunnel n'est pas prêt)
    pub fn url(&self) -> Option<String> {
        self.inner.lock().ok().and_then(|e| e.url.clone())
    }

    /// Le processus tunnel est-il vivant ?
    pub fn actif(&self) -> bool {
        self.inner
            .lock()
            .map(|mut e| {
                e.child
                    .as_mut()
                    .map(|c| c.try_wait().ok().flatten().is_none())
                    .unwrap_or(false)
            })
            .unwrap_or(false)
    }

    /// Arrêt propre : tue le process et la boucle de restart
    pub fn arreter(&self) {
        if let Ok(mut e) = self.inner.lock() {
            e.arreter = true;
            if let Some(mut c) = e.child.take() {
                let _ = c.kill();
            }
        }
    }
}

fn commande(spec: &SpecTunnel, port: u16) -> Result<Command, String> {
    let gabarit = spec.gabarit.replace("{port}", &port.to_string());
    let mut parties = gabarit.split_whitespace();
    let exe = parties.next().ok_or("gabarit vide")?.to_string();
    let args: Vec<String> = parties.map(|s| s.to_string()).collect();
    let mut c = Command::new(&exe);
    c.args(&args);
    Ok(c)
}

/// Extrait la première URL publique des logs du tunnel.
/// `motifs` = sous-chaînes acceptées ; vide = toute URL http(s) plausible.
fn extraire_url(ligne: &str, motifs: &[String]) -> Option<String> {
    for mot in ligne.split_whitespace() {
        let candidat = mot.trim_matches(|c: char| c == '"' || c == '\'' || c == ',' || c == '.');
        if !(candidat.starts_with("https://") || candidat.starts_with("http://")) {
            continue;
        }
        let ok = motifs.is_empty()
            || motifs.iter().any(|m| candidat.contains(m.as_str()));
        // exclure les URLs manifestement fausses (docs, exemples)
        let plausible = !candidat.contains("example")
            && !candidat.contains("localhost")
            && !candidat.contains("127.0.0.1");
        if ok && plausible {
            return Some(candidat.trim_end_matches('/').to_string());
        }
    }
    // fallback : motif nu sans schéma (ex: "xxx.trycloudflare.com")
    for m in motifs {
        if ligne.contains(m.as_str()) {
            for mot in ligne.split_whitespace() {
                let propre = mot
                    .trim_start_matches(|c: char| !c.is_ascii_alphanumeric() && c != '.' && c != '-' && c != '/' && c != ':');
                if propre.contains(m.as_str()) && !propre.starts_with("http") {
                    return Some(format!("https://{}", propre));
                }
                if propre.starts_with("http") {
                    return Some(propre.trim_end_matches('/').to_string());
                }
            }
        }
    }
    None
}

fn boucle_vie(inner: Arc<Mutex<EtatInterne>>) {
    loop {
        let (spec, port) = {
            let e = match inner.lock() {
                Ok(e) => e,
                Err(_) => return,
            };
            if e.arreter {
                return;
            }
            (e.spec.clone(), e.port)
        };

        let mut cmd = match commande(&spec, port) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("[TUNNEL:{}] gabarit invalide : {}", spec.nom, e);
                thread::sleep(Duration::from_secs(backoff_secs(1)));
                continue;
            }
        };
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            cmd.process_group(0);
        }
        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("[TUNNEL:{}] spawn impossible : {}", spec.nom, e);
                thread::sleep(Duration::from_secs(backoff_secs(1)));
                continue;
            }
        };

        // Lire stdout+stderr pour capter l'URL publique
        {
            let motifs = spec.motifs_url.clone();
            let nom = spec.nom.clone();
            lier_flux(child.stdout.take(), inner.clone(), motifs.clone(), nom.clone());
            lier_flux(child.stderr.take(), inner.clone(), motifs, nom);
        }

        {
            let mut e = match inner.lock() {
                Ok(e) => e,
                Err(_) => return,
            };
            e.child = Some(child);
            e.url = None; // nouvelle session → attendre la nouvelle URL
        }

        // Poll try_wait : réagit à arreter() sans bloquer
        loop {
            let (vivant, doit_arreter) = {
                let mut e = match inner.lock() {
                    Ok(e) => e,
                    Err(_) => return,
                };
                let statut = e
                    .child
                    .as_mut()
                    .and_then(|c| c.try_wait().ok().flatten());
                match statut {
                    Some(_) => {
                        e.child = None;
                        e.url = None;
                        if e.arreter {
                            return;
                        }
                        e.echecs = e.echecs.saturating_add(1);
                        (false, false)
                    }
                    None => (true, e.arreter),
                }
            };
            if !vivant {
                break;
            }
            if doit_arreter {
                if let Ok(mut e) = inner.lock() {
                    e.arreter = true;
                    if let Some(mut c) = e.child.take() {
                        let _ = c.kill();
                    }
                }
                return;
            }
            thread::sleep(Duration::from_secs(2));
        }

        let attente = {
            let e = match inner.lock() {
                Ok(e) => e,
                Err(_) => return,
            };
            backoff_secs(e.echecs)
        };
        eprintln!("[TUNNEL:{}] restart dans {}s", spec.nom, attente);
        for _ in 0..attente {
            if inner.lock().map(|e| e.arreter).unwrap_or(true) {
                return;
            }
            thread::sleep(Duration::from_secs(1));
        }
    }
}

/// Attache un thread lecteur à un flux (stdout/stderr) du tunnel
fn lier_flux<R: std::io::Read + Send + 'static>(
    flux: Option<R>,
    inner: Arc<Mutex<EtatInterne>>,
    motifs: Vec<String>,
    nom: String,
) {
    if let Some(f) = flux {
        thread::spawn(move || {
            for ligne in BufReader::new(f).lines().flatten() {
                if let Some(url) = extraire_url(&ligne, &motifs) {
                    if let Ok(mut e) = inner.lock() {
                        e.url = Some(url.clone());
                        e.echecs = 0;
                    }
                    eprintln!("[TUNNEL:{}] URL publique : {}", nom, url);
                }
            }
        });
    }
}

fn backoff_secs(echecs: u32) -> u64 {
    // 1s, 2s, 4s, 8s, 16s, 32s, 60s max
    (1u64 << echecs.min(6)).min(60)
}
