//! Découpage d'un texte littéraire en phrases, puis en mots.

pub(crate) struct Phrase {
    /// Texte tel qu'écrit, pour le citer dans les messages.
    pub texte: String,
    /// Mots en minuscules ; la virgule est un mot à part.
    pub mots: Vec<String>,
    pub ligne: usize,
}

/// Une phrase finit sur `. ! ? ;` ou sur une ligne vide.
pub(crate) fn decouper(texte: &str, premiere_ligne: usize) -> Vec<Phrase> {
    let mut phrases = Vec::new();
    let mut courante = String::new();
    let mut depart = premiere_ligne;
    let mut ligne = premiere_ligne;
    let mut ligne_vide = true;
    for c in texte.chars() {
        let paragraphe = c == '\n' && ligne_vide;
        if matches!(c, '.' | '!' | '?' | ';') || paragraphe {
            ajouter(&mut phrases, &mut courante, depart);
        } else {
            if courante.trim().is_empty() && !c.is_whitespace() {
                depart = ligne;
            }
            courante.push(c);
        }
        if c == '\n' {
            ligne += 1;
            ligne_vide = true;
        } else if !c.is_whitespace() {
            ligne_vide = false;
        }
    }
    ajouter(&mut phrases, &mut courante, depart);
    phrases
}

fn ajouter(phrases: &mut Vec<Phrase>, courante: &mut String, ligne: usize) {
    let texte = courante.split_whitespace().collect::<Vec<_>>().join(" ");
    courante.clear();
    let mots = mots(&texte);
    if !mots.is_empty() {
        phrases.push(Phrase { texte, mots, ligne });
    }
}

/// `L'ambiance` devient `l'` puis `ambiance`, quelle que soit l'apostrophe.
fn mots(texte: &str) -> Vec<String> {
    let propre = texte
        .to_lowercase()
        .replace('’', "'")
        .replace('\'', "' ")
        .replace(',', " , ")
        .replace(['«', '»', '"', '(', ')', ':'], " ");
    propre.split_whitespace().map(str::to_owned).collect()
}

pub(crate) fn singulier(mot: &str) -> String {
    if let Some(racine) = mot.strip_suffix("eaux") {
        return format!("{racine}eau");
    }
    if let Some(racine) = mot.strip_suffix("aux") {
        return format!("{racine}al");
    }
    mot.strip_suffix(['s', 'x']).unwrap_or(mot).to_owned()
}
