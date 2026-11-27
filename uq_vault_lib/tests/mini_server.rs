use uq_vault::db_p2p::DbP2p;
use uq_vault::mini_server::signature_attendue;

#[actix_web::test]
async fn db_store_retrieve_delete() {
    let mut db = DbP2p::new();
    let blob = b"blob-chiffre-de-test".to_vec();
    let id = db.store(blob.clone(), Some("UQ-TEST".into()), Some("sig".into())).unwrap();
    assert_eq!(id, DbP2p::id_de(&blob));
    assert_eq!(db.retrieve(&id).unwrap(), blob);
    db.marquer_acces(&id);
    assert_eq!(db.meta_de(&id).unwrap().acces, 1);
    db.delete(&id).unwrap();
    assert!(db.retrieve(&id).is_err());
}

#[actix_web::test]
async fn db_idempotent() {
    let mut db = DbP2p::new();
    let blob = vec![1u8; 100];
    let id1 = db.store(blob.clone(), None, None).unwrap();
    let used1 = db.storage_used;
    let id2 = db.store(blob, None, None).unwrap(); // même contenu
    assert_eq!(id1, id2);
    assert_eq!(db.storage_used, used1); // pas de double comptage
}

#[actix_web::test]
async fn db_quota() {
    let mut db = DbP2p::new();
    db.storage_max = 50;
    assert!(db.store(vec![0u8; 60], None, None).is_err());
}

#[test]
fn signature_canonique_stable() {
    // La convention doit matcher mini_server::autorise :
    // sha256(secret | "{METHOD}:{path}:{ts}:{sha256(body)}")
    let secret = "mon-secret";
    let msg = "POST:/fragment:1700000000:abc123";
    let sig = signature_attendue(secret, msg);
    assert_eq!(sig.len(), 64);
    // déterministe
    assert_eq!(sig, signature_attendue(secret, msg));
    // différent secret → différent sig
    assert_ne!(sig, signature_attendue("autre", msg));
}
