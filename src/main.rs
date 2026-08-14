mod crypto;
mod models;
mod storage;

use arboard::Clipboard;
use colored::*;
use models::{Vault, VaultEntry};
use rand::seq::SliceRandom;
use rand::Rng;
use rpassword::prompt_password;
use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;
use std::error::Error;
use std::io::{BufRead, IsTerminal, Write};
use std::thread;
use std::time::Duration;

use storage::{delete_vault, init_vault, load_vault, save_vault, vault_exists, VAULT_FILE};

const PROMPT_UNLOCKED: &str = "pass-vault 🔓> ";
const PROMPT_LOCKED: &str = "pass-vault 🔒> ";

/// État de la session interactive : le coffre déchiffré ne vit qu'en mémoire.
struct Session {
    vault: Option<Vault>,
    master_password: Option<String>,
}

impl Session {
    fn new_empty() -> Self {
        Self {
            vault: None,
            master_password: None,
        }
    }

    fn unlocked(&self) -> bool {
        self.vault.is_some()
    }

    fn lock(&mut self) {
        self.vault = None;
        self.master_password = None;
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    print_banner();
    print_help();
    println!();

    let mut session = Session::new_empty();
    if vault_exists() {
        println!(
            "{}",
            "🔒 Un coffre-fort existe. Saisissez le mot de passe maître pour le déverrouiller."
                .yellow()
        );
        if let Err(e) = cmd_unlock(&mut session) {
            eprintln!("{} {}", "❌".red(), e);
        }
    } else {
        println!(
            "{}",
            "ℹ️  Aucun coffre-fort détecté. Tapez 'init' pour en créer un.".yellow()
        );
    }

    if let Err(e) = run_repl(&mut session) {
        eprintln!("{} {}", "❌ Erreur fatale :".red().bold(), e);
    }

    println!("\n{}", "👋 À bientôt !".cyan());
    Ok(())
}

/// Boucle de lecture des commandes. Gère l'historique (rustyline) et le mode pipé.
fn run_repl(session: &mut Session) -> Result<(), Box<dyn Error>> {
    let interactive = std::io::stdin().is_terminal();
    let mut rl = if interactive {
        Some(DefaultEditor::new()?)
    } else {
        None
    };
    let stdin = std::io::stdin();

    loop {
        let prompt = if session.unlocked() {
            PROMPT_UNLOCKED
        } else {
            PROMPT_LOCKED
        };

        let line = match rl.as_mut() {
            Some(rl) => match rl.readline(prompt) {
                Ok(line) => {
                    let _ = rl.add_history_entry(line.as_str());
                    line
                }
                Err(ReadlineError::Eof) | Err(ReadlineError::Interrupted) => break,
                Err(e) => return Err(e.into()),
            },
            None => {
                print!("{}", prompt);
                std::io::stdout().flush()?;
                let mut buf = String::new();
                let n = stdin.lock().read_line(&mut buf)?;
                if n == 0 {
                    break;
                }
                buf
            }
        };

        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let mut parts = trimmed.splitn(2, char::is_whitespace);
        let cmd = parts.next().unwrap_or("").to_lowercase();
        let arg = parts.next().unwrap_or("");

        if matches!(cmd.as_str(), "quit" | "exit" | "q" | "bye") {
            break;
        }

        match dispatch(session, &cmd, arg) {
            Ok(()) => {}
            Err(e) => eprintln!("{} {}", "❌".red(), e),
        }
    }

    Ok(())
}

fn dispatch(session: &mut Session, cmd: &str, arg: &str) -> Result<(), String> {
    match cmd {
        "init" => cmd_init(session),
        "unlock" => cmd_unlock(session),
        "lock" => cmd_lock(session),
        "chpass" | "change-password" | "change-master-password" => cmd_chpass(session),
        "add" | "a" => cmd_add(session),
        "get" | "g" => cmd_get(session, arg),
        "list" | "ls" => cmd_list(session),
        "search" | "find" => cmd_search(session, arg),
        "remove" | "rm" | "del" => cmd_remove(session, arg),
        "gen" | "generate" => cmd_gen(session, arg),
        "status" | "info" => cmd_status(session),
        "export" => cmd_export(session),
        "wipe" => cmd_wipe(session),
        "help" | "h" | "?" => {
            print_help();
            Ok(())
        }
        "version" => {
            println!("pass-vault {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        _ => Err(format!(
            "Commande inconnue : '{}'. Tapez 'help' pour voir les commandes disponibles.",
            cmd
        )),
    }
}

// ---------- Commandes de gestion du coffre-fort ----------

fn cmd_init(session: &mut Session) -> Result<(), String> {
    if session.unlocked() {
        return Err("Le coffre est déjà déverrouillé.".into());
    }
    if vault_exists() {
        return Err(
            "Un coffre-fort existe déjà sur le disque. Tapez 'unlock' pour le déverrouiller."
                .into(),
        );
    }

    let pass1 = prompt_password("Définissez le mot de passe maître : ").map_err(e_str)?;
    let pass2 = prompt_password("Confirmez le mot de passe maître : ").map_err(e_str)?;

    if pass1 != pass2 {
        return Err("Les mots de passe ne correspondent pas.".into());
    }
    if pass1.len() < 8 {
        return Err("Le mot de passe maître doit faire au moins 8 caractères.".into());
    }

    init_vault(&pass1).map_err(e_str)?;
    session.vault = Some(Vault::new());
    session.master_password = Some(pass1);

    println!(
        "{}",
        format!("✅ Coffre-fort créé et chiffré dans {} .", VAULT_FILE).green().bold()
    );
    Ok(())
}

fn cmd_unlock(session: &mut Session) -> Result<(), String> {
    if session.unlocked() {
        return Err("Le coffre est déjà déverrouillé.".into());
    }
    if !vault_exists() {
        return Err("Aucun coffre-fort sur le disque. Tapez 'init' pour en créer un.".into());
    }

    loop {
        let pass = prompt_password("Mot de passe maître : ").map_err(e_str)?;
        match load_vault(&pass) {
            Ok(vault) => {
                session.vault = Some(vault);
                session.master_password = Some(pass);
                println!("{}", "✅ Coffre-fort déverrouillé.".green().bold());
                return Ok(());
            }
            Err(_) => {
                println!("{}", "❌ Mot de passe maître incorrect.".red());
                if !confirm("Réessayer ?", true) {
                    return Err("Déverrouillage annulé.".into());
                }
            }
        }
    }
}

fn cmd_lock(session: &mut Session) -> Result<(), String> {
    if !session.unlocked() {
        return Err("Le coffre est déjà verrouillé.".into());
    }
    save_session(session)?;
    session.lock();
    println!("{}", "🔒 Coffre-fort verrouillé. Les données ont été effacées de la mémoire.".yellow());
    Ok(())
}

fn cmd_chpass(session: &mut Session) -> Result<(), String> {
    require_unlocked(session)?;

    let current = prompt_password("Mot de passe maître actuel : ").map_err(e_str)?;
    if current != *session.master_password.as_ref().unwrap() {
        return Err("Mot de passe maître actuel incorrect.".into());
    }

    let new1 = prompt_password("Nouveau mot de passe maître : ").map_err(e_str)?;
    let new2 = prompt_password("Confirmez le nouveau mot de passe maître : ").map_err(e_str)?;

    if new1 != new2 {
        return Err("Les mots de passe ne correspondent pas.".into());
    }
    if new1.len() < 8 {
        return Err("Le mot de passe maître doit faire au moins 8 caractères.".into());
    }
    if new1 == current {
        return Err("Le nouveau mot de passe est identique à l'actuel.".into());
    }

    let vault = session.vault.as_ref().unwrap();
    save_vault(vault, &new1).map_err(e_str)?;
    session.master_password = Some(new1);

    println!("{}", "✅ Mot de passe maître modifié et coffre ré-enregistré.".green().bold());
    Ok(())
}

fn cmd_export(session: &mut Session) -> Result<(), String> {
    require_unlocked(session)?;
    let vault = session.vault.as_ref().unwrap();

    if vault.entries.is_empty() {
        println!("{}", "ℹ️  Le coffre-fort est vide.".yellow());
        return Ok(());
    }

    println!("{}", "\n⚠️  ATTENTION : le contenu suivant est affiché EN CLAIR.".red().bold());
    println!("{}", "   Assurez-vous que personne ne regarde votre écran.\n".red());

    for entry in vault.entries.values() {
        println!("Service      : {}", entry.service.yellow());
        println!("Identifiant  : {}", entry.username.green());
        println!("Mot de passe : {}", entry.password.bold());
        if let Some(n) = &entry.notes {
            println!("Notes        : {}", n);
        }
        println!("{}", "---------------------------------------------".dimmed());
    }

    println!(
        "{}",
        format!("Export de {} secret(s) terminé.", vault.entries.len()).cyan()
    );
    Ok(())
}

fn cmd_wipe(session: &mut Session) -> Result<(), String> {
    if !session.unlocked() {
        return Err(
            "Le coffre doit être déverrouillé avant de le supprimer. Tapez 'unlock' d'abord."
                .into(),
        );
    }
    if !vault_exists() {
        return Err("Aucun coffre-fort sur le disque.".into());
    }

    println!(
        "{}",
        "\n⚠️  Cette action supprime DÉFINITIVEMENT le coffre-fort et tous vos secrets !".red().bold()
    );
    let answer = read_input("Tapez 'OUI' pour confirmer la suppression : ")?;
    if answer.trim().to_uppercase() != "OUI" {
        return Err("Suppression annulée.".into());
    }

    delete_vault().map_err(e_str)?;
    session.lock();
    println!("{}", "🗑️  Coffre-fort supprimé du disque.".green().bold());
    Ok(())
}

fn cmd_status(session: &mut Session) -> Result<(), String> {
    let state = if session.unlocked() {
        "🔓 déverrouillé"
    } else if vault_exists() {
        "🔒 verrouillé"
    } else {
        "⚠️  aucun coffre-fort sur le disque"
    };
    let count = session.vault.as_ref().map_or(0, |v| v.entries.len());

    println!("{}", "\n--- État du coffre-fort ---".cyan().bold());
    println!("Fichier      : {}", VAULT_FILE);
    println!("État         : {}", state);
    println!("Secrets      : {}", count);
    println!("Algorithme   : AES-256-GCM / Argon2id");
    Ok(())
}

// ---------- Commandes de gestion des mots de passe ----------

fn cmd_add(session: &mut Session) -> Result<(), String> {
    require_unlocked(session)?;

    let service = ask_required("Nom du service (ex: github.com) : ")?;
    let username = ask_required("Identifiant (ex: eunice@example.com) : ")?;

    let password = loop {
        let manual = read_input("Mot de passe (vide pour générer automatiquement) : ")?;
        if manual.is_empty() {
            let generated = generate_password(16);
            println!(
                "{} {}",
                "🔑 Mot de passe généré :".cyan().bold(),
                generated.green().bold()
            );
            copy_to_clipboard(&generated);
            break generated;
        }
        let confirm = prompt_password("Confirmez le mot de passe : ").map_err(e_str)?;
        if confirm == manual {
            break manual;
        }
        println!("{}", "❌ Les mots de passe ne correspondent pas. Réessayez.".red());
    };

    let notes = ask_optional("Notes (facultatif) : ")?;

    let exists = session
        .vault
        .as_ref()
        .unwrap()
        .entries
        .contains_key(&service.to_lowercase());
    if exists
        && !confirm(
            &format!("Le service '{}' existe déjà. Remplacer ?", service),
            false,
        )
    {
        return Err("Ajout annulé.".into());
    }

    session.vault.as_mut().unwrap().insert(VaultEntry {
        service: service.clone(),
        username,
        password,
        notes,
    });
    save_session(session)?;
    println!("{}", format!("✅ Secret '{}' enregistré.", service).green());
    Ok(())
}

fn cmd_get(session: &mut Session, service: &str) -> Result<(), String> {
    require_unlocked(session)?;
    let service = service.trim();
    if service.is_empty() {
        return Err("Usage : get <service>".into());
    }

    let entry = session
        .vault
        .as_ref()
        .unwrap()
        .get(service)
        .cloned()
        .ok_or_else(|| {
            format!(
                "Aucun secret pour '{}'. Tapez 'list' pour voir les services.",
                service
            )
        })?;

    println!("\n{}", "--- Détails du compte ---".cyan().bold());
    println!("Service    : {}", entry.service.yellow());
    println!("Identifiant: {}", entry.username.green());
    if let Some(n) = &entry.notes {
        println!("Notes      : {}", n);
    }
    copy_to_clipboard(&entry.password);
    Ok(())
}

fn cmd_list(session: &mut Session) -> Result<(), String> {
    require_unlocked(session)?;
    let vault = session.vault.as_ref().unwrap();

    if vault.entries.is_empty() {
        println!(
            "{}",
            "ℹ️  Le coffre-fort est vide. Tapez 'add' pour ajouter un secret.".yellow()
        );
        return Ok(());
    }

    println!("\n{}", "📋 Liste des secrets :".cyan().bold());
    let refs: Vec<&VaultEntry> = vault.entries.values().collect();
    print_table(&refs);
    println!("{}", format!("\nTotal : {} secret(s).", refs.len()).cyan());
    Ok(())
}

fn cmd_search(session: &mut Session, term: &str) -> Result<(), String> {
    require_unlocked(session)?;
    let term = term.trim().to_lowercase();
    if term.is_empty() {
        return Err("Usage : search <terme>".into());
    }

    let matches: Vec<&VaultEntry> = session
        .vault
        .as_ref()
        .unwrap()
        .entries
        .values()
        .filter(|e| {
            e.service.to_lowercase().contains(&term)
                || e.username.to_lowercase().contains(&term)
        })
        .collect();

    if matches.is_empty() {
        println!("{}", format!("🔍 Aucun résultat pour '{}'.", term).yellow());
    } else {
        println!(
            "\n{}",
            format!("🔍 {} résultat(s) pour '{}' :", matches.len(), term).cyan().bold()
        );
        print_table(&matches);
    }
    Ok(())
}

fn cmd_remove(session: &mut Session, service: &str) -> Result<(), String> {
    require_unlocked(session)?;
    let service = service.trim();
    if service.is_empty() {
        return Err("Usage : remove <service>".into());
    }

    if !session
        .vault
        .as_ref()
        .unwrap()
        .entries
        .contains_key(&service.to_lowercase())
    {
        return Err(format!(
            "Le service '{}' n'existe pas. Tapez 'list' pour voir les secrets.",
            service
        ));
    }

    if !confirm(&format!("Supprimer le secret '{}' ?", service), false) {
        return Err("Suppression annulée.".into());
    }

    session.vault.as_mut().unwrap().remove(service);
    save_session(session)?;
    println!("{}", format!("🗑️  Secret '{}' supprimé.", service).green());
    Ok(())
}

fn cmd_gen(session: &mut Session, arg: &str) -> Result<(), String> {
    let length: usize = match arg.trim().parse::<usize>() {
        Ok(n) => n.clamp(4, 128),
        Err(_) => {
            println!("{}", "⚠️  Longueur invalide, utilisation de 16 caractères.".yellow());
            16
        }
    };

    let password = generate_password(length);
    println!(
        "\n{} {}",
        "🔑 Mot de passe généré :".cyan().bold(),
        password.green().bold()
    );
    copy_to_clipboard(&password);

    if session.unlocked()
        && confirm("Enregistrer ce mot de passe dans le coffre ?", false)
    {
        let service = ask_required("Nom du service (ex: github.com) : ")?;
        let username = ask_required("Identifiant : ")?;
        let notes = ask_optional("Notes (facultatif) : ")?;
        session.vault.as_mut().unwrap().insert(VaultEntry {
            service: service.clone(),
            username,
            password,
            notes,
        });
        save_session(session)?;
        println!("{}", format!("✅ Secret '{}' enregistré.", service).green());
    }
    Ok(())
}

// ---------- Aide ----------

fn print_help() {
    println!();
    println!("{}", "Commandes disponibles :".cyan().bold());
    println!();
    println!("{}", "  Mots de passe :".bold());
    println!("    add | a                 Ajouter ou modifier un secret");
    println!("    get | g <service>       Afficher un secret et copier le mot de passe");
    println!("    list | ls               Lister tous les secrets");
    println!("    search <terme>          Rechercher par service ou identifiant");
    println!("    remove | rm <service>   Supprimer un secret");
    println!("    gen | generate [n]      Générer un mot de passe fort");
    println!();
    println!("{}", "  Coffre-fort :".bold());
    println!("    lock                    Verrouiller le coffre (données effacées de la mémoire)");
    println!("    unlock                  Déverrouiller avec le mot de passe maître");
    println!("    chpass                  Changer le mot de passe maître");
    println!("    export                  Afficher tout le contenu en clair");
    println!("    wipe                    Supprimer définitivement le coffre-fort");
    println!("    init                    Créer un nouveau coffre-fort");
    println!();
    println!("{}", "  Divers :".bold());
    println!("    status                  Afficher l'état du coffre");
    println!("    help | h | ?            Afficher cette aide");
    println!("    version                 Afficher la version");
    println!("    quit | exit | q         Quitter");
    println!();
}

// ---------- Fonctions utilitaires ----------

fn print_banner() {
    println!("{}", "============================================================".cyan());
    println!("{}", "  pass-vault — Coffre-fort de mots de passe chiffré".bold());
    println!("{}", "  AES-256-GCM + Argon2id".dimmed());
    println!("{}", "============================================================".cyan());
    println!("Tapez 'help' à tout moment pour voir les commandes disponibles.\n");
}

fn print_table(entries: &[&VaultEntry]) {
    println!("{:<3} {:<22} {:<28}", "#", "SERVICE", "IDENTIFIANT");
    println!("{:-<3} {:-<22} {:-<28}", "-", "-", "-");
    for (i, entry) in entries.iter().enumerate() {
        println!(
            "{:<3} {:<22} {:<28}",
            i + 1,
            entry.service.yellow(),
            entry.username.green()
        );
    }
}

fn copy_to_clipboard(text: &str) {
    let mut clipboard = match Clipboard::new() {
        Ok(cb) => cb,
        Err(_) => {
            println!(
                "{}",
                "⚠️  Presse-papier indisponible. Mot de passe affiché ci-dessous :".yellow()
            );
            println!("{}", text.bold());
            return;
        }
    };

    if clipboard.set_text(text).is_err() {
        println!(
            "{}",
            "⚠️  Échec de copie dans le presse-papier. Mot de passe affiché ci-dessous :".yellow()
        );
        println!("{}", text.bold());
        return;
    }

    println!("{}", "📋 Copié dans le presse-papier (effacé après 15 s).".green().bold());
    let to_clear = text.to_string();
    thread::spawn(move || {
        thread::sleep(Duration::from_secs(15));
        if let Ok(current) = clipboard.get_text() {
            if current == to_clear {
                let _ = clipboard.set_text("");
            }
        }
    });
}

fn save_session(session: &Session) -> Result<(), String> {
    if let (Some(vault), Some(master)) = (&session.vault, &session.master_password) {
        save_vault(vault, master).map_err(e_str)?;
    }
    Ok(())
}

fn require_unlocked(session: &Session) -> Result<(), String> {
    if session.unlocked() {
        Ok(())
    } else if vault_exists() {
        Err("Le coffre est verrouillé. Tapez 'unlock' pour le déverrouiller.".into())
    } else {
        Err("Aucun coffre-fort. Tapez 'init' pour en créer un.".into())
    }
}

fn read_input(prompt: &str) -> Result<String, String> {
    print!("{}", prompt);
    std::io::stdout().flush().map_err(e_str)?;
    let mut line = String::new();
    let n = std::io::stdin().lock().read_line(&mut line).map_err(e_str)?;
    if n == 0 {
        return Err("Saisie interrompue (fin d'entrée).".into());
    }
    Ok(line.trim_end_matches(['\r', '\n']).to_string())
}

fn ask_required(prompt: &str) -> Result<String, String> {
    loop {
        let value = read_input(prompt)?.trim().to_string();
        if value.is_empty() {
            println!("{}", "⚠️  Champ obligatoire, réessayez.".yellow());
            continue;
        }
        return Ok(value);
    }
}

fn ask_optional(prompt: &str) -> Result<Option<String>, String> {
    let value = read_input(prompt)?;
    let trimmed = value.trim();
    Ok(if trimmed.is_empty() { None } else { Some(trimmed.to_string()) })
}

fn confirm(prompt: &str, default: bool) -> bool {
    let suffix = if default { " [O/n] " } else { " [o/N] " };
    let answer = read_input(&format!("{}{}", prompt, suffix)).unwrap_or_default();
    let a = answer.trim().to_lowercase();
    if a.is_empty() {
        return default;
    }
    matches!(a.as_str(), "o" | "oui" | "y" | "yes")
}

fn e_str<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Génère un mot de passe fort contenant au moins une majuscule, une minuscule,
/// un chiffre et un symbole.
fn generate_password(length: usize) -> String {
    const LOWER: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
    const UPPER: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    const DIGITS: &[u8] = b"0123456789";
    const SYMBOLS: &[u8] = b"!@#$%^&*()_+-=[]{}|;:,.<>?";
    const ALL: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ\
                         abcdefghijklmnopqrstuvwxyz\
                         0123456789\
                         !@#$%^&*()_+-=[]{}|;:,.<>?";

    let mut rng = rand::thread_rng();
    let mut chars: Vec<char> = Vec::with_capacity(length);

    if length >= 4 {
        chars.push(LOWER[rng.gen_range(0..LOWER.len())] as char);
        chars.push(UPPER[rng.gen_range(0..UPPER.len())] as char);
        chars.push(DIGITS[rng.gen_range(0..DIGITS.len())] as char);
        chars.push(SYMBOLS[rng.gen_range(0..SYMBOLS.len())] as char);
    }
    while chars.len() < length {
        chars.push(ALL[rng.gen_range(0..ALL.len())] as char);
    }
    chars.shuffle(&mut rng);
    chars.into_iter().collect()
}
