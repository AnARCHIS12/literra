//! API JSON de l'application.

use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::{ConnectInfo, DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{header, Extensions, HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use littera_langue::{Application, Entite, Genre, Public};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use tokio::sync::{Mutex, OnceCell, Semaphore};

use crate::comptes::{self, Connus, Frein};
use crate::donnees::{Base, Compte, Ligne};
use crate::{images, pages};

const COOKIE: &str = "littera";
pub const FICHES_MAXIMALES: usize = 2000;
const IMAGES_MAXIMALES: u64 = 500 * 1024 * 1024;
/// Argon2 prend environ 19 Mio : deux calculs à la fois au plus.
const HACHAGES: usize = 2;
const FILE: usize = 8;
const LENTEUR: std::time::Duration = std::time::Duration::from_secs(2);

#[derive(Default)]
pub struct Reglages {
    /// Seuls les noms de cette machine sont acceptés.
    pub local: bool,
    /// Sur le réseau, noms acceptés en plus des adresses IP.
    pub domaines: Vec<String>,
    /// L'accès est chiffré : le cookie ne doit jamais circuler en clair.
    pub https: bool,
    /// Adresse du relais dont on croit l'en-tête `X-Forwarded-For`.
    pub relais: Option<std::net::IpAddr>,
}

pub struct Etat {
    appli: Application,
    base: Base,
    images: PathBuf,
    code: Option<String>,
    reglages: Reglages,
    par_adresse: Frein,
    par_adresse_et_nom: Frein,
    par_compte: Frein,
    inscriptions: Frein,
    depots: Frein,
    connus: Connus,
    /// Les essais répartis passent un par un ; `attente` borne la file.
    voie_lente: Mutex<()>,
    attente: Semaphore,
    hachages: Semaphore,
    /// Garde ensemble le contrôle de la place et l'écriture d'une image.
    depot: Mutex<()>,
    leurre: OnceCell<String>,
}

impl Etat {
    pub fn nouveau(appli: Application, base: Base, images: PathBuf, code: Option<String>, reglages: Reglages) -> Arc<Self> {
        Arc::new(Self {
            appli,
            base,
            images,
            code,
            reglages,
            par_adresse: Frein::nouveau(100),
            par_adresse_et_nom: Frein::nouveau(10),
            par_compte: Frein::nouveau(100),
            inscriptions: Frein::nouveau(30),
            depots: Frein::nouveau(60),
            connus: Connus::default(),
            voie_lente: Mutex::new(()),
            attente: Semaphore::new(FILE),
            hachages: Semaphore::new(HACHAGES),
            depot: Mutex::new(()),
            leurre: OnceCell::new(),
        })
    }
}

type Partage = State<Arc<Etat>>;

pub struct Refus(StatusCode, &'static str);

impl IntoResponse for Refus {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "erreur": self.1 }))).into_response()
    }
}

/// Le détail technique va dans le terminal, jamais dans la réponse.
fn interne(detail: impl std::fmt::Display) -> Refus {
    eprintln!("Erreur Littéra : {detail}");
    Refus(StatusCode::INTERNAL_SERVER_ERROR, "interne")
}

const INVALIDE: Refus = Refus(StatusCode::BAD_REQUEST, "invalide");
const INTROUVABLE: Refus = Refus(StatusCode::NOT_FOUND, "introuvable");

pub fn routeur(etat: Arc<Etat>) -> Router {
    Router::new()
        .route("/api/images", post(deposer))
        .route("/", get(pages::accueil))
        .route("/assets/app.js", get(pages::script))
        .route("/assets/app.css", get(pages::style))
        .route("/api/appli", get(appli))
        .route("/api/inscription", post(inscription))
        .route("/api/connexion", post(connexion))
        .route("/api/deconnexion", post(deconnexion))
        .route("/api/choses/{sorte}", get(lister).post(ajouter))
        .route("/api/choses/{sorte}/{id}", put(modifier).delete(supprimer))
        .route("/api/choses/{sorte}/{id}/emprunt", post(emprunter).delete(rendre))
        .route("/images/{nom}", get(image))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .layer(middleware::from_fn_with_state(etat.clone(), garde))
        .with_state(etat)
}

