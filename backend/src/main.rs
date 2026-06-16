// --- Imports ---
use axum::{
    routing::get,
    Router,
};
use tower_http::cors::CorsLayer;
use tracing::info;

/// Declare the application's module tree — each `mod` maps to a file or folder under `src/`.
mod config;
mod handlers;
mod infra;
mod models;
mod repositories;
mod routes;
mod services;

/// Application entrypoint. Loads env vars, sets up logging, builds AppState,
/// configures the router with CORS, and starts the HTTP server.
#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();

    let host = std::env::var("BACKEND_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port = std::env::var("BACKEND_PORT").unwrap_or_else(|_| "3000".to_string());
    let bind_address = format!("{}:{}", host, port);

    let frontend_origin = match std::env::var("VITE_SITE_URL") {
        Ok(url) => url,
        Err(_) => {
            let frontend_host = std::env::var("FRONTEND_HOST")
                .unwrap_or_else(|_| "localhost".to_string());
            let frontend_port = std::env::var("FRONTEND_PORT")
                .unwrap_or_else(|_| "5173".to_string());
            let h = if frontend_host == "0.0.0.0" { "localhost" } else { &frontend_host };
            format!("http://{}:{}", h, frontend_port)
        }
    };

    info!("CORS: Allowing origin: {}", frontend_origin);

    let app_state = config::create_app_state().await.unwrap_or_else(|e| {
        eprintln!("ERROR: Failed to create app state: {}", e);
        std::process::exit(1);
    });

    static OPENAPI_JSON: &str = include_str!("../swagger.json");

    let app = Router::new()
        .route("/api/openapi.json", get(|| async {
            axum::response::Json(OPENAPI_JSON)
        }))
        .merge(routes::auth::routes(app_state.clone()))
        .merge(routes::class::routes(app_state.clone()));

    info!("All routes merged");

    let app = app.layer(
        CorsLayer::new()
            .allow_origin(tower_http::cors::AllowOrigin::exact(
                frontend_origin.parse::<axum::http::HeaderValue>().unwrap_or_else(|_| {
                    axum::http::HeaderValue::from_static("http://localhost:5173")
                })
            ))
            .allow_credentials(true)
            .allow_headers([
                axum::http::header::CONTENT_TYPE,
                axum::http::header::AUTHORIZATION,
                axum::http::header::ACCEPT,
                axum::http::header::COOKIE,
            ])
            .allow_methods([
                axum::http::Method::GET,
                axum::http::Method::POST,
                axum::http::Method::PUT,
                axum::http::Method::DELETE,
                axum::http::Method::OPTIONS,
                axum::http::Method::PATCH,
            ]),
    );

    info!("Backend running at http://{}", bind_address);

    let listener = tokio::net::TcpListener::bind(&bind_address)
        .await
        .unwrap_or_else(|e| {
            eprintln!("ERROR: Failed to bind to {}: {}", bind_address, e);
            std::process::exit(1);
        });

    info!("Server listening on {}", bind_address);
    axum::serve(listener, app).await.unwrap_or_else(|e| {
        eprintln!("ERROR: Server error: {}", e);
        std::process::exit(1);
    });
}
