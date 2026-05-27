use crate::config::AppConfig;
use crate::routers::build_global_routers;
use crate::state::AppState;
use clap::Parser;
use tracing::{error, info};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

mod config;

mod error;
mod routers;
mod state;
mod utils;
mod extractors;
mod handlers;
mod models;

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    info!("signal received, starting graceful shutdown");
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .with(
            tracing_subscriber::fmt::layer()
                .with_ansi_sanitization(true)
                .with_line_number(true)
                .pretty(),
        )
        .init();
    let app_config = AppConfig::parse();
    info!("success to init app config: {:?}", &app_config);


    if let Err(e) = std::fs::remove_file("./omini.db"){
        error!("{}",e);
    }

    let pool = match toasty::Db::builder()
        .models(toasty::models!(crate::*))
        .connect("sqlite:./omini.db")
        .await{
        Ok(p) => p,
        Err(e) =>{
            error!("{}",e);
            return;
        }
    };

    // if let Err(e) =  pool.reset_db().await {
    //     error!("{}",e);
    //     return;
    // }
    // std::thread::sleep(std::time::Duration::from_secs(3));

    //这个才是自动建库，建表
    if let Err(e) = pool.push_schema().await{
        error!("{}",e);
        return;
    }

    let app_state = AppState {
        pool,
    };
    info!("success to init app state");

    let app_listener =
        match tokio::net::TcpListener::bind(format!("{}:{}", &app_config.host, &app_config.port))
            .await
        {
            Ok(listener) => listener,
            Err(e) => {
                error!("{}", e);
                return;
            }
        };

    let app_routers = build_global_routers(app_state);
    info!("success to init app routers");

    if let Err(e) = axum::serve(
        app_listener,
        app_routers.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    {
        error!("{}", e);
    }
}
