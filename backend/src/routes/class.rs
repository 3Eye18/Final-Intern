use axum::{
    middleware,
    routing::{delete, get, post, put},
    Router,
};

use crate::config::AppState;
use crate::handlers::auth_handler::auth_middleware;
use crate::handlers::class_handler::{
    create_class, delete_class, get_class, get_class_by_code, join_class, leave_class,
    list_class_members, list_classes, transfer_head_teacher, update_class,
};

/// Builds the class route group:
/// - Public: GET /api/classes/code/:code (lookup by join code)
/// - Protected (JWT required): CRUD, join, leave, members, transfer-admin
pub fn routes(state: AppState) -> Router {
    let public_routes = Router::new()
        .route("/api/classes/code/:code", get(get_class_by_code));

    let protected_routes = Router::new()
        .route("/api/classes", get(list_classes))
        .route("/api/classes", post(create_class))
        .route("/api/classes/join", post(join_class))
        .route("/api/classes/:class_id", get(get_class))
        .route("/api/classes/:class_id", put(update_class))
        .route("/api/classes/:class_id", delete(delete_class))
        .route("/api/classes/:class_id/leave", post(leave_class))
        .route("/api/classes/:class_id/members", get(list_class_members))
        .route("/api/classes/:class_id/transfer-admin", post(transfer_head_teacher))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    public_routes.merge(protected_routes).with_state(state)
}
