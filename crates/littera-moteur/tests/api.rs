use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;

const TEXTE: &str = include_str!("../../../exemples/bibliotheque.lit");

struct Banc {
    routeur: Router,
    code: String,
    dossier: std::path::PathBuf,
}

impl Drop for Banc {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dossier);
    }
}

fn banc(nom: &str) -> Banc {
    banc_de(nom, TEXTE, littera_moteur::Reglages { local: true, ..Default::default() })
}

fn banc_de(nom: &str, texte: &str, reglages: littera_moteur::Reglages) -> Banc {
    let dossier = std::env::temp_dir().join(format!("littera-{nom}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dossier);
    let appli = littera_langue::lire(texte).unwrap();
    let moteur = littera_moteur::ouvrir(appli, &dossier, reglages).unwrap();
    Banc { routeur: moteur.routeur, code: moteur.code_installation.unwrap(), dossier }
}

struct Reponse {
    statut: StatusCode,
    corps: Value,
    cookie: Option<String>,
}

async fn appel(b: &Banc, methode: &str, chemin: &str, cookie: Option<&str>, corps: Vec<u8>) -> Reponse {
    let mut r = Request::builder().method(methode).uri(chemin).header("host", "localhost:8080").header("x-littera", "1").header("content-type", "application/json");
    if let Some(c) = cookie {
        r = r.header("cookie", c);
    }
    envoyer(b, r.body(Body::from(corps)).unwrap()).await
}

async fn envoyer(b: &Banc, requete: Request<Body>) -> Reponse {
    let rep = b.routeur.clone().oneshot(requete).await.unwrap();
    let statut = rep.status();
    let cookie = rep.headers().get("set-cookie").map(|v| v.to_str().unwrap().split(';').next().unwrap().to_owned());
    let octets = axum::body::to_bytes(rep.into_body(), 10_000_000).await.unwrap();
    Reponse { statut, corps: serde_json::from_slice(&octets).unwrap_or(Value::Null), cookie }
}

async fn inscrire(b: &Banc, nom: &str, code: Option<&str>) -> Reponse {
    let corps = json!({"nom": nom, "mot_de_passe": "un-mot-de-passe-long", "code": code});
    appel(b, "POST", "/api/inscription", None, corps.to_string().into_bytes()).await
}

async fn responsable(b: &Banc) -> String {
    inscrire(b, "Louise", Some(&b.code)).await.cookie.unwrap()
}

async fn membre(b: &Banc, nom: &str) -> String {
    inscrire(b, nom, None).await.cookie.unwrap()
}

async fn ajouter(b: &Banc, cookie: &str, titre: &str) -> i64 {
    let corps = json!({"valeurs": {"titre": titre, "auteur": "Ursula Le Guin"}});
    let r = appel(b, "POST", "/api/choses/livres", Some(cookie), corps.to_string().into_bytes()).await;
    assert_eq!(r.statut, StatusCode::CREATED, "{:?}", r.corps);
    r.corps["id"].as_i64().unwrap()
}

#[tokio::test]
async fn le_premier_compte_exige_le_code_et_devient_responsable() {
    let b = banc("installation");
    assert_eq!(inscrire(&b, "Intrus", None).await.statut, StatusCode::FORBIDDEN);
    assert_eq!(inscrire(&b, "Intrus", Some("faux")).await.statut, StatusCode::FORBIDDEN);
    let c = responsable(&b).await;
    let r = appel(&b, "GET", "/api/appli", Some(&c), vec![]).await;
    assert_eq!(r.corps["moi"]["role"], "responsable");
    let c2 = membre(&b, "Emma").await;
    assert_eq!(appel(&b, "GET", "/api/appli", Some(&c2), vec![]).await.corps["moi"]["role"], "membres");
}

#[tokio::test]
async fn les_visiteurs_lisent_et_cherchent_mais_n_ecrivent_pas() {
    let b = banc("visiteurs");
    let c = responsable(&b).await;
    ajouter(&b, &c, "Les Dépossédés").await;
    ajouter(&b, &c, "Germinal").await;
    let r = appel(&b, "GET", "/api/choses/livres?q=d%C3%89poss", None, vec![]).await;
    assert_eq!(r.corps.as_array().unwrap().len(), 1);
    let corps = json!({"valeurs": {"titre": "x"}}).to_string().into_bytes();
    assert_eq!(appel(&b, "POST", "/api/choses/livres", None, corps.clone()).await.statut, StatusCode::UNAUTHORIZED);
    let m = membre(&b, "Emma").await;
    assert_eq!(appel(&b, "POST", "/api/choses/livres", Some(&m), corps).await.statut, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn un_livre_emprunte_n_est_plus_disponible_jusqu_a_son_retour() {
    let b = banc("emprunt");
    let c = responsable(&b).await;
    let id = ajouter(&b, &c, "Germinal").await;
    let (emma, max) = (membre(&b, "Emma").await, membre(&b, "Max").await);
    let chemin = format!("/api/choses/livres/{id}/emprunt");
    assert_eq!(appel(&b, "POST", &chemin, None, vec![]).await.statut, StatusCode::UNAUTHORIZED);
    assert_eq!(appel(&b, "POST", &chemin, Some(&emma), vec![]).await.statut, StatusCode::NO_CONTENT);
    assert_eq!(appel(&b, "POST", &chemin, Some(&max), vec![]).await.statut, StatusCode::CONFLICT);
    assert_eq!(appel(&b, "DELETE", &chemin, Some(&max), vec![]).await.statut, StatusCode::FORBIDDEN);
    let public = appel(&b, "GET", "/api/choses/livres", None, vec![]).await.corps;
    assert_eq!(public[0]["emprunte"], true);
    assert_eq!(public[0]["emprunteur"], Value::Null, "un visiteur ne voit pas qui emprunte");
    assert_eq!(appel(&b, "DELETE", &chemin, Some(&emma), vec![]).await.statut, StatusCode::NO_CONTENT);
    assert_eq!(appel(&b, "POST", &chemin, Some(&max), vec![]).await.statut, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn les_valeurs_inconnues_ou_mal_formees_sont_refusees() {
    let b = banc("valeurs");
    let c = responsable(&b).await;
    for valeurs in [json!({}), json!({"titre": ""}), json!({"titre": "a", "pirate": "b"}), json!({"titre": 3}), json!({"titre": "a".repeat(5000)}), json!({"titre": "a", "couverture": "../../etc/passwd"})] {
        let r = appel(&b, "POST", "/api/choses/livres", Some(&c), json!({"valeurs": valeurs}).to_string().into_bytes()).await;
        assert_eq!(r.statut, StatusCode::BAD_REQUEST, "{valeurs}");
    }
    assert_eq!(appel(&b, "GET", "/api/choses/disques", None, vec![]).await.statut, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn seules_de_vraies_images_sont_acceptees() {
    let b = banc("images");
    let c = responsable(&b).await;
    let faux = appel(&b, "POST", "/api/images", Some(&c), b"<svg onload=alert(1)>".to_vec()).await;
    assert_eq!(faux.statut, StatusCode::BAD_REQUEST);
    let png = [b"\x89PNG\r\n\x1a\n".to_vec(), vec![0; 100_000]].concat();
    assert_eq!(appel(&b, "POST", "/api/images", None, png.clone()).await.statut, StatusCode::UNAUTHORIZED);
    let r = appel(&b, "POST", "/api/images", Some(&c), png).await;
    assert_eq!(r.statut, StatusCode::CREATED);
    let nom = r.corps["nom"].as_str().unwrap().to_owned();
    let url = format!("/images/{nom}");
    assert_eq!(appel(&b, "GET", &url, None, vec![]).await.statut, StatusCode::UNAUTHORIZED, "pas encore publiée");
    assert_eq!(appel(&b, "GET", &url, Some(&c), vec![]).await.statut, StatusCode::OK);
    assert_eq!(appel(&b, "GET", "/images/..%2Fdonnees.sqlite", None, vec![]).await.statut, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn les_requetes_d_un_autre_site_sont_refusees() {
    let b = banc("origine");
    let sans_entete = Request::builder().method("POST").uri("/api/deconnexion").header("host", "localhost").body(Body::empty()).unwrap();
    assert_eq!(envoyer(&b, sans_entete).await.statut, StatusCode::FORBIDDEN);
    let hote = Request::builder().uri("/api/appli").header("host", "pirate.example").body(Body::empty()).unwrap();
    assert_eq!(envoyer(&b, hote).await.statut, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn trop_d_echecs_de_connexion_bloquent_le_compte_un_moment() {
    let b = banc("force");
    responsable(&b).await;
    let essai = json!({"nom": "Louise", "mot_de_passe": "mauvais-mot-de-passe"}).to_string().into_bytes();
    let mut dernier = StatusCode::OK;
    for _ in 0..12 {
        dernier = appel(&b, "POST", "/api/connexion", None, essai.clone()).await.statut;
    }
    assert_eq!(dernier, StatusCode::TOO_MANY_REQUESTS);
}

async fn connecter(b: &Banc, nom: &str, mot: &str) -> StatusCode {
    let corps = json!({"nom": nom, "mot_de_passe": mot}).to_string().into_bytes();
    appel(b, "POST", "/api/connexion", None, corps).await.statut
}

async fn deposer(b: &Banc, cookie: &str) -> String {
    let png = [b"\x89PNG\r\n\x1a\n".to_vec(), vec![0; 64]].concat();
    let r = appel(b, "POST", "/api/images", Some(cookie), png).await;
    r.corps["nom"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn un_compte_voisin_ne_remet_pas_le_frein_a_zero() {
    let b = banc("voisin");
    responsable(&b).await;
    membre(&b, "Élise").await;
    membre(&b, "élise").await;
    for _ in 0..9 {
        connecter(&b, "Élise", "mauvais-mot-de-passe").await;
    }
    assert_eq!(connecter(&b, "élise", "un-mot-de-passe-long").await, StatusCode::NO_CONTENT);
    connecter(&b, "Élise", "mauvais-mot-de-passe").await;
    assert_eq!(connecter(&b, "Élise", "mauvais-mot-de-passe").await, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn les_inscriptions_en_rafale_sont_freinees() {
    let b = banc("rafale");
    responsable(&b).await;
    let mut dernier = StatusCode::OK;
    for i in 0..31 {
        dernier = inscrire(&b, &format!("membre-{i}"), None).await.statut;
    }
    assert_eq!(dernier, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn les_noms_trompeurs_sont_refuses() {
    let b = banc("noms");
    responsable(&b).await;
    for nom in ["Lou\u{202e}ise", "Lou\u{200b}ise", "Lou\nise"] {
        assert_eq!(inscrire(&b, nom, None).await.statut, StatusCode::BAD_REQUEST, "{nom:?}");
    }
}

#[tokio::test]
async fn une_image_suit_les_droits_de_sa_fiche_et_disparait_avec_elle() {
    let texte = "application \"T\"\nIl y a des livres. Chaque livre a un titre.\nTout le monde peut consulter les livres.\nIl y a des dossiers. Chaque dossier a un nom et une photo.\nLa personne responsable peut consulter les dossiers.";
    let b = banc_de("droits-images", texte, littera_moteur::Reglages { local: true, ..Default::default() });
    let c = responsable(&b).await;
    let m = membre(&b, "Emma").await;
    let (premiere, seconde) = (deposer(&b, &c).await, deposer(&b, &c).await);
    let fiche = |photo: &str| json!({"valeurs": {"nom": "a", "photo": photo}}).to_string().into_bytes();
    let id = appel(&b, "POST", "/api/choses/dossiers", Some(&c), fiche(&premiere)).await.corps["id"].as_i64().unwrap();
    let url = format!("/images/{premiere}");
    assert_eq!(appel(&b, "GET", &url, None, vec![]).await.statut, StatusCode::UNAUTHORIZED);
    assert_eq!(appel(&b, "GET", &url, Some(&m), vec![]).await.statut, StatusCode::FORBIDDEN);
    assert_eq!(appel(&b, "GET", &url, Some(&c), vec![]).await.statut, StatusCode::OK);
    let chemin = format!("/api/choses/dossiers/{id}");
    appel(&b, "PUT", &chemin, Some(&c), fiche(&seconde)).await;
    assert!(!b.dossier.join("images").join(&premiere).exists(), "image remplacée");
    appel(&b, "DELETE", &chemin, Some(&c), vec![]).await;
    assert!(!b.dossier.join("images").join(&seconde).exists(), "fiche supprimée");
}

#[tokio::test]
async fn le_nombre_de_fiches_est_borne() {
    let b = banc("quota");
    let c = responsable(&b).await;
    for _ in 0..littera_moteur::FICHES_MAXIMALES {
        ajouter(&b, &c, "a").await;
    }
    let corps = json!({"valeurs": {"titre": "de trop"}}).to_string().into_bytes();
    assert_eq!(appel(&b, "POST", "/api/choses/livres", Some(&c), corps).await.statut, StatusCode::INSUFFICIENT_STORAGE);
}

#[tokio::test]
async fn sur_le_reseau_seuls_les_adresses_et_les_domaines_annonces_passent() {
    let reglages = littera_moteur::Reglages { local: false, domaines: vec!["livres.example".into()], https: true, relais: None };
    let b = banc_de("reseau", TEXTE, reglages);
    for (hote, attendu) in [("192.168.1.5:8080", StatusCode::OK), ("livres.example", StatusCode::OK), ("pirate.example", StatusCode::FORBIDDEN)] {
        let r = Request::builder().uri("/api/appli").header("host", hote).body(Body::empty()).unwrap();
        assert_eq!(envoyer(&b, r).await.statut, attendu, "{hote}");
    }
    let corps = json!({"nom": "Louise", "mot_de_passe": "un-mot-de-passe-long", "code": b.code}).to_string();
    let r = Request::builder().method("POST").uri("/api/inscription").header("host", "livres.example").header("x-littera", "1").header("content-type", "application/json").body(Body::from(corps)).unwrap();
    let reponse = b.routeur.clone().oneshot(r).await.unwrap();
    assert!(reponse.headers()["set-cookie"].to_str().unwrap().ends_with("; Secure"));
}

async fn depuis(b: &Banc, ip: [u8; 4], chemin: &str, corps: Value) -> StatusCode {
    let mut r = Request::builder().method("POST").uri(chemin).header("host", "localhost").header("x-littera", "1").header("content-type", "application/json").body(Body::from(corps.to_string())).unwrap();
    r.extensions_mut().insert(axum::extract::ConnectInfo(std::net::SocketAddr::from((ip, 40_000))));
    envoyer(b, r).await.statut
}

#[tokio::test]
async fn un_tiers_ne_verrouille_pas_le_compte_d_une_autre_adresse() {
    let b = banc("tiers");
    responsable(&b).await;
    let faux = json!({"nom": "Louise", "mot_de_passe": "mauvais-mot-de-passe"});
    for _ in 0..12 {
        depuis(&b, [10, 0, 0, 66], "/api/connexion", faux.clone()).await;
    }
    let juste = json!({"nom": "Louise", "mot_de_passe": "un-mot-de-passe-long"});
    assert_eq!(depuis(&b, [10, 0, 0, 1], "/api/connexion", juste).await, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn un_nom_inconnu_est_traite_comme_un_nom_connu() {
    let b = banc("enumeration");
    responsable(&b).await;
    let mut reponses = Vec::new();
    for nom in ["Louise", "Personne"] {
        let mut suite = Vec::new();
        for _ in 0..12 {
            suite.push(connecter(&b, nom, "mauvais-mot-de-passe").await);
        }
        reponses.push(suite);
    }
    assert_eq!(reponses[0], reponses[1]);
}

#[tokio::test]
async fn les_inscriptions_d_une_adresse_ne_bloquent_pas_les_autres() {
    let b = banc("inscriptions-ip");
    responsable(&b).await;
    let corps = |nom: String| json!({"nom": nom, "mot_de_passe": "un-mot-de-passe-long"});
    for i in 0..31 {
        depuis(&b, [10, 0, 0, 66], "/api/inscription", corps(format!("robot-{i}"))).await;
    }
    assert_eq!(depuis(&b, [10, 0, 0, 1], "/api/inscription", corps("Emma".into())).await, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn les_images_abandonnees_sont_effacees_apres_un_delai() {
    let b = banc("abandon");
    let c = responsable(&b).await;
    let vieille = deposer(&b, &c).await;
    let chemin = b.dossier.join("images").join(&vieille);
    let fichier = std::fs::File::options().write(true).open(&chemin).unwrap();
    fichier.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(7200)).unwrap();
    let recente = deposer(&b, &c).await;
    assert!(!chemin.exists());
    assert!(b.dossier.join("images").join(recente).exists());
}

#[tokio::test]
async fn un_compte_ne_depose_pas_d_images_sans_fin() {
    let b = banc("depots");
    let c = responsable(&b).await;
    let png = [b"\x89PNG\r\n\x1a\n".to_vec(), vec![0; 16]].concat();
    let mut dernier = StatusCode::OK;
    for _ in 0..61 {
        dernier = appel(&b, "POST", "/api/images", Some(&c), png.clone()).await.statut;
    }
    assert_eq!(dernier, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn les_reponses_protegees_ne_sont_pas_gardees_en_cache() {
    let b = banc("cache");
    let r = Request::builder().uri("/api/appli").header("host", "localhost").body(Body::empty()).unwrap();
    let reponse = b.routeur.clone().oneshot(r).await.unwrap();
    assert_eq!(reponse.headers()["cache-control"], "private, no-store");
}

/// Une requête venue de `pair`, avec éventuellement l'adresse annoncée par un relais.
async fn via(b: &Banc, pair: &str, annonce: Option<&str>, chemin: &str, corps: Value) -> StatusCode {
    let mut r = Request::builder().method("POST").uri(chemin).header("host", "localhost").header("x-littera", "1").header("content-type", "application/json");
    if let Some(a) = annonce {
        r = r.header("x-forwarded-for", a);
    }
    let mut r = r.body(Body::from(corps.to_string())).unwrap();
    r.extensions_mut().insert(axum::extract::ConnectInfo(std::net::SocketAddr::new(pair.parse().unwrap(), 40_000)));
    envoyer(b, r).await.statut
}

fn mauvais() -> Value {
    json!({"nom": "Louise", "mot_de_passe": "mauvais-mot-de-passe"})
}

fn bon() -> Value {
    json!({"nom": "Louise", "mot_de_passe": "un-mot-de-passe-long"})
}

fn nouveau(nom: &str) -> Value {
    json!({"nom": nom, "mot_de_passe": "un-mot-de-passe-long"})
}

#[tokio::test]
async fn une_fois_freine_un_nom_pris_ne_se_revele_plus() {
    let b = banc("nom-pris");
    responsable(&b).await;
    for i in 0..30 {
        via(&b, "10.0.0.66", None, "/api/inscription", nouveau(&format!("robot-{i}"))).await;
    }
    assert_eq!(via(&b, "10.0.0.66", None, "/api/inscription", nouveau("Louise")).await, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn les_adresses_ipv6_d_un_meme_reseau_comptent_ensemble() {
    let b = banc("ipv6");
    responsable(&b).await;
    let mut dernier = StatusCode::OK;
    for i in 0..11 {
        dernier = via(&b, &format!("2001:db8:1:2::{i:x}"), None, "/api/connexion", mauvais()).await;
    }
    assert_eq!(dernier, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(via(&b, "2001:db8:1:3::1", None, "/api/connexion", bon()).await, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn beaucoup_d_adresses_ralentissent_sans_verrouiller_le_compte() {
    let b = banc("reparti");
    responsable(&b).await;
    for i in 0..101 {
        via(&b, &format!("10.0.{}.1", i / 9), None, "/api/connexion", mauvais()).await;
    }
    assert_eq!(via(&b, "10.9.9.9", None, "/api/connexion", bon()).await, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn seul_le_relais_declare_peut_annoncer_une_adresse() {
    let reglages = littera_moteur::Reglages { local: true, relais: Some("10.0.0.2".parse().unwrap()), ..Default::default() };
    let b = banc_de("relais", TEXTE, reglages);
    responsable(&b).await;
    for _ in 0..12 {
        via(&b, "10.0.0.2", Some("198.51.100.66"), "/api/connexion", mauvais()).await;
    }
    assert_eq!(via(&b, "10.0.0.2", Some("198.51.100.1"), "/api/connexion", bon()).await, StatusCode::NO_CONTENT);
    assert_eq!(via(&b, "10.0.0.2", Some("faux, 198.51.100.66"), "/api/connexion", bon()).await, StatusCode::TOO_MANY_REQUESTS);
    for i in 0..12 {
        via(&b, "203.0.113.9", Some(&format!("198.51.100.{i}")), "/api/connexion", mauvais()).await;
    }
    assert_eq!(via(&b, "203.0.113.9", Some("198.51.100.200"), "/api/connexion", bon()).await, StatusCode::TOO_MANY_REQUESTS);
}

async fn attaquer(b: &Banc) {
    for i in 0..101 {
        via(b, &format!("10.0.{}.1", i / 9), None, "/api/connexion", mauvais()).await;
    }
}

#[tokio::test]
async fn une_adresse_deja_connue_n_est_pas_ralentie() {
    let b = banc("connue");
    responsable(&b).await;
    assert_eq!(via(&b, "10.7.7.7", None, "/api/connexion", bon()).await, StatusCode::NO_CONTENT);
    attaquer(&b).await;
    let debut = std::time::Instant::now();
    assert_eq!(via(&b, "10.7.7.7", None, "/api/connexion", bon()).await, StatusCode::NO_CONTENT);
    assert!(debut.elapsed() < std::time::Duration::from_millis(1500), "{:?}", debut.elapsed());
}

#[tokio::test]
async fn les_essais_repartis_passent_un_par_un_dans_une_file_courte() {
    let b = std::sync::Arc::new(banc("file"));
    responsable(&b).await;
    attaquer(&b).await;
    let essais: Vec<_> = (0..20)
        .map(|i| {
            let b = b.clone();
            tokio::spawn(async move { via(&b, &format!("10.8.{i}.1"), None, "/api/connexion", mauvais()).await })
        })
        .collect();
    let mut refuses = 0;
    for e in essais {
        refuses += usize::from(e.await.unwrap() == StatusCode::TOO_MANY_REQUESTS);
    }
    assert!(refuses >= 10, "{refuses} refusés sur 20");
}