/// Refuse les hôtes étrangers et les écritures venues d'un autre site, puis pose les en-têtes.
async fn garde(State(etat): Partage, requete: Request, suite: Next) -> Response {
    let entetes = requete.headers();
    let hote = entetes.get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or("");
    let nom = hote.rsplit_once(':').filter(|(_, p)| p.parse::<u16>().is_ok()).map_or(hote, |(n, _)| n);
    // Un nom inconnu peut être un site étranger qui pointe vers nous (DNS rebinding).
    let connu = matches!(nom, "localhost" | "127.0.0.1" | "[::1]")
        || (!etat.reglages.local
            && (nom.trim_matches(['[', ']']).parse::<std::net::IpAddr>().is_ok() || etat.reglages.domaines.iter().any(|d| d == nom)));
    let ecriture = !matches!(*requete.method(), Method::GET | Method::HEAD);
    // Un autre site ne peut pas poser cet en-tête sans une autorisation que nous ne donnons pas.
    if !connu || (ecriture && !entetes.contains_key("x-littera")) {
        return Refus(StatusCode::FORBIDDEN, "interdit").into_response();
    }
    let mut reponse = suite.run(requete).await;
    for (nom, valeur) in [
        ("content-security-policy", "default-src 'self'; img-src 'self' data:; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'self'"),
        ("x-content-type-options", "nosniff"),
        ("referrer-policy", "no-referrer"),
        ("x-robots-tag", "noindex, nofollow"),
        ("cache-control", "private, no-store"),
    ] {
        reponse.headers_mut().insert(nom, HeaderValue::from_static(valeur));
    }
    reponse
}

fn jeton(entetes: &HeaderMap) -> Option<String> {
    let cookies = entetes.get(header::COOKIE)?.to_str().ok()?;
    cookies.split(';').find_map(|c| c.trim().strip_prefix(COOKIE)?.strip_prefix('=')).map(comptes::empreinte_jeton)
}

fn moi(etat: &Etat, entetes: &HeaderMap) -> Result<Option<Compte>, Refus> {
    match jeton(entetes) {
        Some(j) => etat.base.compte(&j).map_err(interne),
        None => Ok(None),
    }
}

fn a_le_droit(compte: Option<&Compte>, public: Public) -> Result<(), Refus> {
    match (public, compte) {
        (Public::TousLesVisiteurs, _) => Ok(()),
        (_, None) => Err(Refus(StatusCode::UNAUTHORIZED, "connexion")),
        (Public::Membres, Some(_)) => Ok(()),
        (Public::Responsable, Some(c)) if c.role == "responsable" => Ok(()),
        _ => Err(Refus(StatusCode::FORBIDDEN, "interdit")),
    }
}

fn entite<'a>(etat: &'a Etat, sorte: &str) -> Result<&'a Entite, Refus> {
    etat.appli.entites.iter().find(|e| e.pluriel == sorte).ok_or(INTROUVABLE)
}

async fn appli(State(etat): Partage, entetes: HeaderMap) -> Result<Json<Value>, Refus> {
    let moi = moi(&etat, &entetes)?.map(|c| {
        let role = if c.role == "responsable" { "responsable" } else { "membres" };
        json!({ "nom": c.nom, "role": role })
    });
    let installation = etat.base.sans_responsable().map_err(interne)?;
    Ok(Json(json!({ "appli": etat.appli, "moi": moi, "installation": installation })))
}

#[derive(Deserialize)]
struct Identite {
    nom: String,
    mot_de_passe: String,
    code: Option<String>,
}

/// Qui parle : l'adresse de la connexion, ou celle que le relais déclaré annonce en dernier.
fn adresse(etat: &Etat, extensions: &Extensions, entetes: &HeaderMap) -> String {
    let Some(pair) = extensions.get::<ConnectInfo<SocketAddr>>().map(|c| c.0.ip().to_canonical()) else {
        return String::new();
    };
    let annoncee = (etat.reglages.relais == Some(pair))
        .then(|| entetes.get_all("x-forwarded-for").iter().last()?.to_str().ok()?.rsplit(',').next()?.trim().parse::<IpAddr>().ok())
        .flatten();
    groupe(annoncee.map_or(pair, |a| a.to_canonical()))
}

