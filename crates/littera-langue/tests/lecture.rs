use littera_langue::{lire, Genre, Public, Teinte};

const BIBLIOTHEQUE: &str = include_str!("../../../exemples/bibliotheque.lit");

fn app(corps: &str) -> littera_langue::Application {
    lire(&format!("application \"T\"\n{corps}")).expect("texte compris")
}

fn refus(corps: &str) -> Vec<littera_langue::Erreur> {
    lire(&format!("application \"T\"\n{corps}")).expect_err("texte refusé")
}

const LIVRES: &str = "Il y a des livres.\nChaque livre a un titre.\n";

#[test]
fn la_bibliotheque_est_comprise_en_entier() {
    let a = lire(BIBLIOTHEQUE).unwrap();
    assert_eq!(a.nom, "La bibliothèque du quartier");
    let livre = &a.entites[0];
    assert_eq!((livre.singulier.as_str(), livre.pluriel.as_str()), ("livre", "livres"));
    let champs: Vec<_> = livre.champs.iter().map(|c| (c.nom.as_str(), c.genre)).collect();
    assert_eq!(champs, [("titre", Genre::Texte), ("auteur", Genre::Texte), ("couverture", Genre::Image)]);
    assert_eq!(livre.consulter, Public::TousLesVisiteurs);
    assert_eq!(livre.emprunter, Some(Public::Membres));
    assert_eq!(livre.ajouter, Public::Responsable);
    assert_eq!(a.ambiance.teinte, Teinte::Rouge);
    assert!(a.ambiance.sombre);
}

#[test]
fn sans_phrase_sur_les_droits_rien_n_est_public() {
    let a = app("Il y a des recettes.\nChaque recette a un nom.");
    assert_eq!(a.entites[0].consulter, Public::Membres);
    assert_eq!(a.entites[0].ajouter, Public::Responsable);
    assert_eq!(a.entites[0].supprimer, Public::Responsable);
    assert_eq!(a.entites[0].emprunter, None);
}

#[test]
fn plusieurs_facons_de_le_dire() {
    let a = app("Il y a des outils.\nChaque outil porte un nom, une photo, une description et une année d'achat.\nLes visiteurs peuvent parcourir les outils.\nLes membres peuvent proposer des outils et emporter un outil.\nLa personne responsable peut retirer les outils.");
    let o = &a.entites[0];
    assert_eq!(o.consulter, Public::TousLesVisiteurs);
    assert_eq!(o.ajouter, Public::Membres);
    assert_eq!(o.emprunter, Some(Public::Membres));
    let genres: Vec<_> = o.champs.iter().map(|c| c.genre).collect();
    assert_eq!(genres, [Genre::Texte, Genre::Image, Genre::TexteLong, Genre::Nombre]);
    assert_eq!(o.champs[3].nom, "année d'achat");
}

#[test]
fn l_apostrophe_typographique_et_les_pluriels_en_x_sont_compris() {
    let a = app("Il y a des journaux.\nChaque journal a un titre.\nUn journal emprunté n’est plus disponible.\nLes membres peuvent emprunter les journaux.\nL’ambiance est verte et claire.");
    assert_eq!(a.entites[0].singulier, "journal");
    assert_eq!(a.ambiance.teinte, Teinte::Verte);
    assert!(!a.ambiance.sombre);
}

#[test]
fn une_phrase_inconnue_est_citee_avec_sa_ligne_et_une_proposition() {
    let e = refus(&format!("{LIVRES}Les livres voyagent quand on les prête."));
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].ligne, 4);
    assert!(e[0].phrase.contains("voyagent"));
    assert!(e[0].conseil.contains("peuvent emprunter"), "{}", e[0].conseil);
}

#[test]
fn toutes_les_erreurs_sont_donnees_en_une_fois() {
    assert_eq!(refus(&format!("{LIVRES}Abracadabra.\nTout le monde peut danser les livres.")).len(), 2);
}

#[test]
fn une_chose_jamais_annoncee_est_signalee() {
    let e = refus(&format!("{LIVRES}Tout le monde peut consulter les disques."));
    assert!(e[0].conseil.contains("Il y a des disques"), "{}", e[0].conseil);
}

#[test]
fn une_chose_sans_champ_est_refusee() {
    assert!(refus("Il y a des livres.")[0].conseil.contains("Chaque livre a"));
}

#[test]
fn des_visiteurs_anonymes_ne_peuvent_ni_ecrire_ni_emprunter() {
    for phrase in ["Tout le monde peut ajouter des livres.", "Les visiteurs peuvent emprunter un livre.", "Chacun peut supprimer les livres."] {
        let e = refus(&format!("{LIVRES}{phrase}"));
        assert!(e[0].conseil.contains("membres"), "{phrase}");
    }
}

#[test]
fn un_texte_sans_nom_ou_sans_contenu_est_refuse() {
    assert!(lire("Il y a des livres.").is_err());
    assert!(lire("").is_err());
    assert!(lire("application \"Vide\"").is_err());
}

#[test]
fn une_saisie_hostile_ne_fait_pas_planter() {
    for t in ["application \"", "application \"x\"\n\"\"\"«»...!?;", "application \"x\"\nChaque.", "application \"x\"\nIl y a des .", &"a".repeat(100_000)] {
        assert!(lire(t).is_err());
    }
}
