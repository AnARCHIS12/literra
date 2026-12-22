//! Mots de passe, sessions et frein contre les essais répétés.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use argon2::password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use sha2::{Digest, Sha256};

pub const DUREE_SESSION: u64 = 30 * 24 * 3600;
const FENETRE: Duration = Duration::from_secs(300);
const COMPTEURS_MAXIMAUX: usize = 20_000;

pub fn alea(octets: usize) -> String {
    (0..octets).map(|_| format!("{:02x}", rand::random::<u8>())).collect()
}

/// Seule l'empreinte du jeton est gardée sur le disque.
pub fn empreinte_jeton(jeton: &str) -> String {
    Sha256::digest(jeton.as_bytes()).iter().map(|o| format!("{o:02x}")).collect()
}

pub fn fin_de_session() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) + DUREE_SESSION
}

/// Empreinte d'un mot de passe tiré au hasard : un nom inconnu coûte le même calcul qu'un vrai.
pub fn leurre() -> Result<String, String> {
    hacher(&alea(16))
}

pub fn hacher(mot_de_passe: &str) -> Result<String, String> {
    Argon2::default()
        .hash_password(mot_de_passe.as_bytes(), &SaltString::generate(&mut OsRng))
        .map(|h| h.to_string())
        .map_err(|e| format!("hachage : {e}"))
}

pub fn verifier(mot_de_passe: &str, empreinte: &str) -> bool {
    PasswordHash::new(empreinte).is_ok_and(|h| Argon2::default().verify_password(mot_de_passe.as_bytes(), &h).is_ok())
}

pub struct Frein {
    essais: u32,
    compteurs: Mutex<HashMap<String, (u32, Instant)>>,
}

impl Frein {
    pub fn nouveau(essais: u32) -> Self {
        Self { essais, compteurs: Mutex::default() }
    }

    /// Compte l'essai avant de le juger ; faux quand il y en a trop.
    pub fn essayer(&self, nom: &str) -> bool {
        let mut essais = self.compteurs.lock().unwrap_or_else(|e| e.into_inner());
        essais.retain(|_, (_, depuis)| depuis.elapsed() < FENETRE);
        let cle = nom.to_ascii_lowercase();
        // Table pleine : un nouveau venu est refusé plutôt que de grossir sans fin.
        if essais.len() >= COMPTEURS_MAXIMAUX && !essais.contains_key(&cle) {
            return false;
        }
        let (n, _) = essais.entry(cle).or_insert((0, Instant::now()));
        *n += 1;
        *n <= self.essais
    }

    pub fn oublier(&self, nom: &str) {
        self.compteurs.lock().unwrap_or_else(|e| e.into_inner()).remove(&nom.to_ascii_lowercase());
    }
}
