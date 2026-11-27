// ====================
// TUNNEL RUST — providers in-process (Android-safe)
// ====================
// Contrairement à tunnel.rs (qui spawn des binaires externes —
// impossible sur Android depuis l'API 29), ces providers tournent
// DANS le process : aucun exec(), aucune dépendance système.
//
// Providers :
//   BoreRust — bore.pub:7835, protocole JSON null-delimité
//              (implémenté — voir tunnel_bore.rs)
//   SshRust  — localhost.run / pinggy via russh (SSH -R en pur Rust)
//              TODO : nécessite tokio + russh — phase suivante
//
// Interface identique à TunnelBot : nom(), url(), actif(), arreter().

use crate::tunnel_bore::TunnelBore;
/// Provider in-process
#[derive(Debug, Clone)]
pub enum ProviderRust {
    /// bore.pub — TCP only, http://bore.pub:PORT
    Bore { serveur: String },
    /// localhost.run — SSH -R, HTTPS *.lhr.life (TODO russh)
    LocalhostRun,
    /// pinggy — SSH -R via free.pinggy.io (TODO russh)
    Pinggy,
}

impl ProviderRust {
    /// Providers in-process disponibles, ordre de préférence
    pub fn disponibles() -> Vec<ProviderRust> {
        vec![
            ProviderRust::Bore { serveur: "bore.pub".into() },
            // Décommenter quand russh est intégré :
            // ProviderRust::LocalhostRun,
            // ProviderRust::Pinggy,
        ]
    }

    pub fn nom(&self) -> &'static str {
        match self {
            ProviderRust::Bore { .. } => "bore-rust",
            ProviderRust::LocalhostRun => "localhost.run-rust",
            ProviderRust::Pinggy => "pinggy-rust",
        }
    }
}

/// Handle unifié d'un tunnel in-process
enum Interne {
    Bore(TunnelBore),
    // Ssh(TunnelSsh), // TODO
}

pub struct TunnelRust {
    nom: &'static str,
    interne: Interne,
}

impl TunnelRust {
    /// Démarre le provider sur `port_local`.
    /// Retourne Err si le provider n'est pas encore implémenté.
    pub fn demarrer(provider: &ProviderRust, port_local: u16) -> Result<Self, String> {
        match provider {
            ProviderRust::Bore { serveur } => {
                let secret = std::env::var("UQ_BORE_SECRET").ok();
                Ok(Self {
                    nom: "bore-rust",
                    interne: Interne::Bore(TunnelBore::demarrer(serveur, port_local, secret.as_deref())),
                })
            }
            ProviderRust::LocalhostRun | ProviderRust::Pinggy => {
                Err(format!("provider {} pas encore implémenté (russh requis)", provider.nom()))
            }
        }
    }

    pub fn nom(&self) -> &'static str {
        self.nom
    }

    pub fn url(&self) -> Option<String> {
        match &self.interne {
            Interne::Bore(b) => b.url(),
        }
    }

    pub fn actif(&self) -> bool {
        match &self.interne {
            Interne::Bore(b) => b.actif(),
        }
    }

    pub fn arreter(&mut self) {
        match &mut self.interne {
            Interne::Bore(b) => b.arreter(),
        }
    }
}
