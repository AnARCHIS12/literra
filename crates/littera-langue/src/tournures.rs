//! Le répertoire des tournures que Littéra comprend.

use crate::modele::{Ambiance, Application, Champ, Entite, Genre, Public, Teinte};
use crate::phrases::{decouper, singulier, Phrase};

const TAILLE_MAXIMALE: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Erreur {
    pub ligne: usize,
    pub phrase: String,
    pub conseil: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Consulter,
    Chercher,
    Ajouter,
    Modifier,
    Supprimer,
    Emprunter,
}

/// Lit un texte complet. Toutes les phrases incomprises sont rendues ensemble.
pub fn lire(source: &str) -> Result<Application, Vec<Erreur>> {
    if source.len() > TAILLE_MAXIMALE {
        return Err(vec![erreur(0, "", "Le texte dépasse 64 Kio.")]);
    }
    let (nom, reste, ligne) = titre(source)?;
    let mut application = Application {
        nom,
        entites: Vec::new(),
        ambiance: Ambiance { teinte: Teinte::Rouge, sombre: true },
    };
    let phrases = decouper(reste, ligne);
    let erreurs: Vec<Erreur> = phrases
        .iter()
        .filter_map(|p| comprendre(&mut application, p).err().map(|c| erreur(p.ligne, &p.texte, c)))
        .collect();
    if !erreurs.is_empty() {
        return Err(erreurs);
    }
    verifier(&application)?;
    Ok(application)
}

fn erreur(ligne: usize, phrase: &str, conseil: impl Into<String>) -> Erreur {
    Erreur { ligne, phrase: phrase.to_owned(), conseil: conseil.into() }
}

/// Première ligne utile : `application "Nom"`.
fn titre(source: &str) -> Result<(String, &str, usize), Vec<Erreur>> {
    let manque = || vec![erreur(1, "", "Le texte commence par : application \"Le nom de l'appli\"")];
    let debut = source.trim_start();
    let ligne = source[..source.len() - debut.len()].matches('\n').count() + 1;
    let (premiere, reste) = debut.split_once('\n').unwrap_or((debut, ""));
    let nom = premiere
        .trim()
        .trim_end_matches('.')
        .strip_prefix("application ")
        .and_then(|n| n.trim().strip_prefix('"')?.strip_suffix('"'))
        .map(str::trim)
        .filter(|n| !n.is_empty() && n.chars().count() <= 80)
        .ok_or_else(manque)?;
    Ok((nom.to_owned(), reste, ligne + 1))
}

fn comprendre(application: &mut Application, phrase: &Phrase) -> Result<(), String> {
    let mots: Vec<&str> = phrase.mots.iter().map(String::as_str).collect();
    match mots.as_slice() {
        ["il", "y", "a", "des" | "de", chose] | ["il", "y", "a", "aussi", "des", chose] => {
            annoncer(application, chose)
        }
        ["chaque", chose, "a" | "porte" | "possède" | "comporte", champs @ ..] => {
            decrire(application, chose, champs)
        }
        ["l'", "ambiance", "est", teintes @ ..] => colorer(application, teintes),
        ["un" | "une", chose, "emprunté" | "empruntée", "n'", "est", "plus", "disponible", ..] => {
            entite(application, chose)?.emprunter.get_or_insert(Public::Membres);
            Ok(())
        }
        _ => accorder(application, &mots),
    }
}

fn annoncer(application: &mut Application, pluriel: &str) -> Result<(), String> {
    let nom = singulier(pluriel);
    if nom.is_empty() || !nom.chars().all(|c| c.is_alphabetic() || c == '-') {
        return Err("Après « Il y a des », écris un nom, par exemple : « Il y a des livres ».".into());
    }
    if !application.entites.iter().any(|e| e.singulier == nom) {
        application.entites.push(Entite::nouvelle(nom, pluriel.to_owned()));
    }
    Ok(())
}

fn entite<'a>(application: &'a mut Application, mot: &str) -> Result<&'a mut Entite, String> {
    let nom = singulier(mot);
    application
        .entites
        .iter_mut()
        .find(|e| e.singulier == nom || e.pluriel == mot || e.singulier == mot)
        .ok_or_else(|| format!("Annonce d'abord cette chose : « Il y a des {nom}s »."))
}

/// `un titre, un auteur et une couverture` donne trois champs.
fn decrire(application: &mut Application, chose: &str, mots: &[&str]) -> Result<(), String> {
    let cible = entite(application, chose)?;
    for morceau in mots.split(|m| matches!(*m, "," | "et")).filter(|m| !m.is_empty()) {
        let nom = match morceau {
            ["un" | "une" | "des", nom @ ..] if !nom.is_empty() && nom.len() <= 5 => nom.join(" "),
            _ => return Err("Écris chaque détail avec « un » ou « une » : « Chaque livre a un titre et un auteur ».".into()),
        };
        let nom = nom.replace("' ", "'");
        if cible.champs.iter().all(|c| c.nom != nom) {
            cible.champs.push(Champ { genre: genre(&nom), nom });
        }
    }
    Ok(())
}

fn genre(nom: &str) -> Genre {
    match nom.split(' ').next().unwrap_or(nom) {
        "couverture" | "photo" | "image" | "affiche" | "portrait" => Genre::Image,
        "description" | "résumé" | "histoire" | "texte" | "récit" => Genre::TexteLong,
        "année" | "nombre" | "prix" | "quantité" | "âge" => Genre::Nombre,
        "date" => Genre::Date,
        _ => Genre::Texte,
    }
}

