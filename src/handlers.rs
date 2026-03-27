use axum::{extract::Path, http::StatusCode, Json};

use crate::models::{places, Place};

pub async fn get_places() -> Json<Vec<Place>> {
    Json(places())
}

pub async fn get_place_by_id(Path(id): Path<u32>) -> Result<Json<Place>, StatusCode> {
    places()
        .into_iter()
        .find(|p| p.id == id)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

pub async fn get_places_by_category(Path(category): Path<String>) -> Json<Vec<Place>> {
    let filtered = places()
        .into_iter()
        .filter(|p| p.category.to_lowercase().contains(&category.to_lowercase()))
        .collect();
    Json(filtered)
}
