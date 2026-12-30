use std::{env, path::Path};
use tokio::{net::TcpListener, signal};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listen = env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let db = env::var("DB_PATH").unwrap_or_else(|_| "var/inbox.sqlite3".into());
    let mut args = env::args().skip(1);
    if let Some(option) = args.next() {
        if option != "--inbox" || args.len() > 1 {
            return Err("Penggunaan: rama-portfolio [--inbox [1-100]]".into());
        }
        let limit = args.next().map(|n| n.parse()).transpose()?.unwrap_or(20);
        return rama_portfolio::services::storage::print_inbox(Path::new(&db), limit);
    }
    let trusted = env::var("TRUSTED_PROXY_CIDRS")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::parse)
        .collect::<Result<Vec<_>, _>>()?;
    let app = rama_portfolio::router(Path::new("."), Path::new(&db), trusted)?;
    let listener = TcpListener::bind(&listen).await?;
    println!("Rama / Axum listening on {}", listener.local_addr()?);
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown())
    .await?;
    Ok(())
}

async fn shutdown() {
    #[cfg(unix)]
    {
        if let Ok(mut term) = signal::unix::signal(signal::unix::SignalKind::terminate()) {
            tokio::select! { _=term.recv()=>{}, _=signal::ctrl_c()=>{} }
            return;
        }
    }
    let _ = signal::ctrl_c().await;
}
