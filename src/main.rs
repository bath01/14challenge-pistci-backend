mod handlers;
mod models;

use axum::{routing::get, Router};
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/places", get(handlers::get_places))
        .route("/places/{id}", get(handlers::get_place_by_id))
        .route("/places/category/{category}", get(handlers::get_places_by_category))
        .layer(CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Serveur démarré sur http://0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
}
