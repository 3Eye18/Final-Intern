use axum::{
    extract::{Extension, State},
    http::{header::AUTHORIZATION, StatusCode},
    response::{IntoResponse, Response},
    Json,
};

pub use crate::infra::jwt::jwt::Claims;
pub use crate::infra::response::ApiResponse;

use crate::config::AppState;
use crate::models::users::{AuthResponse, LoginRequest, RegisterRequest, UpdateUserRequest};

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Response {
    let auth_service = state.auth_service.as_ref();

    match auth_service.register(&payload.email, &payload.password, &payload.name).await {
        Ok((token, user)) => (
            StatusCode::CREATED,
            Json(ApiResponse::success(AuthResponse { token, user })),
        ).into_response(),
        Err(e) => {
            eprintln!("Registration error: {:?}", e);
            (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse::<()>::error("Registration failed")),
            ).into_response()
        }
    }
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Response {
    let auth_service = state.auth_service.as_ref();

    match auth_service.login(&payload.identity, &payload.password).await {
        Ok((token, user)) => (
            StatusCode::OK,
            Json(ApiResponse::success(AuthResponse { token, user })),
        ).into_response(),
        Err(e) => {
            let message = e.to_string();
            if message.contains("verify") {
                (StatusCode::FORBIDDEN, Json(ApiResponse::<()>::error("Please verify your email before logging in"))).into_response()
            } else {
                (StatusCode::UNAUTHORIZED, Json(ApiResponse::<()>::error("Invalid credentials"))).into_response()
            }
        }
    }
}

pub async fn get_me(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Response {
    let auth_service = state.auth_service.as_ref();

    match auth_service.get_user_by_id(&claims.sub).await {
        Ok(user) => (StatusCode::OK, Json(ApiResponse::success(user))).into_response(),
        Err(_) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<()>::error("User not found")),
        ).into_response(),
    }
}

pub async fn update_me(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<UpdateUserRequest>,
) -> Response {
    let auth_service = state.auth_service.as_ref();

    match auth_service.update_user(&claims.sub, payload.name.as_deref()).await {
        Ok(user) => (StatusCode::OK, Json(ApiResponse::success(user))).into_response(),
        Err(_) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<()>::error("Update failed")),
        ).into_response(),
    }
}

pub async fn delete_me(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Response {
    let auth_service = state.auth_service.as_ref();

    match auth_service.delete_user(&claims.sub).await {
        Ok(()) => (
            StatusCode::OK,
            Json(ApiResponse::<String>::success("Account deleted".to_string())),
        ).into_response(),
        Err(_) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<()>::error("Delete failed")),
        ).into_response(),
    }
}

pub async fn auth_middleware(
    State(state): State<AppState>,
    mut request: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let auth_service = state.auth_service.as_ref();

    let auth_header = request.headers().get(AUTHORIZATION);
    tracing::debug!("Authorization header: {:?}", auth_header);

    let token = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "));

    tracing::debug!("Extracted token: {:?}", token.map(|t| &t[..30.min(t.len())]));

    let token = match token {
        Some(t) => t,
        None => {
            tracing::warn!("No token found in request");
            return (
                StatusCode::UNAUTHORIZED,
                Json(ApiResponse::<()>::error("No token provided")),
            ).into_response();
        }
    };

    match auth_service.validate_token(token) {
        Ok(claims) => {
            tracing::debug!("Token validated successfully for user: {}", claims.sub);
            request.extensions_mut().insert(claims);
            next.run(request).await
        }
        Err(e) => {
            tracing::error!("Token validation failed: {}", e);
            (
                StatusCode::UNAUTHORIZED,
                Json(ApiResponse::<()>::error("Invalid token")),
            ).into_response()
        }
    }
}
