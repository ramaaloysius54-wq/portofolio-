use axum::{
    Router,
    body::{Body, to_bytes},
    extract::ConnectInfo,
    http::{Request, StatusCode},
    response::Response,
};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::{net::SocketAddr, path::Path};
use tempfile::{TempDir, tempdir};
use tower::ServiceExt;

fn site() -> (Router, TempDir) {
    let dir = tempdir().unwrap();
    let app = rama_portfolio::router(
        Path::new(env!("CARGO_MANIFEST_DIR")),
        &dir.path().join("inbox.db"),
        vec![],
    )
    .unwrap();
    (app, dir)
}

async fn request(app: &Router, req: Request<Body>) -> Response {
    app.clone().oneshot(req).await.unwrap()
}
async fn get(app: &Router, url: &str) -> Response {
    request(app, Request::get(url).body(Body::empty()).unwrap()).await
}
async fn post(app: &Router, data: Value) -> Response {
    let req = Request::post("/api/inquiries")
        .extension(ConnectInfo(SocketAddr::from(([192, 0, 2, 10], 1234))))
        .header("Content-Type", "application/json")
        .body(Body::from(data.to_string()))
        .unwrap();
    request(app, req).await
}
async fn text(res: Response) -> String {
    let raw = to_bytes(res.into_body(), 2_000_000).await.unwrap();
    String::from_utf8(raw.to_vec()).unwrap()
}
async fn data(res: Response) -> Value {
    serde_json::from_str(&text(res).await).unwrap()
}

fn inquiry() -> Value {
    json!({"name":"  Ibu   Sari  ", "email":"sari+test@example.org","message":"  Tolong tinjau proses deployment kami.\r\nTerima kasih. "})
}

#[tokio::test]
async fn read_only_edge_omits_contact_fields() {
    let (app, _db) = site();
    let req = Request::get("/")
        .header("x-rama-read-only", "true")
        .body(Body::empty())
        .unwrap();
    let page = text(request(&app, req).await).await;
    assert!(page.contains("Formulir sementara dinonaktifkan"));
    assert!(
        page.replace("&#x2f;", "/")
            .contains("github.com/Ramaaloysius12")
    );
    assert!(!page.contains("/api/inquiries"));
    assert!(!page.contains("type=\"email\""));
    let direct = text(get(&app, "/").await).await;
    assert!(direct.contains("id=\"inquiry\""));
    assert!(direct.contains("/api/inquiries"));
}

#[tokio::test]
async fn api_and_pages_share_seven_projects() {
    let (app, _db) = site();
    let res = get(&app, "/").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(res.headers().contains_key("content-security-policy"));
    assert_eq!(res.headers()["x-content-type-options"], "nosniff");
    let page = text(res).await;
    assert!(page.contains("CV Megah Glory"));
    assert!(page.contains("CV Kunikita Persada"));
    let projects = data(get(&app, "/api/projects").await).await;
    assert_eq!(projects.as_array().unwrap().len(), 7);
    for p in projects.as_array().unwrap() {
        let slug = p["slug"].as_str().unwrap();
        assert!(page.contains(slug));
        let route = format!("/projects/{slug}");
        let api = data(get(&app, &format!("/api{route}")).await).await;
        assert_eq!(*p, api);
        let html = get(&app, &route).await;
        assert_eq!(html.status(), StatusCode::OK);
        assert!(text(html).await.contains("Implementasi teknis"));
        let artifact = format!("/artifacts/{}", p["artifact"].as_str().unwrap());
        assert_eq!(get(&app, &artifact).await.status(), StatusCode::OK);
    }
}

#[tokio::test]
async fn endpoints_and_assets_are_present() {
    let (app, _db) = site();
    for url in [
        "/healthz",
        "/readyz",
        "/site.css",
        "/site.js",
        "/favicon.svg",
        "/fonts/geist.woff2",
    ] {
        assert_eq!(get(&app, url).await.status(), StatusCode::OK, "{url}");
    }
    let links = data(get(&app, "/api/links").await).await;
    assert_eq!(links["domain"], "portofoliorama.my.id");
    assert_eq!(links["sites"].as_array().unwrap().len(), 3);
    let skills = data(get(&app, "/api/skills").await).await;
    assert!(skills.as_array().unwrap().len() >= 6);
    let jobs = data(get(&app, "/api/experience").await).await;
    assert_eq!(jobs.as_array().unwrap().len(), 2);
    let summary = data(get(&app, "/api/telemetry/summary").await).await;
    assert_eq!(summary["scope"], "current_process");
    assert!(summary["requests_total"].as_u64().unwrap() >= 10);
    assert!(summary["vps_metrics"].is_null());
    let assets = data(get(&app, "/media/manifest.json").await).await;
    for item in assets.as_object().unwrap().values() {
        if let Some(url) = item["src"].as_str() {
            assert_eq!(get(&app, url).await.status(), 200, "{url}");
        }
    }
}

