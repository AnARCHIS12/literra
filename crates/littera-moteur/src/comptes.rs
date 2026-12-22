//! Mots de passe, sessions et frein contre les essais répétés.

use std::collections::{HashMap, HashSet};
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
        // Table pleine : le compteur le moins chargé, puis le plus ancien, cède sa place.
        // Un nouveau venu n'est jamais refusé, et un blocage ne s'efface pas sous un flot de noms.
        if essais.len() >= COMPTEURS_MAXIMAUX && !essais.contains_key(&cle) {
            if let Some(ancien) = essais.iter().min_by_key(|(_, (n, depuis))| (*n, *depuis)).map(|(k, _)| k.clone()) {
                essais.remove(&ancien);
            }
        }
        let (n, _) = essais.entry(cle).or_insert((0, Instant::now()));
        *n += 1;
        *n <= self.essais
    }

    pub fn oublier(&self, nom: &str) {
        self.compteurs.lock().unwrap_or_else(|e| e.into_inner()).remove(&nom.to_ascii_lowercase());
    }
}

/// Couples adresse et nom qui ont déjà réussi à se connecter depuis le démarrage.
#[derive(Default)]
pub struct Connus(Mutex<HashSet<String>>);

impl Connus {
    pub fn retenir(&self, couple: &str) {
        let mut connus = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if connus.len() >= COMPTEURS_MAXIMAUX {
            connus.clear();
        }
        connus.insert(couple.to_ascii_lowercase());
    }

    pub fn contient(&self, couple: &str) -> bool {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).contains(&couple.to_ascii_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_table_pleine_laisse_entrer_les_nouveaux_venus() {
        let frein = Frein::nouveau(10);
        for i in 0..COMPTEURS_MAXIMAUX {
            assert!(frein.essayer(&format!("robot-{i}")));
        }
        assert!(frein.essayer("louise"));
        assert!(frein.compteurs.lock().unwrap().len() <= COMPTEURS_MAXIMAUX);
    }

    #[test]
    fn un_flot_de_noms_inventes_n_efface_pas_un_blocage() {
        let frein = Frein::nouveau(10);
        for _ in 0..11 {
            frein.essayer("louise");
        }
        for i in 0..COMPTEURS_MAXIMAUX + 10 {
            frein.essayer(&format!("robot-{i}"));
        }
        assert!(!frein.essayer("louise"));
    }
}
