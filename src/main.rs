//! `littera` : lire un texte, ouvrir l'application qu'il décrit.

use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use littera_langue::{Application, Public};

const USAGE: &str = "Littéra
  littera verifier <texte.lit>    dire ce qui a été compris
  littera ouvrir <texte.lit>      lancer l'application
      --port <numéro>             8080 par défaut, le suivant libre s'il est pris
      --hote <adresse>            127.0.0.1 par défaut ; 0.0.0.0 pour le réseau local
      --domaine <nom>         nom accepté sur le réseau (avec --hote)
      --https                 l'accès passe par HTTPS : cookie protégé
      --relais <adresse>      relais de confiance qui annonce l'adresse des visiteurs
      --sans-navigateur";

struct Options {
    hote: IpAddr,
    port: u16,
    navigateur: bool,
    domaines: Vec<String>,
    https: bool,
    relais: Option<IpAddr>,
}

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let resultat = match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["--version" | "-V"] => {
            println!("Littéra {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        ["verifier" | "vérifier", texte] => lire(Path::new(texte)).map(|a| raconter(&a)),
        ["ouvrir", texte, reste @ ..] => match options(reste) {
            Some(o) => ouvrir(Path::new(texte), o).await,
            None => Err(USAGE.to_owned()),
        },
        _ => Err(USAGE.to_owned()),
    };
    match resultat {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn options(mut args: &[&str]) -> Option<Options> {
    let mut o = Options { hote: IpAddr::from([127, 0, 0, 1]), port: 8080, navigateur: true, domaines: Vec::new(), https: false, relais: None };
    loop {
        args = match args {
            [] => return Some(o),
            ["--sans-navigateur", r @ ..] => {
                o.navigateur = false;
                r
            }
            ["--https", r @ ..] => {
                o.https = true;
                r
            }
            ["--domaine", v, r @ ..] => {
                o.domaines.push((*v).to_owned());
                r
            }
            ["--relais", v, r @ ..] => {
                o.relais = Some(v.parse().ok()?);
                r
            }
            ["--port", v, r @ ..] => {
                o.port = v.parse().ok()?;
                r
            }
            ["--hote", v, r @ ..] => {
                o.hote = v.parse().ok()?;
                r
            }
            _ => return None,
        };
    }
}

fn lire(chemin: &Path) -> Result<Application, String> {
    let texte = std::fs::read_to_string(chemin).map_err(|e| format!("Impossible de lire {} : {e}", chemin.display()))?;
    littera_langue::lire(&texte).map_err(|erreurs| {
        let details = erreurs.iter().map(|e| {
            let ou = if e.ligne > 0 { format!("Ligne {} : ", e.ligne) } else { String::new() };
            let cite = if e.phrase.is_empty() { String::new() } else { format!("« {} »\n  ", e.phrase) };
            format!("{ou}{cite}{}", e.conseil)
        });
        details.collect::<Vec<_>>().join("\n\n")
    })
}

fn raconter(a: &Application) {
    let qui = |p: Public| match p {
        Public::TousLesVisiteurs => "tout le monde",
        Public::Membres => "les membres",
        Public::Responsable => "la personne responsable",
    };
    println!("✓ J'ai compris « {} ».", a.nom);
    for e in &a.entites {
        let champs: Vec<_> = e.champs.iter().map(|c| c.nom.as_str()).collect();
        println!("\n  Des {} : {}", e.pluriel, champs.join(", "));
        println!("  • consulter : {}", qui(e.consulter));
        println!("  • ajouter : {}", qui(e.ajouter));
        println!("  • modifier : {}", qui(e.modifier));
        println!("  • supprimer : {}", qui(e.supprimer));
        if let Some(p) = e.emprunter {
            println!("  • emprunter : {}", qui(p));
        }
    }
}

/// `bibliotheque.lit` garde ses données dans `bibliotheque.donnees/`, à côté.
fn dossier_des_donnees(texte: &Path) -> PathBuf {
    texte.with_extension("donnees")
}

async fn ecouter(o: &Options) -> Result<tokio::net::TcpListener, String> {
    for port in o.port..=o.port.saturating_add(20) {
        match tokio::net::TcpListener::bind(SocketAddr::new(o.hote, port)).await {
            Ok(l) => return Ok(l),
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => continue,
            Err(e) => return Err(format!("Impossible d'écouter sur {} : {e}", o.hote)),
        }
    }
    Err(format!("Aucun port libre à partir de {}.", o.port))
}

async fn ouvrir(texte: &Path, o: Options) -> Result<(), String> {
    let appli = lire(texte)?;
    let dossier = dossier_des_donnees(texte);
    let nom = appli.nom.clone();
    let local = o.hote.is_loopback();
    let moteur = littera_moteur::ouvrir(appli, &dossier, littera_moteur::Reglages { local, domaines: o.domaines.clone(), https: o.https, relais: o.relais })?;
    let ecoute = ecouter(&o).await?;
    let port = ecoute.local_addr().map_err(|e| e.to_string())?.port();
    let adresse = format!("http://localhost:{port}");
    println!("✓ « {nom} » est ouverte : {adresse}");
    println!("  Données : {}", dossier.display());
    if let Some(code) = &moteur.code_installation {
        println!("  Code pour créer le compte responsable : {code}");
    }
    if !local {
        println!("  Attention : accessible au réseau, sans chiffrement. Pour Internet, place-la derrière un accès HTTPS.");
    }
    println!("  Ctrl+C pour fermer.");
    if o.navigateur {
        if let Err(e) = std::process::Command::new("xdg-open").arg(&adresse).spawn() {
            println!("  Ouvre l'adresse dans ton navigateur ({e}).");
        }
    }
    littera_moteur::servir(ecoute, moteur.routeur).await
}