/// Une machine dispose d'un réseau IPv6 entier (/64) : il compte pour une seule adresse.
fn groupe(ip: IpAddr) -> String {
    match ip {
        IpAddr::V4(v4) => v4.to_string(),
        IpAddr::V6(v6) => Ipv6Addr::from(u128::from(v6) & (u128::MAX << 64)).to_string(),
    }
}

fn freiner(passe: bool) -> Result<(), Refus> {
    passe.then_some(()).ok_or(Refus(StatusCode::TOO_MANY_REQUESTS, "attendre"))
}

async fn ralentir(etat: &Etat) -> Result<(), Refus> {
    let _place = etat.attente.try_acquire().map_err(|_| Refus(StatusCode::TOO_MANY_REQUESTS, "attendre"))?;
    let _tour = etat.voie_lente.lock().await;
    tokio::time::sleep(LENTEUR).await;
    Ok(())
}

async fn ouvrir_session(etat: &Etat, compte: i64) -> Result<Response, Refus> {
    let jeton = comptes::alea(32);
    etat.base.ouvrir_session(&comptes::empreinte_jeton(&jeton), compte, comptes::fin_de_session()).map_err(interne)?;
    let securise = if etat.reglages.https { "; Secure" } else { "" };
    let cookie = format!("{COOKIE}={jeton}; HttpOnly; SameSite=Strict; Path=/; Max-Age={}{securise}", comptes::DUREE_SESSION);
    Ok((StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookie)]).into_response())
}

async fn inscription(State(etat): Partage, extensions: Extensions, entetes: HeaderMap, Json(i): Json<Identite>) -> Result<Response, Refus> {
    let nom = i.nom.trim();
    let trompeur = |c: char| c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}');
    if nom.chars().any(trompeur) || !(2..=40).contains(&nom.chars().count()) || !(10..=200).contains(&i.mot_de_passe.len()) {
        return Err(INVALIDE);
    }
    let installation = etat.base.sans_responsable().map_err(interne)?;
    if installation && (etat.code.is_none() || i.code.as_deref().map(str::trim) != etat.code.as_deref()) {
        return Err(Refus(StatusCode::FORBIDDEN, "code"));
    }
    // Le frein passe avant la recherche du nom : une fois freiné, on n'apprend plus rien.
    if !installation {
        freiner(etat.inscriptions.essayer(&adresse(&etat, &extensions, &entetes)))?;
    }
    if etat.base.empreinte(nom).map_err(interne)?.is_some() {
        return Err(Refus(StatusCode::CONFLICT, "nom_pris"));
    }
    let mot = i.mot_de_passe.clone();
    let _place = etat.hachages.acquire().await.map_err(interne)?;
    let empreinte = tokio::task::spawn_blocking(move || comptes::hacher(&mot)).await.map_err(interne)?.map_err(interne)?;
    let role = if installation { "responsable" } else { "membre" };
    let compte = etat.base.creer_compte(nom, &empreinte, role).map_err(interne)?.ok_or(Refus(StatusCode::CONFLICT, "nom_pris"))?;
    ouvrir_session(&etat, compte).await
}

async fn connexion(State(etat): Partage, extensions: Extensions, entetes: HeaderMap, Json(i): Json<Identite>) -> Result<Response, Refus> {
    let nom = i.nom.trim().to_owned();
    if nom.len() > 160 || i.mot_de_passe.len() > 200 {
        return Err(INVALIDE);
    }
    // Le même frein s'applique que le compte existe ou non. L'adresse passe d'abord :
    // elle borne le nombre de compteurs qu'une seule machine peut créer.
    let qui = adresse(&etat, &extensions, &entetes);
    let couple = format!("{qui}\n{nom}");
    freiner(etat.par_adresse.essayer(&qui))?;
    freiner(etat.par_adresse_et_nom.essayer(&couple))?;
    // Attaque répartie : au-delà du seuil, les adresses jamais vues passent au compte-gouttes.
    // Une adresse qui s'est déjà connectée à ce compte n'est pas concernée.
    if !etat.par_compte.essayer(&nom) && !etat.connus.contient(&couple) {
        ralentir(&etat).await?;
    }
    let (compte, empreinte) = match etat.base.empreinte(&nom).map_err(interne)? {
        Some((id, empreinte)) => (Some(id), empreinte),
        None => (None, etat.leurre.get_or_try_init(|| async { comptes::leurre() }).await.map_err(interne)?.clone()),
    };
    let _place = etat.hachages.acquire().await.map_err(interne)?;
    let mot = i.mot_de_passe;
    let juste = tokio::task::spawn_blocking(move || comptes::verifier(&mot, &empreinte)).await.map_err(interne)?;
    let compte = compte.filter(|_| juste).ok_or(Refus(StatusCode::UNAUTHORIZED, "identifiants"))?;
    etat.par_adresse_et_nom.oublier(&couple);
    etat.connus.retenir(&couple);
    ouvrir_session(&etat, compte).await
}

