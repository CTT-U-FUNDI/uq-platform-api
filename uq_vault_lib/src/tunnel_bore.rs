// ====================
// TUNNEL BORE — client in-process (pur std::net, zéro process)
// ====================
// Implémente le protocole bore (github.com/ekzhang/bore) SANS
// dépendance externe : une seule connexion TCP de contrôle vers
// bore.pub:7835 + une connexion par requête entrante.
//
//   Client                    bore.pub:7835
//     │── TCP connect ──────────▶│
//     │── {"Hello":0}\0 ────────▶│  (demande port aléatoire)
//     │◀── {"Hello":PORT}\0 ────│  → URL publique = bore.pub:PORT
//     │◀── {"Connection":UUID} ─│  (requête entrante)
//     │── TCP connect ──────────▶│  (nouvelle connexion proxy)
//     │── {"Accept":UUID}\0 ───▶│
//     │◀══ bytes ══▶ localhost:PORT ══▶ client HTTP
//
// Limites honnêtes : TCP only, pas de TLS, pas de hostname HTTPS —
// l'URL est http://bore.pub:PORT. Utile comme provider de secours ;
// les providers HTTPS (cloudflared, SSH) restent prioritaires.
//
// Fonctionne sur Android (pas de process externe) ET sur PC.

use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const CONTROL_PORT: u16 = 7835;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const READ_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
enum ClientMsg {
    Hello(u16),
    Accept(String),
    Authenticate(String),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
enum ServerMsg {
    Hello(u16),
    Connection(String),
    Heartbeat,
    Error(String),
    Challenge(String),
    #[serde(other)]
    Inconnu,
}

pub struct TunnelBore {
    stop: Arc<AtomicBool>,
    url: Arc<Mutex<Option<String>>>,
    actif: Arc<Mutex<bool>>,
    handle: Option<thread::JoinHandle<()>>,
}

impl TunnelBore {
    /// Démarre le client bore vers `serveur` (ex: "bore.pub").
    /// `port_local` = port du mini-serveur (127.0.0.1).
    /// `secret` optionnel (bore.pub n'en demande pas).
    pub fn demarrer(serveur: &str, port_local: u16, secret: Option<&str>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let url = Arc::new(Mutex::new(None));
        let actif = Arc::new(Mutex::new(false));

        let serveur_s = serveur.to_string();
        let secret_s = secret.map(String::from);
        let stop2 = stop.clone();
        let url2 = url.clone();
        let actif2 = actif.clone();

        let handle = thread::spawn(move || {
            boucle(serveur_s, port_local, secret_s, stop2, url2, actif2);
        });

        Self {
            stop,
            url,
            actif,
            handle: Some(handle),
        }
    }

    pub fn url(&self) -> Option<String> {
        self.url.lock().ok().and_then(|u| u.clone())
    }

