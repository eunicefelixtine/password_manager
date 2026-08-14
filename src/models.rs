use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Représente une entrée / un secret individuel dans le coffre-fort.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VaultEntry {
    pub service: String,   // Ex: "github.com", "gmail", "AWS"
    pub username: String,  // Ex: "eunice", "eunice@example.com"
    pub password: String,  // Le mot de passe associé
    pub notes: Option<String>, // Remarques ou notes optionnelles
}

/// Contient l'ensemble de la base de données déchiffrée en mémoire RAM.
#[derive(Serialize, Deserialize, Debug)]
pub struct Vault {
    pub entries: BTreeMap<String, VaultEntry>,
}

impl Vault {
    pub fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
        }
    }

    /// Ajoute ou met à jour une entrée dans le coffre.
    pub fn insert(&mut self, entry: VaultEntry) {
        self.entries.insert(entry.service.to_lowercase(), entry);
    }

    /// Récupère une entrée par son nom de service.
    pub fn get(&self, service: &str) -> Option<&VaultEntry> {
        self.entries.get(&service.to_lowercase())
    }

    /// Supprime une entrée du coffre.
    pub fn remove(&mut self, service: &str) -> Option<VaultEntry> {
        self.entries.remove(&service.to_lowercase())
    }
}
