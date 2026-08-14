use crate::crypto::{decrypt, derive_key, encrypt, generate_salt};
use crate::models::Vault;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;

pub const VAULT_FILE: &str = "vault.db";

/// Structure stockée en binaire sur le disque
#[derive(Serialize, Deserialize)]
struct EncryptedVaultData {
    salt: Vec<u8>,
    nonce: Vec<u8>,
    ciphertext: Vec<u8>,
}

/// Vérifie si le fichier de coffre-fort existe déjà.
pub fn vault_exists() -> bool {
    Path::new(VAULT_FILE).exists()
}

/// Supprime définitivement le fichier de coffre-fort du disque.
pub fn delete_vault() -> Result<(), Box<dyn Error>> {
    if Path::new(VAULT_FILE).exists() {
        std::fs::remove_file(VAULT_FILE)?;
    }
    Ok(())
}

/// Initialise un nouveau coffre-fort vide et le chiffre sur le disque.
pub fn init_vault(master_password: &str) -> Result<(), Box<dyn Error>> {
    if vault_exists() {
        return Err("Le fichier vault.db existe déjà !".into());
    }

    let vault = Vault::new();
    save_vault(&vault, master_password)
}

/// Chiffre et sauvegarde le coffre-fort en mémoire sur le disque.
pub fn save_vault(vault: &Vault, master_password: &str) -> Result<(), Box<dyn Error>> {
    // 1. Sérialisation du coffre en JSON (octets)
    let json_bytes = serde_json::to_vec(vault)?;

    // 2. Génération d'un nouveau sel et dérivation de la clé
    let salt = generate_salt();
    let key = derive_key(master_password, &salt)?;

    // 3. Chiffrement des données JSON
    let (ciphertext, nonce) = encrypt(&json_bytes, &key)?;

    // 4. Structure binaire à sauvegarder
    let encrypted_data = EncryptedVaultData {
        salt: salt.to_vec(),
        nonce: nonce.to_vec(),
        ciphertext,
    };

    // 5. Écriture sur disque
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(VAULT_FILE)?;

    let encoded_file_data = serde_json::to_vec(&encrypted_data)?;
    file.write_all(&encoded_file_data)?;

    Ok(())
}

/// Charge et déchiffre le coffre-fort depuis le disque.
pub fn load_vault(master_password: &str) -> Result<Vault, Box<dyn Error>> {
    if !vault_exists() {
        return Err("Aucun coffre-fort trouvé. Initialisez-en un avec 'pass-vault init'.".into());
    }

    let mut file = File::open(VAULT_FILE)?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;

    let encrypted_data: EncryptedVaultData = serde_json::from_slice(&buffer)
        .map_err(|_| "Format de fichier vault.db corrompu ou invalide.")?;

    let salt_array: [u8; 16] = encrypted_data.salt.try_into()
        .map_err(|_| "Taille de sel invalide.")?;

    let nonce_array: [u8; 12] = encrypted_data.nonce.try_into()
        .map_err(|_| "Taille de nonce invalide.")?;

    // 1. Reconstitution de la clé via le mot de passe maître + le sel extrait du fichier
    let key = derive_key(master_password, &salt_array)?;

    // 2. Déchiffrement
    let plaintext = decrypt(&encrypted_data.ciphertext, &key, &nonce_array)?;

    // 3. Désérialisation du JSON en structure Vault
    let vault: Vault = serde_json::from_slice(&plaintext)?;

    Ok(vault)
}
