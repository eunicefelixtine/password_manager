# 🔐 password_manager

Un gestionnaire de mots de passe léger, sécurisé et interactif en ligne de commande (CLI), développé en **Rust**. 

`password_manager` permet de stocker, générer et gérer vos identifiants en toute sécurité grâce à des algorithmes de chiffrement modernes. Les mots de passe récupérés sont automatiquement copiés dans le presse-papier puis effacés après 15 secondes pour éviter tout risque de fuite.

---

## 🛡️ Architecture de Sécurité & Cryptographie

Toutes vos données sont chiffrées localement dans un fichier binaire `vault.db`. Le mot de passe maître n'est **jamais stocké en clair**.

[Mot de Passe Maître] + [Sel Aléatoire (Salt)]
│
▼ (Argon2id)
[Clé Symétrique 256-bit]
│
▼ (AES-256-GCM + Nonce unique)
[Données Chiffrées] ──► vault.db


* **Argon2id** : Dérivation de clé à haute résistance contre les attaques par force brute et GPU.
* **AES-256-GCM** : Chiffrement authentifié garantissant à la fois la confidentialité et l'intégrité des données.
* **Stockage Volatile** : Le coffre déchiffré existe uniquement en mémoire RAM pendant la durée d'exécution de la commande.

---

## 📦 Installation & Compilation

### Depuis les sources
```bash
git clone [https://github.com/eunicefelixtine/password_manager.git](https://github.com/eunicefelixtine/password_manager.git)
cd password_manager
cargo build --release
🚀 Guide d'Utilisation
1. Initialiser le coffre-fort
Crée le fichier chiffré vault.db et définit le mot de passe maître :

Bash
cargo run -- init
2. Générer un mot de passe fort
Génère un mot de passe aléatoire de la longueur de votre choix (par défaut : 16) :

Bash
cargo run -- generate -l 20
3. Ajouter un secret
Enregistre un identifiant et des notes pour un service donné :

Bash
cargo run -- add -s github -u eunice --notes "Compte pro"
4. Lister les services
Affiche l'ensemble des comptes enregistrés :

Bash
cargo run -- list
5. Récupérer un mot de passe
Affiche l'identifiant et copie le mot de passe dans le presse-papier. Il sera automatiquement effacé au bout de 15 secondes :

Bash
cargo run -- get github
6. Supprimer une entrée
Retire définitivement un service du coffre :

Bash
cargo run -- remove github
📋 Métadonnées du Projet
Auteur : Eunice NZEUTEM

Langage : Rust (Edition 2021)

Licence : MIT

⚠️ Avertissement de Sécurité
Si vous perdez votre mot de passe maître, il sera impossible de récupérer vos secrets. Conservez-le en lieu sûr !
