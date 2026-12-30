use super::error;
use crate::{AppState, models::Inquiry};
use axum::{
    Json,
    extract::{Path, State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};
use std::sync::atomic::Ordering;

pub async fn links(State(s): State<AppState>) -> Json<Value> {
    Json(json!(s.catalog.links))
}
pub async fn skills(State(s): State<AppState>) -> Json<Value> {
    Json(json!(s.catalog.skills))
}
pub async fn experience(State(s): State<AppState>) -> Json<Value> {
    Json(json!(s.catalog.experience))
}
pub async fn projects(State(s): State<AppState>) -> Json<Value> {
    Json(json!(s.catalog.projects))
}
pub async fn project(State(s): State<AppState>, Path(slug): Path<String>) -> Response {
    match s.catalog.projects.iter().find(|p| p.slug == slug) {
        Some(p) => Json(p).into_response(),
        None => error(StatusCode::NOT_FOUND, "Proyek tidak ditemukan."),
    }
}

pub async fn summary(State(s): State<AppState>) -> Json<Value> {
    Json(json!({
        "service":"rama-portfolio","scope":"current_process",
        "uptime_seconds": s.started.elapsed().as_secs(),
        "requests_total": s.requests.load(Ordering::Relaxed),
        "projects":s.catalog.projects.len(),
        "vps_metrics":null
    }))
}

pub async fn health() -> Json<Value> {
    Json(json!({"status":"ok"}))
}
pub async fn ready(State(state): State<AppState>) -> Response {
    let inbox = state.inbox.clone();
    if tokio::task::spawn_blocking(move || inbox.ready())
        .await
        .unwrap_or(false)
    {
        return Json(json!({"status":"ready"})).into_response();
    }
    error(StatusCode::SERVICE_UNAVAILABLE, "Penyimpanan belum siap.")
}

pub async fn inquire(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<Inquiry>, JsonRejection>,
) -> Response {
    if headers
        .get("sec-fetch-site")
        .is_some_and(|v| v == "cross-site")
    {
        return error(StatusCode::FORBIDDEN, "Kirim pesan dari halaman kontak.");
    }
    let Json(raw) = match body {
        Ok(item) => item,
        Err(failure) => {
            let code = failure.status();
            let message = match code {
                StatusCode::PAYLOAD_TOO_LARGE => "Ukuran data melebihi 12 KiB.",
                StatusCode::UNSUPPORTED_MEDIA_TYPE => "Gunakan application/json.",
                _ => "Format pesan tidak sesuai. Isi nama, email, dan pesan.",
            };
            return error(code, message);
        }
    };
    let clean = match raw.cleaned() {
        Ok(data) => data,
        Err(message) => return error(StatusCode::UNPROCESSABLE_ENTITY, message),
    };
    let db = state.inbox.clone();
    match tokio::task::spawn_blocking(move || db.add(clean)).await {
        Ok(Ok(id)) => (
            StatusCode::CREATED,
            Json(json!({"id":id,"status":"stored"})),
        )
            .into_response(),
        _ => error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Pesan belum tersimpan. Coba beberapa saat lagi.",
        ),
    }
}

pub async fn missing() -> Response {
    error(StatusCode::NOT_FOUND, "Endpoint tidak ditemukan.")
}
