use std::net::{Ipv4Addr, SocketAddr};

use tokio::{net::TcpListener, signal};
use tracing_subscriber::EnvFilter;
use ubuild_api::{config::Config, db::Db, jobs, routes, state::AppState};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // `ubuild-api healthcheck` lets the container image, which has no shell or curl, check itself.
    if std::env::args().nth(1).as_deref() == Some("healthcheck") {
        let port = std::env::var("PORT").unwrap_or_else(|_| "8080".into());
        reqwest::get(format!("http://127.0.0.1:{port}/health/live")).await?.error_for_status()?;
        return Ok(());
    }
    // `ubuild-api openapi` prints the contract; the frontend's types are generated from it.
    if std::env::args().nth(1).as_deref() == Some("openapi") {
        println!("{}", serde_json::to_string_pretty(&routes::openapi())?);
        return Ok(());
    }
    tracing_subscriber::fmt().json().with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,sqlx=warn".into())).init();

    let config = Config::from_env()?;
    let db = Db::connect(&config.database_url, config.db_max_connections).await?;
    let address = SocketAddr::from((Ipv4Addr::UNSPECIFIED, config.port));
    let state = AppState::new(config, db);
    let maintenance = tokio::spawn(jobs::run(state.clone()));

    let listener = TcpListener::bind(address).await?;
    tracing::info!(%address, "listening");
    axum::serve(listener, routes::router(state.clone()).into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(shutdown())
        .await?;
    maintenance.abort();
    state.db.pool.close().await;
    Ok(())
}

async fn shutdown() {
    let interrupt = async { signal::ctrl_c().await.ok() };
    #[cfg(unix)]
    let terminate = async {
        match signal::unix::signal(signal::unix::SignalKind::terminate()) {
            Ok(mut s) => s.recv().await,
            Err(_) => std::future::pending().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<Option<()>>();
    tokio::select! { _ = interrupt => {}, _ = terminate => {} }
    tracing::info!("shutting down");
}