async fn deconnexion(State(etat): Partage, entetes: HeaderMap) -> Result<Response, Refus> {
    if let Some(j) = jeton(&entetes) {
        etat.base.fermer_session(&j).map_err(interne)?;
    }
    let cookie = format!("{COOKIE}=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0");
    Ok((StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookie)]).into_response())
}

#[derive(Deserialize)]
struct Recherche {
    #[serde(default)]
    q: String,
}

fn presenter(e: &Entite, ligne: Ligne, moi: Option<&Compte>) -> Result<Value, Refus> {
    let mut valeurs: Map<String, Value> = serde_json::from_str(&ligne.valeurs).map_err(interne)?;
    // Un détail retiré du texte disparaît de l'affichage sans être effacé.
    valeurs.retain(|nom, _| e.champs.iter().any(|c| &c.nom == nom));
    let a_moi = matches!((&ligne.emprunteur, moi), (Some((id, _)), Some(c)) if *id == c.id);
    let emprunteur = moi.and(ligne.emprunteur.as_ref()).map(|(_, nom)| nom.clone());
    Ok(json!({ "id": ligne.id, "valeurs": valeurs, "emprunte": ligne.emprunteur.is_some(), "emprunteur": emprunteur, "a_moi": a_moi }))
}

async fn lister(State(etat): Partage, Path(sorte): Path<String>, Query(r): Query<Recherche>, entetes: HeaderMap) -> Result<Json<Vec<Value>>, Refus> {
    let e = entite(&etat, &sorte)?;
    let moi = moi(&etat, &entetes)?;
    a_le_droit(moi.as_ref(), e.consulter)?;
    let cherche = r.q.trim().to_lowercase();
    let mut reponse = Vec::new();
    for ligne in etat.base.lister(&e.singulier).map_err(interne)? {
        let chose = presenter(e, ligne, moi.as_ref())?;
        let trouve = cherche.is_empty()
            || e.champs.iter().filter(|c| c.genre != Genre::Image).any(|c| {
                chose["valeurs"][&c.nom].as_str().is_some_and(|v| v.to_lowercase().contains(&cherche))
            });
        if trouve {
            reponse.push(chose);
        }
    }
    Ok(Json(reponse))
}

#[derive(Deserialize)]
struct Saisie {
    valeurs: Map<String, Value>,
}

fn valide(etat: &Etat, genre: Genre, v: &str) -> bool {
    match genre {
        Genre::Texte => v.chars().count() <= 200,
        Genre::TexteLong => v.chars().count() <= 10_000,
        Genre::Nombre => v.len() <= 18 && v.parse::<i64>().is_ok(),
        Genre::Date => v.len() == 10 && v.bytes().enumerate().all(|(i, o)| if i == 4 || i == 7 { o == b'-' } else { o.is_ascii_digit() }),
        Genre::Image => images::type_du_nom(v).is_some() && etat.images.join(v).is_file(),
    }
}

/// Ne garde que les détails annoncés par le texte ; le premier est obligatoire.
fn controler(etat: &Etat, e: &Entite, saisie: Saisie) -> Result<String, Refus> {
    let mut propres = Map::new();
    for (nom, valeur) in saisie.valeurs {
        let champ = e.champs.iter().find(|c| c.nom == nom).ok_or(INVALIDE)?;
        let texte = valeur.as_str().ok_or(INVALIDE)?.trim();
        if texte.is_empty() {
            continue;
        }
        if !valide(etat, champ.genre, texte) {
            return Err(INVALIDE);
        }
        propres.insert(nom, Value::from(texte));
    }
    if !e.champs.first().is_some_and(|c| propres.contains_key(&c.nom)) {
        return Err(INVALIDE);
    }
    Ok(Value::Object(propres).to_string())
}

