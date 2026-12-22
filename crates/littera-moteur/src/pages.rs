//! Interface web, compilée dans le binaire : aucune ressource extérieure.

use axum::http::header::CONTENT_TYPE;
use axum::response::IntoResponse;

pub async fn accueil() -> impl IntoResponse {
    ([(CONTENT_TYPE, "text/html; charset=utf-8")], include_str!("../../../ui/dist/index.html"))
}

pub async fn script() -> impl IntoResponse {
    ([(CONTENT_TYPE, "text/javascript; charset=utf-8")], include_str!("../../../ui/dist/assets/app.js"))
}

pub async fn style() -> impl IntoResponse {
    ([(CONTENT_TYPE, "text/css; charset=utf-8")], include_str!("../../../ui/dist/assets/app.css"))
}
