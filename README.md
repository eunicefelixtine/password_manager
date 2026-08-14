# 🔐 password_manage

Un gestionnaire de mots de passe léger, sécurisé et **interactif** en ligne de commande (CLI), développé en **Rust**.

`password_manage` est un coffre-fort chiffré : une seule commande lance une session interactive dans laquelle vous tapez directement vos commandes de gestion des secrets. Les mots de passe récupérés sont automatiquement copiés dans le presse-papier puis effacés après 15 secondes pour éviter tout risque de fuite.

---

## ✨ Fonctionnalités

- **Session interactive** : le programme se lance une seule fois, le mot de passe maître est demandé une seule fois, puis vous tapez vos commandes.
- **Aide intégrée** : toutes les commandes et leur rôle sont rappelés au démarrage et à tout moment avec `help`.
- **Gestion des secrets** : ajouter, consulter, lister, rechercher, modifier et supprimer des mots de passe.
- **Générateur de mots de passe forts** : garantit au moins une majuscule, une minuscule, un chiffre et un symbole.
- **Gestion du coffre-fort** : verrouiller, déverrouiller, changer le mot de passe maître, exporter, supprimer.
- **Presse-papier sécurisé** : copie automatique du mot de passe, effacé après 15 secondes.
- **Saisie masquée** : les mots de passe ne sont jamais affichés à l'écran lors de la saisie.

---

## 🛡️ Architecture de Sécurité & Cryptographie

Toutes vos données sont chiffrées localement dans un fichier binaire `vault.db`. Le mot de passe maître n'est **jamais stocké en clair**.

```
[Mot de Passe Maître] + [Sel Aléatoire (Salt)]
│
▼ (Argon2id)
[Clé Symétrique 256-bit]
│
▼ (AES-256-GCM + Nonce unique)
[Données Chiffrées] ──► vault.db
```

* **Argon2id** : dérivation de clé à haute résistance contre les attaques par force brute et GPU.
* **AES-256-GCM** : chiffrement authentifié garantissant à la fois la confidentialité et l'intégrité des données.
* **Stockage volatile** : le coffre déchiffré n'existe qu'en mémoire RAM, pendant la durée de la session. La commande `lock` efface ces données de la mémoire.
* Le fichier `vault.db` est ignoré par Git (`.gitignore`) : vos secrets ne doivent jamais être versionnés.

---

## 📦 Installation & Compilation

### Depuis crates.io
```bash
cargo install password_manage
```

### Depuis les sources
```bash
git clone https://github.com/eunicefelixtine/password_manager.git
cd password_manager
cargo build --release
```

Le binaire est généré dans `target/release/password_manage`.

---

## 🚀 Guide d'Utilisation

### 1. Lancer le coffre-fort

```bash
cargo run
# ou avec le binaire compilé :
./target/release/password_manage
```

Au démarrage, le programme affiche la liste complète des commandes, puis :

- **Première utilisation** : aucun coffre-fort n'existe, tapez `init` pour en créer un et définir le mot de passe maître.
- **Utilisations suivantes** : le mot de passe maître est demandé pour déverrouiller le coffre.

Vous arrivez ensuite sur l'invite interactif :

```
pass-vault 🔓>
```

### 2. Commandes disponibles

| Commande | Rôle |
| --- | --- |
| `init` | Créer un nouveau coffre-fort (définit le mot de passe maître) |
| `unlock` | Déverrouiller le coffre avec le mot de passe maître |
| `lock` | Verrouiller le coffre et effacer les données de la mémoire |
| `chpass` | Changer le mot de passe maître |
| `export` | Afficher tout le contenu du coffre en clair |
| `wipe` | Supprimer définitivement le coffre-fort (confirmation `OUI`) |
| `status` | Afficher l'état du coffre (verrouillé/déverrouillé, nombre de secrets) |
| `add` | Ajouter ou modifier un secret (saisie guidée, génération auto possible) |
| `get <service>` | Afficher un secret et copier le mot de passe dans le presse-papier |
| `list` | Lister tous les secrets |
| `search <terme>` | Rechercher par service ou identifiant |
| `remove <service>` | Supprimer un secret |
| `gen [longueur]` | Générer un mot de passe fort (16 caractères par défaut) |
| `help` | Afficher l'aide et le rappel des commandes |
| `version` | Afficher la version du programme |
| `quit` | Quitter la session |

### 3. Exemple de session

```
============================================================
  pass-vault — Coffre-fort de mots de passe chiffré
  AES-256-GCM + Argon2id
============================================================
Commandes disponibles :
  ...

ℹ️  Aucun coffre-fort détecté. Tapez 'init' pour en créer un.
pass-vault 🔒> init
Définissez le mot de passe maître : ********
Confirmez le mot de passe maître : ********
✅ Coffre-fort créé et chiffré dans vault.db .
pass-vault 🔓> add
Nom du service (ex: github.com) : github.com
Identifiant (ex: eunice@example.com) : eunice
Mot de passe (vide pour générer automatiquement) : 
🔑 Mot de passe généré : DF2q015v|ef{o]A-bPSX
📋 Copié dans le presse-papier (effacé après 15 s).
Notes (facultatif) : Compte pro
✅ Secret 'github.com' enregistré.
pass-vault 🔓> get github.com

--- Détails du compte ---
Service    : github.com
Identifiant: eunice
📋 Copié dans le presse-papier (effacé après 15 s).
pass-vault 🔓> quit

👋 À bientôt !
```

---

## 📋 Métadonnées du Projet

* **Auteur** : Eunice NZEUTEM
* **Langage** : Rust (Edition 2021)
* **Licence** : MIT

---

## ⚠️ Avertissement de Sécurité

Si vous perdez votre mot de passe maître, il sera **impossible** de récupérer vos secrets. Conservez-le en lieu sûr !
