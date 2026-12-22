//! Fait vivre une application décrite par un texte Littéra.

mod api;
mod comptes;
mod donnees;
mod images;
mod pages;

use std::path::Path;

use littera_langue::Application;

pub use api::{Reglages, FICHES_MAXIMALES};

pub struct Moteur {
    pub routeur: axum::Router,
    /// Présent tant que le compte responsable n'existe pas.
    pub code_installation: Option<String>,
}

pub fn ouvrir(appli: Application, dossier: &Path, reglages: Reglages) -> Result<Moteur, String> {
    let base = donnees::Base::ouvrir(dossier)?;
    let code = base.sans_responsable()?.then(|| comptes::alea(8));
    let etat = api::Etat::nouveau(appli, base, dossier.join("images"), code.clone(), reglages);
    Ok(Moteur { routeur: api::routeur(etat), code_installation: code })
}

pub async fn servir(ecoute: tokio::net::TcpListener, routeur: axum::Router) -> Result<(), String> {
    let fin = async {
        if let Err(e) = tokio::signal::ctrl_c().await {
            eprintln!("Erreur Littéra : {e}");
        }
    };
    axum::serve(ecoute, routeur.into_make_service_with_connect_info::<std::net::SocketAddr>()).with_graceful_shutdown(fin).await.map_err(|e| format!("serveur : {e}"))
}
