use uq_security::capsule::*;

fn main() {
    let key = CapsuleKey::depuis_secret("secret-plateforme-test");
    // 1. Aller-retour numéro UQ
    let cap = sceller_avec(&key, b"UQ-12345678", AAD_NUMERO_UQ).unwrap();
    assert!(cap.starts_with("v1."));
    assert!(!cap.contains("UQ-"));
    assert_eq!(ouvrir_avec(&key, &cap, AAD_NUMERO_UQ).unwrap(), b"UQ-12345678");
    // 2. Nonce aléatoire → capsules différentes
    let cap2 = sceller_avec(&key, b"UQ-12345678", AAD_NUMERO_UQ).unwrap();
    assert_ne!(cap, cap2);
    // 3. Mauvais AAD rejeté
    assert!(ouvrir_avec(&key, &cap, b"autre").is_err());
    // 4. Altération rejetée
    let mut c: Vec<char> = cap.chars().collect();
    let i = c.len() - 3;
    c[i] = if c[i] == 'A' { 'B' } else { 'A' };
    let cap3: String = c.into_iter().collect();
    assert!(ouvrir_avec(&key, &cap3, AAD_NUMERO_UQ).is_err());
    // 5. Mauvaise clé rejetée
    let k2 = CapsuleKey::depuis_secret("autre");
    assert!(ouvrir_avec(&k2, &cap, AAD_NUMERO_UQ).is_err());
    // 6. Helpers uq
    let cap_uq = sceller_avec(&key, "UQ-99999999".as_bytes(), AAD_NUMERO_UQ).unwrap();
    assert_eq!(String::from_utf8(ouvrir_avec(&key, &cap_uq, AAD_NUMERO_UQ).unwrap()).unwrap(), "UQ-99999999");
    println!("capsule OK — format: {}...", &cap[..20]);
}
