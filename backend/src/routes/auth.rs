use axum::{
    middleware,
    routing::{delete, get, post, put},
    Router,
};

use crate::config::AppState;
use crate::handlers::auth_handler::{
    auth_middleware, delete_me, get_me, login, register, update_me,
};

/// Builds the auth route group:
/// - Public: `/api/auth/register`, `/api/auth/login`
/// - Protected (JWT required): `/api/auth/me` (GET, PUT, DELETE)
pub fn routes(state: AppState) -> Router {
    let public_routes = Router::new()
        .route("/api/auth/register", post(register))
        .route("/api/auth/login", post(login));

    let protected_routes = Router::new()
        .route("/api/auth/me", get(get_me))
        .route("/api/auth/me", put(update_me))
        .route("/api/auth/me", delete(delete_me))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    public_routes.merge(protected_routes).with_state(state)
}
