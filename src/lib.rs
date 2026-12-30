pub mod handlers;
pub mod middleware;
pub mod models;
pub mod services;

use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::StatusCode,
    middleware::from_fn_with_state,
    routing::{get, post},
};
use handlers::{api, pages};
use ipnet::IpNet;
use minijinja::Environment;
use services::{catalog::templates, storage::Inbox};
use std::{
    path::Path,
    sync::{Arc, atomic::AtomicU64},
    time::{Duration, Instant},
};
use tower_http::{
    compression::CompressionLayer,
    services::{ServeDir, ServeFile},
    timeout::TimeoutLayer,
};

#[derive(Clone)]
pub struct AppState {
    catalog: Arc<models::Catalog>,
    templates: Arc<Environment<'static>>,
    inbox: Arc<Inbox>,
    trusted: Arc<Vec<IpNet>>,
    limiter: Arc<middleware::Throttle>,
    requests: Arc<AtomicU64>,
    started: Instant,
}

pub fn router(
    root: &Path,
    db: &Path,
    trusted: Vec<IpNet>,
) -> Result<Router, Box<dyn std::error::Error>> {
    let public = root.join("public").canonicalize()?;
    let parent = db
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    std::fs::create_dir_all(parent)?;
    if parent.canonicalize()?.starts_with(&public) || db.is_symlink() {
        return Err("DB_PATH harus berada di luar public/ dan tidak boleh berupa symlink".into());
    }
    let state = AppState {
        catalog: Arc::new(models::Catalog::load(root)?),
        templates: Arc::new(templates(root)?),
        inbox: Arc::new(Inbox::open(db)?),
        trusted: Arc::new(trusted),
        limiter: Arc::default(),
        requests: Arc::new(AtomicU64::new(0)),
        started: Instant::now(),
    };
    let api = Router::new()
        .route("/links", get(api::links))
        .route("/skills", get(api::skills))
        .route("/experience", get(api::experience))
        .route("/projects", get(api::projects))
        .route("/projects/{slug}", get(api::project))
        .route("/telemetry/summary", get(api::summary))
        .route(
            "/inquiries",
            post(api::inquire)
                .layer(DefaultBodyLimit::max(12 * 1024))
                .route_layer(from_fn_with_state(state.clone(), middleware::limit)),
        )
        .fallback(api::missing);
    let mut app = Router::new()
        .route("/", get(pages::home))
        .route("/projects/{slug}", get(pages::detail))
        .route("/healthz", get(api::health))
        .route("/readyz", get(api::ready))
        .nest("/api", api);
    for dir in ["media", "fonts", "artifacts"] {
        app = app.nest_service(
            &format!("/{dir}"),
            ServeDir::new(public.join(dir)).append_index_html_on_directories(false),
        );
    }
    for name in ["site.css", "site.js", "favicon.svg", "robots.txt"] {
        app = app.route_service(&format!("/{name}"), ServeFile::new(public.join(name)));
    }
    Ok(app
        .fallback(pages::missing)
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(15),
        ))
        .layer(CompressionLayer::new())
        .layer(from_fn_with_state(state.clone(), middleware::common))
        .with_state(state))
}
