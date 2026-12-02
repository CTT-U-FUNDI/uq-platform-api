// ============================================================
// 🔐 SHAMIR SECRET SHARING — GF(256), seuil k/n
// ============================================================
//
// Découpe un secret en n parts dont k suffisent à le reconstruire.
// Implémentation standard : polynôme aléatoire de degré k-1 sur GF(2^8)
// (polynôme irréductible 0x11B, générateur 0x03) — le même que les
// bibliothèques de référence (ssss, hashicorp vault).
//
// Format d'une part : "UQ1-<index>-<hex>" — index ∈ [1..n], jamais 0
// (le point x=0 est réservé au secret lui-même).
// ============================================================

/// Multiplication dans GF(2^8) modulo x^8+x^4+x^3+x+1 (0x11B).
fn gf_mul(a: u8, b: u8) -> u8 {
    let mut a = a as u16;
    let mut b = b as u16;
    let mut p: u16 = 0;
    for _ in 0..8 {
        if b & 1 == 1 {
            p ^= a;
        }
        let carry = a & 0x80 != 0;
        a <<= 1;
        if carry {
            a ^= 0x11B;
        }
        b >>= 1;
    }
    (p & 0xFF) as u8
}

fn gf_pow(mut a: u8, mut e: u8) -> u8 {
    let mut r = 1u8;
    while e > 0 {
        if e & 1 == 1 {
            r = gf_mul(r, a);
        }
        a = gf_mul(a, a);
        e >>= 1;
    }
    r
}

fn gf_inv(a: u8) -> u8 {
    gf_pow(a, 254) // a^254 = a^-1 dans GF(2^8)*
}

/// Divise `secret` en n parts, k suffisantes. Retourne Vec<(index, part)>.
pub fn split(secret: &[u8], k: usize, n: usize) -> Result<Vec<(u8, Vec<u8>)>, String> {
    if secret.is_empty() {
        return Err("SECRET_VIDE".into());
    }
    if k < 2 || n < k || n > 255 {
        return Err("SEUIL_INVALIDE".into());
    }
    use rand::RngCore;
    // Un polynôme aléatoire de degré k-1 PAR OCTET du secret :
    // coeffs[0] = l'octet, coeffs[1..k] aléatoires. Part(x) = Σ c_i·x^i.
    let mut result: Vec<Vec<u8>> = vec![Vec::new(); n];
    for &s in secret {
        let mut coeffs = vec![0u8; k];
        coeffs[0] = s;
        for c in coeffs.iter_mut().skip(1) {
            let mut b = [0u8; 1];
            rand::rngs::OsRng.fill_bytes(&mut b);
            *c = b[0];
        }
        for (i, part) in result.iter_mut().enumerate() {
            let x = (i + 1) as u8;
            let mut y = 0u8;
            let mut xp = 1u8;
            for c in &coeffs {
                y ^= gf_mul(*c, xp);
                xp = gf_mul(xp, x);
            }
            part.push(y);
        }
    }
    Ok(result
        .into_iter()
        .enumerate()
        .map(|(i, p)| ((i + 1) as u8, p))
        .collect())
}

/// Recombine k parts au moins. `shares` = [(index, bytes)] — tous les
/// parts doivent avoir la même longueur ; on tronque au plus petit k.
/// Retourne le secret ou Err.
pub fn combine(shares: &[(u8, Vec<u8>)]) -> Result<Vec<u8>, String> {
    if shares.len() < 2 {
        return Err("SEUIL_NON_ATTEINT".into());
    }
    let len = shares.iter().map(|(_, p)| p.len()).min().unwrap_or(0);
    if len == 0 {
        return Err("PARTS_VIDES".into());
    }
    // Lagrange en x=0 : secret_i = Σ_j y_j * Π_{m≠j} (0 - x_m)/(x_j - x_m)
    // En GF(2^8), soustraction = addition (XOR).
    let mut secret = vec![0u8; len];
    for byte_idx in 0..len {
        let mut acc = 0u8;
        for (j, (xj, pj)) in shares.iter().enumerate() {
            let mut num = 1u8;
            let mut den = 1u8;
            for (m, (xm, _)) in shares.iter().enumerate() {
                if m == j {
                    continue;
                }
                // num *= (0 + xm) = xm ; den *= (xj + xm)
                num = gf_mul(num, *xm);
                den = gf_mul(den, xj ^ xm);
            }
            if den == 0 {
                return Err("PARTS_EN_DOUBLE".into()); // même index en double
            }
            acc ^= gf_mul(pj[byte_idx], gf_mul(num, gf_inv(den)));
        }
        secret[byte_idx] = acc;
    }
    Ok(secret)
}

/// Encode une part pour transport/affichage : "UQ1-<idx>-<hex>".
pub fn encoder_part(index: u8, part: &[u8]) -> String {
    let hex: String = part.iter().map(|b| format!("{:02x}", b)).collect();
    format!("UQ1-{}-{}", index, hex)
}

/// Décode "UQ1-<idx>-<hex>" → (index, bytes). Accepte aussi le format
/// nu "<idx>:<hex>".
pub fn decoder_part(texte: &str) -> Result<(u8, Vec<u8>), String> {
    let t = texte.trim();
    let corps = t
        .strip_prefix("UQ1-")
        .or_else(|| t.strip_prefix("uq1-"))
        .unwrap_or(t);
    let (idx_s, hex) = corps
        .split_once('-')
        .or_else(|| corps.split_once(':'))
        .ok_or("FORMAT_PART_INVALIDE")?;
    let index: u8 = idx_s.parse().map_err(|_| "INDEX_INVALIDE".to_string())?;
    if index == 0 {
        return Err("INDEX_INVALIDE".into());
    }
    let cleaned: String = hex.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if cleaned.len() % 2 != 0 || cleaned.is_empty() {
        return Err("HEX_INVALIDE".into());
    }
    let bytes = (0..cleaned.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&cleaned[i..i + 2], 16).unwrap_or(0))
        .collect();
    Ok((index, bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seuil_3_sur_5() {
        let secret = b"uq-vault-secret-32-bytes-test!!!!!".to_vec();
        let parts = split(&secret, 3, 5).unwrap();
        assert_eq!(parts.len(), 5);
        // N'importe quels 3 parts reconstruisent le secret.
        for combo in [vec![0usize, 1, 2], vec![0, 3, 4], vec![1, 2, 4], vec![0, 1, 3, 4]] {
            let shares: Vec<(u8, Vec<u8>)> =
                combo.iter().map(|&i| parts[i].clone()).collect();
            assert_eq!(combine(&shares).unwrap(), secret, "combo {:?}", combo);
        }
        // 2 parts ne suffisent pas → résultat faux (pas d'erreur, juste faux).
        let shares2: Vec<(u8, Vec<u8>)> = vec![parts[0].clone(), parts[1].clone()];
        assert_ne!(combine(&shares2).unwrap(), secret);
    }

    #[test]
    fn codec_part() {
        let p = encoder_part(3, &[0xde, 0xad, 0xbe, 0xef]);
        let (i, b) = decoder_part(&p).unwrap();
        assert_eq!(i, 3);
        assert_eq!(b, vec![0xde, 0xad, 0xbe, 0xef]);
    }
}
