use crate::AppState;
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{Html, IntoResponse, Response},
};
use minijinja::{Value, context};

fn render(s: &AppState, name: &str, vars: Value, code: StatusCode) -> Response {
    let result = s
        .templates
        .get_template(name)
        .and_then(|tpl| tpl.render(vars));
    match result {
        Ok(html) => (code, Html(html)).into_response(),
        Err(e) => {
            eprintln!("Render {name} gagal: {e:#}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Halaman tidak dapat dimuat.",
            )
                .into_response()
        }
    }
}

pub async fn home(State(s): State<AppState>, headers: HeaderMap) -> Response {
    // The HTTP edge route can only restrict rendering. POST remains HTTPS-only at ingress.
    let read_only = headers.contains_key("x-rama-read-only");
    render(
        &s,
        "index.html",
        context! {site=>s.catalog.as_ref(), current=>"home", read_only=>read_only},
        StatusCode::OK,
    )
}

pub async fn detail(State(s): State<AppState>, Path(slug): Path<String>) -> Response {
    let projects = &s.catalog.projects;
    match projects.iter().position(|p| p.slug == slug) {
        Some(i) => render(
            &s,
            "project.html",
            context! {
                site=>s.catalog.as_ref(), current=>"project", project=>&projects[i],
                after=>&projects[(i+1)%projects.len()], number=>i+1
            },
            StatusCode::OK,
        ),
        None => missing(State(s)).await,
    }
}

pub async fn missing(State(s): State<AppState>) -> Response {
    render(
        &s,
        "404.html",
        context! {site=>s.catalog.as_ref(),current=>"missing"},
        StatusCode::NOT_FOUND,
    )
}