async fn ajouter(State(etat): Partage, Path(sorte): Path<String>, entetes: HeaderMap, Json(saisie): Json<Saisie>) -> Result<Response, Refus> {
    let e = entite(&etat, &sorte)?;
    a_le_droit(moi(&etat, &entetes)?.as_ref(), e.ajouter)?;
    let valeurs = controler(&etat, e, saisie)?;
    if etat.base.compter(&e.singulier).map_err(interne)? >= FICHES_MAXIMALES {
        return Err(Refus(StatusCode::INSUFFICIENT_STORAGE, "plein"));
    }
    let id = etat.base.ajouter(&e.singulier, &valeurs).map_err(interne)?;
    Ok((StatusCode::CREATED, Json(json!({ "id": id }))).into_response())
}

async fn modifier(State(etat): Partage, Path((sorte, id)): Path<(String, i64)>, entetes: HeaderMap, Json(saisie): Json<Saisie>) -> Result<StatusCode, Refus> {
    let e = entite(&etat, &sorte)?;
    a_le_droit(moi(&etat, &entetes)?.as_ref(), e.modifier)?;
    let valeurs = controler(&etat, e, saisie)?;
    let avant = etat.base.valeurs(&e.singulier, id).map_err(interne)?;
    let fait = etat.base.modifier(&e.singulier, id, &valeurs).map_err(interne)?;
    oublier_images(&etat, avant).await?;
    fait.then_some(StatusCode::NO_CONTENT).ok_or(INTROUVABLE)
}

async fn supprimer(State(etat): Partage, Path((sorte, id)): Path<(String, i64)>, entetes: HeaderMap) -> Result<StatusCode, Refus> {
    let e = entite(&etat, &sorte)?;
    a_le_droit(moi(&etat, &entetes)?.as_ref(), e.supprimer)?;
    let avant = etat.base.valeurs(&e.singulier, id).map_err(interne)?;
    let fait = etat.base.supprimer(&e.singulier, id).map_err(interne)?;
    oublier_images(&etat, avant).await?;
    fait.then_some(StatusCode::NO_CONTENT).ok_or(INTROUVABLE)
}

/// Vérifie que l'emprunt existe pour cette sorte, que la personne y a droit et que la chose existe.
fn emprunteur(etat: &Etat, sorte: &str, id: i64, entetes: &HeaderMap) -> Result<Compte, Refus> {
    let e = entite(etat, sorte)?;
    let public = e.emprunter.ok_or(INTROUVABLE)?;
    let moi = moi(etat, entetes)?;
    a_le_droit(moi.as_ref(), public)?;
    a_le_droit(moi.as_ref(), e.consulter)?;
    if !etat.base.existe(&e.singulier, id).map_err(interne)? {
        return Err(INTROUVABLE);
    }
    moi.ok_or(Refus(StatusCode::UNAUTHORIZED, "connexion"))
}

async fn emprunter(State(etat): Partage, Path((sorte, id)): Path<(String, i64)>, entetes: HeaderMap) -> Result<StatusCode, Refus> {
    let moi = emprunteur(&etat, &sorte, id, &entetes)?;
    let fait = etat.base.emprunter(id, moi.id).map_err(interne)?;
    fait.then_some(StatusCode::NO_CONTENT).ok_or(Refus(StatusCode::CONFLICT, "deja_emprunte"))
}

async fn rendre(State(etat): Partage, Path((sorte, id)): Path<(String, i64)>, entetes: HeaderMap) -> Result<StatusCode, Refus> {
    let moi = emprunteur(&etat, &sorte, id, &entetes)?;
    let seulement = (moi.role != "responsable").then_some(moi.id);
    let fait = etat.base.rendre(id, seulement).map_err(interne)?;
    fait.then_some(StatusCode::NO_CONTENT).ok_or(Refus(StatusCode::FORBIDDEN, "interdit"))
}