fn colorer(application: &mut Application, mots: &[&str]) -> Result<(), String> {
    for mot in mots.iter().filter(|m| !matches!(**m, "et" | ",")) {
        let teinte = match *mot {
            "rouge" => Teinte::Rouge,
            "verte" | "vert" => Teinte::Verte,
            "bleue" | "bleu" => Teinte::Bleue,
            "violette" | "violet" => Teinte::Violette,
            "orange" => Teinte::Orange,
            "jaune" => Teinte::Jaune,
            "rose" => Teinte::Rose,
            "noire" | "noir" | "sombre" => {
                application.ambiance.sombre = true;
                continue;
            }
            "claire" | "clair" | "blanche" | "blanc" => {
                application.ambiance.sombre = false;
                continue;
            }
            autre => return Err(format!("Je ne connais pas la couleur « {autre} » : rouge, verte, bleue, violette, orange, jaune, rose, noire ou claire.")),
        };
        application.ambiance.teinte = teinte;
    }
    Ok(())
}

/// `<qui> peut <verbe> [et <verbe>] les <choses> [et <verbe> ...]`
fn accorder(application: &mut Application, mots: &[&str]) -> Result<(), String> {
    let (public, reste) = qui(mots).ok_or_else(|| conseil_general(mots))?;
    let mut actions = Vec::new();
    let mut i = 0;
    let mut accords = 0;
    while i < reste.len() {
        match reste[i] {
            "et" | "," => i += 1,
            "les" | "des" | "un" | "une" if !actions.is_empty() && i + 1 < reste.len() => {
                let cible = entite(application, reste[i + 1])?;
                for action in actions.drain(..) {
                    autoriser(cible, action, public)?;
                    accords += 1;
                }
                i += 2;
            }
            verbe => {
                actions.push(action(verbe).ok_or_else(|| conseil_general(mots))?);
                i += 1;
            }
        }
    }
    if accords == 0 || !actions.is_empty() {
        return Err(conseil_general(mots));
    }
    Ok(())
}

fn qui<'a>(mots: &'a [&'a str]) -> Option<(Public, &'a [&'a str])> {
    use Public::{Membres, Responsable, TousLesVisiteurs};
    match mots {
        ["tout", "le", "monde", "peut", r @ ..] | ["chacun" | "chacune", "peut", r @ ..] => Some((TousLesVisiteurs, r)),
        ["les", "visiteurs" | "visiteuses", "peuvent", r @ ..] => Some((TousLesVisiteurs, r)),
        ["les", "membres", "peuvent", r @ ..] => Some((Membres, r)),
        ["la", "personne", "responsable", "peut", r @ ..]
        | ["seule", "la", "personne", "responsable", "peut", r @ ..] => Some((Responsable, r)),
        _ => None,
    }
}

fn action(verbe: &str) -> Option<Action> {
    Some(match verbe {
        "consulter" | "voir" | "lire" | "parcourir" | "découvrir" => Action::Consulter,
        "chercher" | "rechercher" | "fouiller" => Action::Chercher,
        "ajouter" | "proposer" | "apporter" | "déposer" => Action::Ajouter,
        "modifier" | "corriger" => Action::Modifier,
        "supprimer" | "retirer" => Action::Supprimer,
        "emprunter" | "emporter" => Action::Emprunter,
        _ => return None,
    })
}

fn autoriser(cible: &mut Entite, action: Action, public: Public) -> Result<(), String> {
    let lecture = matches!(action, Action::Consulter | Action::Chercher);
    if !lecture && public == Public::TousLesVisiteurs {
        return Err("Pour écrire ou emprunter, il faut un compte : commence la phrase par « Les membres peuvent ».".into());
    }
    match action {
        Action::Consulter => cible.consulter = public,
        Action::Chercher => cible.chercher = true,
        Action::Ajouter => cible.ajouter = public,
        Action::Modifier => cible.modifier = public,
        Action::Supprimer => cible.supprimer = public,
        Action::Emprunter => cible.emprunter = Some(public),
    }
    Ok(())
}

/// Propose la tournure connue la plus proche de la phrase refusée.
fn conseil_general(mots: &[&str]) -> String {
    let contient = |racines: &[&str]| mots.iter().any(|m| racines.iter().any(|r| m.contains(r)));
    let modele = if contient(&["prêt", "emprunt", "emport", "rend"]) {
        "Les membres peuvent emprunter un livre."
    } else if contient(&["ajout", "propos", "apport"]) {
        "Les membres peuvent ajouter des livres."
    } else if contient(&["consult", "voi", "cherch", "regard"]) {
        "Tout le monde peut consulter et chercher les livres."
    } else if contient(&["couleur", "ambiance", "rouge", "noir"]) {
        "L'ambiance est rouge et noire."
    } else {
        "Il y a des livres. Chaque livre a un titre."
    };
    format!("Je ne comprends pas encore cette phrase. Essaie par exemple : « {modele} »")
}

fn verifier(application: &Application) -> Result<(), Vec<Erreur>> {
    if application.entites.is_empty() {
        return Err(vec![erreur(0, "", "Dis ce que contient l'appli, par exemple : « Il y a des livres ».")]);
    }
    let vides: Vec<Erreur> = application
        .entites
        .iter()
        .filter(|e| e.champs.is_empty())
        .map(|e| erreur(0, &e.pluriel, format!("Décris-les : « Chaque {} a un titre ».", e.singulier)))
        .collect();
    if vides.is_empty() { Ok(()) } else { Err(vides) }
}
