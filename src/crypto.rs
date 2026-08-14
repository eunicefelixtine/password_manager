use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce
};
use argon2::{Argon2, Params};
use rand::RngCore;
use std::error::Error;

/// Dérive une clé 256-bit à partir du mot de passe maître et d'un sel en utilisant Argon2id.
pub fn derive_key(password: &str, salt_bytes: &[u8]) -> Result<[u8; 32], Box<dyn Error>> {
    let mut key = [0u8; 32];
    
    // Configuration recommandee pour Argon2
    let argon2 = Argon2::new(
        argon2::Algorithm::Argon2id,
        argon2::Version::V0x13,
        Params::new(19456, 2, 1, Some(32)).map_err(|e| e.to_string())?,
    );

    argon2
        .hash_password_into(password.as_bytes(), salt_bytes, &mut key)
        .map_err(|e| format!("Erreur lors de la derivation de clé: {}", e))?;

    Ok(key)
}

/// Chiffre du texte clair avec une clé de 32 octets via AES-256-GCM.
pub fn encrypt(data: &[u8], key_bytes: &[u8; 32]) -> Result<(Vec<u8>, [u8; 12]), Box<dyn Error>> {
    let cipher = Aes256Gcm::new_from_slice(key_bytes)
        .map_err(|e| format!("Taille de clé invalide: {}", e))?;
    
    // Generation d'un nonce aleatoire de 12 octets
    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, data)
        .map_err(|e| format!("Erreur de chiffrement: {}", e))?;

    Ok((ciphertext, nonce_bytes))
}

/// Déchiffre du texte chiffré avec la clé et le nonce.
pub fn decrypt(ciphertext: &[u8], key_bytes: &[u8; 32], nonce_bytes: &[u8; 12]) -> Result<Vec<u8>, Box<dyn Error>> {
    let cipher = Aes256Gcm::new_from_slice(key_bytes)
        .map_err(|e| format!("Taille de clé invalide: {}", e))?;
    let nonce = Nonce::from_slice(nonce_bytes);

    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| "Mot de passe maître incorrect ou données altérées !".to_string())?;

    Ok(plaintext)
}

/// Génère un sel aléatoire de 16 octets.
pub fn generate_salt() -> [u8; 16] {
    let mut salt = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut salt);
    salt
}