    pub fn actif(&self) -> bool {
        *self.actif.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn arreter(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for TunnelBore {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

fn boucle(
    serveur: String,
    port_local: u16,
    secret: Option<String>,
    stop: Arc<AtomicBool>,
    url: Arc<Mutex<Option<String>>>,
    actif: Arc<Mutex<bool>>,
) {
    let mut echecs = 0u32;
    while !stop.load(Ordering::SeqCst) {
        match handshake(&serveur, secret.as_deref()) {
            Ok((mut ctrl, remote_port)) => {
                if let Ok(mut u) = url.lock() {
                    *u = Some(format!("http://{}:{}", serveur, remote_port));
                }
                if let Ok(mut a) = actif.lock() {
                    *a = true;
                }
                eprintln!("[TUNNEL-BORE] actif → http://{}:{}", serveur, remote_port);
                echecs = 0;

                // Boucle de proxy jusqu'à déconnexion
                let res = boucle_proxy(&mut ctrl, &serveur, port_local, &stop);
                if let Ok(mut a) = actif.lock() {
                    *a = false;
                }
                if let Ok(mut u) = url.lock() {
                    *u = None;
                }
                match res {
                    Err(e) => eprintln!("[TUNNEL-BORE] proxy mort: {}", e),
                    Ok(_) => eprintln!("[TUNNEL-BORE] arrêt propre"),
                }
            }
            Err(e) => {
                echecs = echecs.saturating_add(1);
                eprintln!("[TUNNEL-BORE] handshake échoué ({}) — restart #{}", e, echecs);
                let attente = (1u64 << echecs.min(6)).min(60);
                for _ in 0..attente {
                    if stop.load(Ordering::SeqCst) {
                        return;
                    }
                    thread::sleep(Duration::from_secs(1));
                }
            }
        }
    }
}

/// Résout "hote:port" en SocketAddr (DNS)
fn resoudre(serveur: &str, port: u16) -> Result<SocketAddr, String> {
    (serveur, port)
        .to_socket_addrs()
        .map_err(|e| format!("DNS {}:{}: {}", serveur, port, e))?
        .next()
        .ok_or_else(|| format!("aucune adresse pour {}:{}", serveur, port))
}

/// Handshake bore : connexion contrôle + Hello → port assigné.
/// Retourne (TcpStream contrôle, port_public).
fn handshake(serveur: &str, secret: Option<&str>) -> Result<(TcpStream, u16), String> {
    let sock = resoudre(serveur, CONTROL_PORT)?;
    let mut ctrl = TcpStream::connect_timeout(&sock, CONNECT_TIMEOUT)
        .map_err(|e| format!("connexion {}:{}: {}", serveur, CONTROL_PORT, e))?;
    ctrl.set_read_timeout(Some(READ_TIMEOUT))
        .map_err(|e| e.to_string())?;
    ctrl.set_write_timeout(Some(READ_TIMEOUT))
        .map_err(|e| e.to_string())?;

    // bore.pub n'envoie pas de Challenge sans secret — on tente quand même
    // une lecture non-bloquante très courte ? Non : on envoie Hello direct,
    // et si le serveur répond Challenge on gère (rare).
    // Stratégie : envoyer Hello d'abord (bore.pub l'accepte sans auth).
    envoyer_frame(&mut ctrl, &ClientMsg::Hello(0))?;

    // Réponses possibles : Hello(port) | Error | Challenge (si auth requise)
    match lire_frame(&mut ctrl)? {
        ServerMsg::Hello(p) => Ok((ctrl, p)),
        ServerMsg::Challenge(uuid) => {
            let s = secret.ok_or("serveur demande auth, pas de secret")?;
            // Après Authenticate, le client doit RENVoyer Hello
            envoyer_frame(&mut ctrl, &ClientMsg::Authenticate(preuve_auth(s, &uuid)))?;
            envoyer_frame(&mut ctrl, &ClientMsg::Hello(0))?;
            match lire_frame(&mut ctrl)? {
                ServerMsg::Hello(p) => Ok((ctrl, p)),
                ServerMsg::Error(msg) => Err(format!("erreur serveur: {}", msg)),
                _ => Err("réponse inattendue après auth".into()),
            }
        }
        ServerMsg::Error(msg) => Err(format!("erreur serveur: {}", msg)),
        _ => Err("réponse inattendue au Hello".into()),
    }
}

/// Boucle proxy : lit les frames Connection/Heartbeat du serveur.
fn boucle_proxy(
    ctrl: &mut TcpStream,
    serveur: &str,
    port_local: u16,
    stop: &Arc<AtomicBool>,
) -> Result<(), String> {
    loop {
        if stop.load(Ordering::SeqCst) {
            return Ok(());
        }
        match lire_frame(ctrl) {
            Ok(ServerMsg::Connection(uuid)) => {
                let serveur2 = serveur.to_string();
                let addr = format!("{}:{}", serveur, CONTROL_PORT);
                thread::spawn(move || {
                    let _ = accepter_connexion(&serveur2, &addr, &uuid, port_local);
                });
            }
            Ok(ServerMsg::Heartbeat) => continue,
            Ok(ServerMsg::Error(msg)) => return Err(format!("erreur serveur: {}", msg)),
            Ok(_) => continue,
            Err(e) => return Err(e),
        }
    }
}

/// Ouvre la connexion proxy : TCP vers le serveur + Accept(uuid),
/// puis bidirectionnel avec localhost:port_local.
fn accepter_connexion(
    serveur: &str,
    addr: &str,
    uuid: &str,
    port_local: u16,
) -> Result<(), String> {
    let sock = resoudre(serveur, CONTROL_PORT)?;
    let mut proxy = TcpStream::connect_timeout(&sock, CONNECT_TIMEOUT)
        .map_err(|e| format!("proxy connect {}: {}", addr, e))?;
    proxy
        .set_read_timeout(Some(READ_TIMEOUT))
        .map_err(|e| e.to_string())?;
    proxy
        .set_write_timeout(Some(READ_TIMEOUT))
        .map_err(|e| e.to_string())?;

    envoyer_frame(&mut proxy, &ClientMsg::Accept(uuid.to_string()))?;

    let local = TcpStream::connect_timeout(
        &format!("127.0.0.1:{}", port_local).parse().unwrap(),
        Duration::from_secs(3),
    )
    .map_err(|e| format!("local {}: {}", port_local, e))?;

    // Pump bidirectionnel : deux threads, ou io::copy dans les deux sens
    // via try_clone + un thread.
    let mut proxy_r = proxy.try_clone().map_err(|e| e.to_string())?;
    let mut local_w = local.try_clone().map_err(|e| e.to_string())?;
    let mut proxy_w = proxy;
    let mut local_r = local;

    let t = thread::spawn(move || {
        let _ = io_copy(&mut local_r, &mut proxy_w);
        let _ = proxy_w.shutdown(Shutdown::Both);
    });
    let _ = io_copy(&mut proxy_r, &mut local_w);
    let _ = local_w.shutdown(Shutdown::Both);
    let _ = t.join();
    Ok(())
}

fn io_copy<R: Read, W: Write>(r: &mut R, w: &mut W) -> std::io::Result<u64> {
    let mut buf = [0u8; 16384];
    let mut total = 0u64;
    loop {
        match r.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                w.write_all(&buf[..n])?;
                w.flush()?;
                total += n as u64;
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => {
                thread::sleep(Duration::from_millis(10));
            }
            Err(e) => return Err(e),
        }
    }
    Ok(total)
}

// ---------- protocole frames : JSON + '\0' ----------

fn lire_frame(ctrl: &mut TcpStream) -> Result<ServerMsg, String> {
    // Read byte-by-byte jusqu'à '\0' (frames ≤ 256 octets)
    let mut buf = Vec::with_capacity(512);
    let mut b = [0u8; 1];
    loop {
        match ctrl.read(&mut b) {
            Ok(0) => return Err("EOF sur connexion contrôle".into()),
            Ok(_) => {
                if b[0] == 0 {
                    break;
                }
                buf.push(b[0]);
                if buf.len() > 4096 {
                    return Err("frame trop grande".into());
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => {
                // timeout read → traité comme erreur de session
                return Err("timeout lecture frame".into());
            }
            Err(e) => return Err(format!("lecture: {}", e)),
        }
    }
    serde_json::from_slice::<ServerMsg>(&buf).map_err(|e| format!("frame JSON invalide: {} ({:?})", e, String::from_utf8_lossy(&buf)))
}

fn envoyer_frame(ctrl: &mut TcpStream, msg: &ClientMsg) -> Result<(), String> {
    let mut data = serde_json::to_vec(msg).map_err(|e| e.to_string())?;
    data.push(0);
    ctrl.write_all(&data).map_err(|e| format!("écriture: {}", e))?;
    ctrl.flush().map_err(|e| e.to_string())
}

/// Preuve d'auth bore : bore utilise HMAC-SHA256(secret, challenge)?
/// Le code officiel : proof = hex(HMAC_SHA256(secret, challenge_uuid)).
/// On implémente HMAC-SHA256 minimal.
fn preuve_auth(secret: &str, challenge: &str) -> String {
    hmac_sha256_hex(secret.as_bytes(), challenge.as_bytes())
}

fn hmac_sha256_hex(key: &[u8], msg: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    const BLOCK: usize = 64;
    let mut k = [0u8; BLOCK];
    if key.len() > BLOCK {
        let h = Sha256::digest(key);
        k[..32].copy_from_slice(&h);
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; BLOCK];
    let mut opad = [0x5cu8; BLOCK];
    for i in 0..BLOCK {
        ipad[i] ^= k[i];
        opad[i] ^= k[i];
    }
    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(msg);
    let inner_hash = inner.finalize();
    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner_hash);
    hex::encode(outer.finalize())
}