/// Efface les images jamais rattachées à une fiche.
fn purger_abandons(etat: &Etat) -> Result<(), Refus> {
    for fichier in std::fs::read_dir(&etat.images).map_err(interne)? {
        let fichier = fichier.map_err(interne)?;
        let age = fichier.metadata().and_then(|m| m.modified()).map_err(interne)?.elapsed().unwrap_or_default();
        let Ok(nom) = fichier.file_name().into_string() else { continue };
        if age > images::DELAI_ABANDON && etat.base.sortes_avec(&nom).map_err(interne)?.is_empty() {
            std::fs::remove_file(fichier.path()).map_err(interne)?;
        }
    }
    Ok(())
}

/// Efface les images d'une ancienne version que plus aucune fiche ne montre.
async fn oublier_images(etat: &Etat, avant: Option<String>) -> Result<(), Refus> {
    let Some(avant) = avant else { return Ok(()) };
    let valeurs: Map<String, Value> = serde_json::from_str(&avant).map_err(interne)?;
    for nom in valeurs.values().filter_map(Value::as_str).filter(|v| images::type_du_nom(v).is_some()) {
        if etat.base.sortes_avec(nom).map_err(interne)?.is_empty() {
            if let Err(e) = tokio::fs::remove_file(etat.images.join(nom)).await {
                eprintln!("Erreur Littéra : image {nom} : {e}");
            }
        }
    }
    Ok(())
}

fn peut_deposer(etat: &Etat, moi: Option<&Compte>) -> Result<(), Refus> {
    let peut = etat.appli.entites.iter().filter(|e| e.champs.iter().any(|c| c.genre == Genre::Image));
    let mut refus = Refus(StatusCode::FORBIDDEN, "interdit");
    let autorise = peut.flat_map(|e| [e.ajouter, e.modifier]).any(|p| a_le_droit(moi, p).map_err(|r| refus = r).is_ok());
    autorise.then_some(()).ok_or(refus)
}

fn place_prise(dossier: &std::path::Path) -> std::io::Result<u64> {
    std::fs::read_dir(dossier)?.try_fold(0, |total, f| Ok(total + f?.metadata()?.len()))
}

async fn deposer(State(etat): Partage, entetes: HeaderMap, corps: Body) -> Result<Response, Refus> {
    // Les droits sont vérifiés avant de lire le corps en mémoire.
    let moi = moi(&etat, &entetes)?;
    peut_deposer(&etat, moi.as_ref())?;
    freiner(etat.depots.essayer(&moi.map_or(0, |c| c.id).to_string()))?;
    let octets = axum::body::to_bytes(corps, images::TAILLE_MAXIMALE).await.map_err(|_| INVALIDE)?;
    let _seul = etat.depot.lock().await;
    purger_abandons(&etat)?;
    if place_prise(&etat.images).map_err(interne)? + octets.len() as u64 > IMAGES_MAXIMALES {
        return Err(Refus(StatusCode::INSUFFICIENT_STORAGE, "plein"));
    }
    let ext = images::extension(&octets).ok_or(INVALIDE)?;
    let nom = format!("{}.{ext}", comptes::alea(16));
    tokio::fs::write(etat.images.join(&nom), &octets).await.map_err(interne)?;
    Ok((StatusCode::CREATED, Json(json!({ "nom": nom }))).into_response())
}

async fn image(State(etat): Partage, Path(nom): Path<String>, entetes: HeaderMap) -> Result<Response, Refus> {
    let genre = images::type_du_nom(&nom).ok_or(INTROUVABLE)?;
    let moi = moi(&etat, &entetes)?;
    let sortes = etat.base.sortes_avec(&nom).map_err(interne)?;
    if sortes.is_empty() {
        // Image déposée mais pas encore enregistrée : réservée à qui peut en déposer.
        peut_deposer(&etat, moi.as_ref())?;
    } else {
        let mut refus = INTROUVABLE;
        let visible = etat.appli.entites.iter().filter(|e| sortes.contains(&e.singulier)).any(|e| a_le_droit(moi.as_ref(), e.consulter).map_err(|r| refus = r).is_ok());
        if !visible {
            return Err(refus);
        }
    }
    let octets = tokio::fs::read(etat.images.join(&nom)).await.map_err(|_| INTROUVABLE)?;
    Ok(([(header::CONTENT_TYPE, genre)], octets).into_response())
}
