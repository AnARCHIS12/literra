//! Base SQLite. Aucune requête n'est construite à partir du texte ni d'une saisie.

use std::path::Path;
use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension};

const SCHEMA: &str = "
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;
CREATE TABLE IF NOT EXISTS comptes (id INTEGER PRIMARY KEY, nom TEXT NOT NULL UNIQUE COLLATE NOCASE, empreinte TEXT NOT NULL, role TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS sessions (jeton TEXT PRIMARY KEY, compte INTEGER NOT NULL REFERENCES comptes ON DELETE CASCADE, fin INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS choses (id INTEGER PRIMARY KEY AUTOINCREMENT, sorte TEXT NOT NULL, valeurs TEXT NOT NULL);
CREATE INDEX IF NOT EXISTS choses_sorte ON choses (sorte);
CREATE TABLE IF NOT EXISTS emprunts (chose INTEGER PRIMARY KEY REFERENCES choses ON DELETE CASCADE, compte INTEGER NOT NULL REFERENCES comptes ON DELETE CASCADE);
";

pub struct Compte {
    pub id: i64,
    pub nom: String,
    pub role: String,
}

pub struct Ligne {
    pub id: i64,
    pub valeurs: String,
    pub emprunteur: Option<(i64, String)>,
}

pub struct Base(Mutex<Connection>);

fn dire(e: rusqlite::Error) -> String {
    format!("base de données : {e}")
}

impl Base {
    pub fn ouvrir(dossier: &Path) -> Result<Self, String> {
        let mut createur = std::fs::DirBuilder::new();
        createur.recursive(true);
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut createur, 0o700);
        createur.create(dossier.join("images")).map_err(|e| format!("dossier des données : {e}"))?;
        // Un dossier existant ou restauré d'une sauvegarde est refermé aussi.
        #[cfg(unix)]
        std::fs::set_permissions(dossier, std::os::unix::fs::PermissionsExt::from_mode(0o700)).map_err(|e| format!("dossier des données : {e}"))?;
        let connexion = Connection::open(dossier.join("donnees.sqlite")).map_err(dire)?;
        connexion.execute_batch(SCHEMA).map_err(dire)?;
        Ok(Self(Mutex::new(connexion)))
    }

    fn avec<T>(&self, f: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> Result<T, String> {
        // Un verrou empoisonné laisse la base intacte : SQLite a ses propres transactions.
        f(&self.0.lock().unwrap_or_else(|e| e.into_inner())).map_err(dire)
    }

    pub fn sans_responsable(&self) -> Result<bool, String> {
        self.avec(|c| c.query_row("SELECT NOT EXISTS (SELECT 1 FROM comptes WHERE role = 'responsable')", [], |l| l.get(0)))
    }

    /// `None` si le nom est déjà pris, ou si la place de responsable l'est déjà.
    pub fn creer_compte(&self, nom: &str, empreinte: &str, role: &str) -> Result<Option<i64>, String> {
        self.avec(|c| {
            let ajoutes = c.execute(
                "INSERT OR IGNORE INTO comptes (nom, empreinte, role) SELECT ?1, ?2, ?3
                 WHERE ?3 <> 'responsable' OR NOT EXISTS (SELECT 1 FROM comptes WHERE role = 'responsable')",
                params![nom, empreinte, role],
            )?;
            Ok((ajoutes == 1).then(|| c.last_insert_rowid()))
        })
    }

    pub fn empreinte(&self, nom: &str) -> Result<Option<(i64, String)>, String> {
        self.avec(|c| c.query_row("SELECT id, empreinte FROM comptes WHERE nom = ?1", [nom], |l| Ok((l.get(0)?, l.get(1)?))).optional())
    }

    pub fn ouvrir_session(&self, jeton: &str, compte: i64, fin: u64) -> Result<(), String> {
        self.avec(|c| {
            c.execute("DELETE FROM sessions WHERE fin < unixepoch()", [])?;
            c.execute("INSERT INTO sessions VALUES (?1, ?2, ?3)", params![jeton, compte, fin as i64]).map(drop)
        })
    }

    pub fn fermer_session(&self, jeton: &str) -> Result<(), String> {
        self.avec(|c| c.execute("DELETE FROM sessions WHERE jeton = ?1", [jeton]).map(drop))
    }

    pub fn compte(&self, jeton: &str) -> Result<Option<Compte>, String> {
        self.avec(|c| {
            c.query_row(
                "SELECT c.id, c.nom, c.role FROM sessions s JOIN comptes c ON c.id = s.compte WHERE s.jeton = ?1 AND s.fin >= unixepoch()",
                [jeton],
                |l| Ok(Compte { id: l.get(0)?, nom: l.get(1)?, role: l.get(2)? }),
            )
            .optional()
        })
    }

    pub fn lister(&self, sorte: &str) -> Result<Vec<Ligne>, String> {
        self.avec(|c| {
            let mut requete = c.prepare(
                "SELECT x.id, x.valeurs, c.id, c.nom FROM choses x
                 LEFT JOIN emprunts e ON e.chose = x.id LEFT JOIN comptes c ON c.id = e.compte
                 WHERE x.sorte = ?1 ORDER BY x.id DESC",
            )?;
            let lignes = requete.query_map([sorte], |l| {
                let emprunteur = l.get::<_, Option<i64>>(2)?.zip(l.get::<_, Option<String>>(3)?);
                Ok(Ligne { id: l.get(0)?, valeurs: l.get(1)?, emprunteur })
            })?;
            lignes.collect()
        })
    }

    pub fn ajouter(&self, sorte: &str, valeurs: &str) -> Result<i64, String> {
        self.avec(|c| {
            c.execute("INSERT INTO choses (sorte, valeurs) VALUES (?1, ?2)", [sorte, valeurs])?;
            Ok(c.last_insert_rowid())
        })
    }

    pub fn modifier(&self, sorte: &str, id: i64, valeurs: &str) -> Result<bool, String> {
        self.avec(|c| c.execute("UPDATE choses SET valeurs = ?3 WHERE id = ?2 AND sorte = ?1", params![sorte, id, valeurs]).map(|n| n == 1))
    }

    pub fn supprimer(&self, sorte: &str, id: i64) -> Result<bool, String> {
        self.avec(|c| c.execute("DELETE FROM choses WHERE id = ?2 AND sorte = ?1", params![sorte, id]).map(|n| n == 1))
    }

    pub fn compter(&self, sorte: &str) -> Result<usize, String> {
        self.avec(|c| c.query_row("SELECT COUNT(*) FROM choses WHERE sorte = ?1", [sorte], |l| l.get::<_, i64>(0)).map(|n| n as usize))
    }

    pub fn valeurs(&self, sorte: &str, id: i64) -> Result<Option<String>, String> {
        self.avec(|c| c.query_row("SELECT valeurs FROM choses WHERE id = ?2 AND sorte = ?1", params![sorte, id], |l| l.get(0)).optional())
    }

    /// Les sortes dont une fiche montre cette image.
    pub fn sortes_avec(&self, image: &str) -> Result<Vec<String>, String> {
        self.avec(|c| {
            let mut requete = c.prepare("SELECT DISTINCT sorte FROM choses WHERE instr(valeurs, ?1) > 0")?;
            let sortes = requete.query_map([image], |l| l.get(0))?;
            sortes.collect()
        })
    }

    pub fn existe(&self, sorte: &str, id: i64) -> Result<bool, String> {
        self.avec(|c| c.query_row("SELECT EXISTS (SELECT 1 FROM choses WHERE id = ?2 AND sorte = ?1)", params![sorte, id], |l| l.get(0)))
    }

    /// Faux si quelqu'un l'a déjà emprunté.
    pub fn emprunter(&self, id: i64, compte: i64) -> Result<bool, String> {
        self.avec(|c| c.execute("INSERT OR IGNORE INTO emprunts VALUES (?1, ?2)", [id, compte]).map(|n| n == 1))
    }

    /// `seulement` restreint le retour à la personne qui a emprunté.
    pub fn rendre(&self, id: i64, seulement: Option<i64>) -> Result<bool, String> {
        self.avec(|c| c.execute("DELETE FROM emprunts WHERE chose = ?1 AND (?2 IS NULL OR compte = ?2)", params![id, seulement]).map(|n| n == 1))
    }
}