#[tokio::test]
async fn missing_pages_and_private_files_do_not_leak() {
    let (app, _db) = site();
    for url in [
        "/api/projects/not-here",
        "/projects/no-such-project",
        "/api/missing",
        "/var/inbox.sqlite3",
        "/content/projects.json",
        "/Cargo.toml",
        "/media/..%2f..%2fvar/inbox.sqlite3",
    ] {
        assert_eq!(get(&app, url).await.status(), 404, "{url}");
    }
    assert_eq!(get(&app, "/api/inquiries").await.status(), 405);
}

#[tokio::test]
async fn message_is_normalized_and_survives_a_restart() {
    let (app, dir) = site();
    let res = post(&app, inquiry()).await;
    assert_eq!(res.status(), 201);
    let receipt = data(res).await;
    assert_eq!(receipt["status"], "stored");
    assert!(receipt.get("email").is_none());
    drop(app);
    let conn = Connection::open(dir.path().join("inbox.db")).unwrap();
    let row: (String, String, String) = conn
        .query_row(
            "SELECT name,email,message FROM inquiries WHERE id=?1",
            [receipt["id"].as_str().unwrap()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(row.0, "Ibu Sari");
    assert_eq!(row.1, "sari+test@example.org");
    assert_eq!(
        row.2,
        "Tolong tinjau proses deployment kami.\nTerima kasih."
    );
}

#[tokio::test]
async fn reject_unsafe_or_oversize_data() {
    let (app, dir) = site();
    for (key, value) in [
        ("name", "X"),
        ("email", "a@x"),
        ("message", "sebuah pesan <i>baru sekali</i>"),
        ("field", "extra"),
    ] {
        let mut item = inquiry();
        item[key] = json!(value);
        assert_eq!(post(&app, item).await.status(), 422);
    }
    let mut item = inquiry();
    item["message"] = json!("x".repeat(14000));
    assert_eq!(post(&app, item).await.status(), 413);
    let db = Connection::open(dir.path().join("inbox.db")).unwrap();
    assert_eq!(
        db.query_row("SELECT count(*) FROM inquiries", [], |r| r.get::<_, u32>(0))
            .unwrap(),
        0
    );
}

#[tokio::test]
async fn content_type_and_origin_must_be_valid() {
    let (app, _db) = site();
    for (kind, origin, expected) in [
        ("text/plain", "same-origin", 415),
        ("application/json", "cross-site", 403),
    ] {
        let req = Request::post("/api/inquiries")
            .extension(ConnectInfo(SocketAddr::from(([192, 0, 2, 3], 1234))))
            .header("Content-Type", kind)
            .header("Sec-Fetch-Site", origin)
            .body(Body::from(inquiry().to_string()))
            .unwrap();
        assert_eq!(request(&app, req).await.status(), expected);
    }
}

#[tokio::test]
async fn throttle_is_per_peer_and_counts_rejections() {
    let (app, _db) = site();
    for i in 1..=6 {
        let req = Request::post("/api/inquiries")
            .extension(ConnectInfo(SocketAddr::from(([192, 0, 2, 7], 1234))))
            .header("X-Forwarded-For", format!("192.0.2.{i}"))
            .header("Content-Type", "application/json")
            .body(Body::from("{}"))
            .unwrap();
        let res = request(&app, req).await;
        if i < 6 {
            assert_eq!(res.status(), 422)
        } else {
            assert_eq!(res.status(), 429);
            assert!(res.headers().contains_key("retry-after"));
        }
    }
    assert_eq!(post(&app, inquiry()).await.status(), 201);
}

#[test]
fn no_sqlite_in_public_tree() {
    let root = tempdir().unwrap();
    let db = root.path().join("public/media/inbox.db");
    assert!(rama_portfolio::router(root.path(), &db, vec![]).is_err());
    assert!(!db.exists());
}

#[tokio::test]
async fn cli_reads_without_http_access() {
    let (app, dir) = site();
    assert_eq!(post(&app, inquiry()).await.status(), 201);
    let run = |limit: &str| {
        std::process::Command::new(env!("CARGO_BIN_EXE_rama-portfolio"))
            .env("DB_PATH", dir.path().join("inbox.db"))
            .args(["--inbox", limit])
            .output()
            .unwrap()
    };
    let ok = run("1");
    assert!(ok.status.success());
    let message: Value = serde_json::from_slice(&ok.stdout).unwrap();
    assert_eq!(message["name"], "Ibu Sari");
    assert!(!run("101").status.success());
    assert_eq!(get(&app, "/api/inbox").await.status(), 404);
}
