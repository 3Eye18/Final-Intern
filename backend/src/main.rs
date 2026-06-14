// --- Imports ---
// axum: web framework. Router builds the API, routing::get handles GET requests.
// tower_http: middleware for CORS (allowing frontend to talk to backend).
// tracing: logging library (like console.log for the server).
use axum::{
    routing::get,
    Router,
};
use tower_http::cors::CorsLayer;
use tracing::info;

// These declare the modules (folders) our code is organized into.
// Each "mod" tells Rust to look for that file or folder in src/.
mod config;       // AppState setup — wires together all services and repositories
mod handlers;     // Functions that handle incoming HTTP requests
mod infra;        // Infrastructure: PocketBase client, JWT auth, response helpers
mod models;       // Data structures (structs) for users, classes, etc.
mod repositories; // Database access layer — talks to PocketBase
mod routes;       // Defines which URL paths map to which handlers
mod services;     // Business logic layer — sits between handlers and repositories

// This is the program entrypoint — like main() in other languages.
// #[tokio::main] makes it async (non-blocking), so the server can handle
// many requests at the same time without waiting.
#[tokio::main]
async fn main() {
    // Load environment variables from .env file into process memory.
    // .ok() means "ignore if .env doesn't exist" (not a crash).
    dotenvy::dotenv().ok();

    // Set up the logging system so our info!() and debug!() calls print to terminal.
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();

    // --- Step 1: Read settings from environment variables ---
    // These determine which IP address and port the server listens on.
    let host = std::env::var("BACKEND_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port = std::env::var("BACKEND_PORT").unwrap_or_else(|_| "3000".to_string());
    let bind_address = format!("{}:{}", host, port);

    // Figure out where the frontend is running (for CORS — allowing browser requests).
    let frontend_origin = match std::env::var("VITE_SITE_URL") {
        Ok(url) => url,
        Err(_) => {
            let frontend_host = std::env::var("FRONTEND_HOST").unwrap_or_else(|_| "localhost".to_string());
            let frontend_port = std::env::var("FRONTEND_PORT").unwrap_or_else(|_| "5173".to_string());
            let h = if frontend_host == "0.0.0.0" { "localhost" } else { &frontend_host };
            format!("http://{}:{}", h, frontend_port)
        }
    };

    info!("CORS: Allowing origin: {}", frontend_origin);

    // --- Step 2: Build the application state ---
    // AppState is a struct that holds all our shared resources:
    // - PocketBase client (to talk to the database)
    // - All repositories (database queries)
    // - All services (business logic)
    // It's created once and shared across all requests.
    let app_state = config::create_app_state().await.unwrap_or_else(|e| {
        eprintln!("ERROR: Failed to create app state: {}", e);
        std::process::exit(1);
    });

    // Load the OpenAPI specification file (API documentation) as a string at compile time.
    static OPENAPI_JSON: &str = include_str!("../swagger.json");

    // --- Step 3: Build the router ---
    // The Router matches incoming URL paths to handler functions.
    // Each .merge() adds a group of routes from a separate file.
    let app = Router::new()
        .route("/api/openapi.json", get(|| async {
            axum::response::Json(OPENAPI_JSON)
        }))
        .merge(routes::auth::routes(app_state.clone()))
        .merge(routes::class::routes(app_state.clone()));

    info!("✅ All routes merged");

    // --- Step 4: Add CORS middleware ---
    // CORS (Cross-Origin Resource Sharing) tells the browser it's okay for
    // our frontend (localhost:5173) to talk to our backend (localhost:3000).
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

    info!("✅ Backend running at http://{}", bind_address);

    // --- Step 5: Start the server ---
    // Create a TCP listener (opens a network port) and start serving requests.
    let listener = tokio::net::TcpListener::bind(&bind_address)
        .await
        .unwrap_or_else(|e| {
            eprintln!("ERROR: Failed to bind to {}: {}", bind_address, e);
            std::process::exit(1);
        });

    info!("🚀 Server listening on {}", bind_address);
    axum::serve(listener, app).await.unwrap_or_else(|e| {
        eprintln!("ERROR: Server error: {}", e);
        std::process::exit(1);
    });
}