use axum::{
    extract::{Extension, State, Path},
    http::StatusCode,
    response::IntoResponse,
    Json,
};

use super::auth_handler::{ApiResponse, Claims};
use crate::config::AppState;
use crate::models::class::{CreateClassRequest, JoinClassRequest, ClassMembers, TransferAdminRequest};
use crate::models::enrollment::Enrollment;

/// Maps an error message string to the appropriate HTTP status code.
fn get_error_status(message: &str) -> StatusCode {
    if message.contains("Not a member") || message.contains("Not enrolled") {
        StatusCode::FORBIDDEN
    } else if message.contains("Unauthorized") || message.contains("Only") {
        StatusCode::FORBIDDEN
    } else if message.contains("not found") {
        StatusCode::NOT_FOUND
    } else {
        StatusCode::BAD_REQUEST
    }
}

/// POST /api/classes — creates a new class and enrolls the creator as head teacher.
pub async fn create_class(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<CreateClassRequest>,
) -> impl IntoResponse {
    let class_service = state.class_service.as_ref();

    match class_service.create_class(&claims.sub, &payload).await {
        Ok(class) => (
            StatusCode::CREATED,
            Json(ApiResponse::success(class)),
        ).into_response(),
        Err(_) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<()>::error("Failed to create class")),
        ).into_response(),
    }
}

/// GET /api/classes/:class_id — returns a single class if the requester is a member.
pub async fn get_class(
    State(state): State<AppState>,
    Path(class_id): Path<String>,
    Extension(claims): Extension<Claims>,
) -> impl IntoResponse {
    let class_service = state.class_service.as_ref();

    let class = match class_service.get_class_by_id(&class_id).await {
        Ok(c) => c,
        Err(_) => {
            return (
                StatusCode::NOT_FOUND,
                Json(ApiResponse::<()>::error("Class not found")),
            ).into_response();
        }
    };

    let enrollment = class_service.get_user_enrollment(&claims.sub, &class_id).await;
    if enrollment.is_err() || enrollment.unwrap().is_none() {
        return (
            StatusCode::FORBIDDEN,
            Json(ApiResponse::<()>::error("Not a member of this class")),
        ).into_response();
    }

    (
        StatusCode::OK,
        Json(ApiResponse::success(class)),
    ).into_response()
}

/// GET /api/classes/code/:code — looks up a class by its join code (public, no auth).
pub async fn get_class_by_code(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> impl IntoResponse {
    let class_service = state.class_service.as_ref();

    match class_service.get_class_by_code(&code).await {
        Ok(Some(class)) => (
            StatusCode::OK,
            Json(ApiResponse::success(class)),
        ).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<()>::error("Class not found")),
        ).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<()>::error("Failed to get class")),
        ).into_response(),
    }
}

/// GET /api/classes — lists all classes the authenticated user belongs to.
pub async fn list_classes(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> impl IntoResponse {
    let class_service = state.class_service.as_ref();

    match class_service.list_user_classes(&claims.sub).await {
        Ok(classes) => (
            StatusCode::OK,
            Json(ApiResponse::success(classes)),
        ).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<()>::error("Failed to list classes")),
        ).into_response(),
    }
}

/// PUT /api/classes/:class_id — updates class details (teachers only).
pub async fn update_class(
    State(state): State<AppState>,
    Path(class_id): Path<String>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<CreateClassRequest>,
) -> impl IntoResponse {
    let class_service = state.class_service.as_ref();

    let enrollment = class_service.get_user_enrollment(&claims.sub, &class_id).await;
    match enrollment {
        Ok(Some(e)) => {
            if e.role != crate::models::enrollment::EnrollmentRole::Teacher {
                return (
                    StatusCode::FORBIDDEN,
                    Json(ApiResponse::<()>::error("Only teachers can update class")),
                ).into_response();
            }
        }
        _ => {
            return (
                StatusCode::FORBIDDEN,
                Json(ApiResponse::<()>::error("Not a member of this class")),
            ).into_response();
        }
    };

    match class_service.update_class(&class_id, &payload).await {
        Ok(class) => (
            StatusCode::OK,
            Json(ApiResponse::success(class)),
        ).into_response(),
        Err(_) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<()>::error("Failed to update class")),
        ).into_response(),
    }
}

/// DELETE /api/classes/:class_id — deletes a class (head teacher only).
pub async fn delete_class(
    State(state): State<AppState>,
    Path(class_id): Path<String>,
    Extension(claims): Extension<Claims>,
) -> impl IntoResponse {
    let class_service = state.class_service.as_ref();

    let class = match class_service.get_class_by_id(&class_id).await {
        Ok(c) => c,
        Err(_) => {
            return (
                StatusCode::NOT_FOUND,
                Json(ApiResponse::<()>::error("Class not found")),
            ).into_response();
        }
    };

    let enrollment = class_service.get_user_enrollment(&claims.sub, &class_id).await;
    match enrollment {
        Ok(Some(e)) => {
            if !e.is_head_teacher {
                return (
                    StatusCode::FORBIDDEN,
                    Json(ApiResponse::<()>::error("Only head teacher can delete class")),
                ).into_response();
            }
        }
        _ => {
            return (
                StatusCode::FORBIDDEN,
                Json(ApiResponse::<()>::error("Not a member of this class")),
            ).into_response();
        }
    };

    match class_service.delete_class(&class_id).await {
        Ok(()) => (
            StatusCode::OK,
            Json(ApiResponse::<String>::success("Class deleted".to_string())),
        ).into_response(),
        Err(_) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<()>::error("Failed to delete class")),
        ).into_response(),
    }
}

/// POST /api/classes/join — enrolls the authenticated user in a class via join code.
pub async fn join_class(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<JoinClassRequest>,
) -> impl IntoResponse {
    let class_service = state.class_service.as_ref();

    match class_service.join_class(&claims.sub, &payload).await {
        Ok(enrollment) => (
            StatusCode::OK,
            Json(ApiResponse::success(enrollment)),
        ).into_response(),
        Err(e) => {
            let message = e.to_string();
            let status = get_error_status(&message);
            (status, Json(ApiResponse::<()>::error(&message))).into_response()
        }
    }
}

/// POST /api/classes/:class_id/leave — removes the authenticated user from a class.
pub async fn leave_class(
    State(state): State<AppState>,
    Path(class_id): Path<String>,
    Extension(claims): Extension<Claims>,
) -> impl IntoResponse {
    let class_service = state.class_service.as_ref();

    match class_service.leave_class(&claims.sub, &class_id).await {
        Ok(()) => (
            StatusCode::OK,
            Json(ApiResponse::<String>::success("Left class successfully".to_string())),
        ).into_response(),
        Err(e) => {
            let message = e.to_string();
            let status = get_error_status(&message);
            (status, Json(ApiResponse::<()>::error(&message))).into_response()
        }
    }
}

/// GET /api/classes/:class_id/members — lists all teachers and students (members only).
pub async fn list_class_members(
    State(state): State<AppState>,
    Path(class_id): Path<String>,
    Extension(claims): Extension<Claims>,
) -> impl IntoResponse {
    let class_service = state.class_service.as_ref();

    let enrollment = class_service.get_user_enrollment(&claims.sub, &class_id).await;
    if enrollment.is_err() || enrollment.unwrap().is_none() {
        return (
            StatusCode::FORBIDDEN,
            Json(ApiResponse::<()>::error("Not a member of this class")),
        ).into_response();
    }

    match class_service.list_class_members(&class_id).await {
        Ok(members) => (
            StatusCode::OK,
            Json(ApiResponse::success(members)),
        ).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<()>::error("Failed to list members")),
        ).into_response(),
    }
}

/// POST /api/classes/:class_id/transfer-admin — transfers head-teacher role (head teacher only).
pub async fn transfer_head_teacher(
    State(state): State<AppState>,
    Path(class_id): Path<String>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<TransferAdminRequest>,
) -> impl IntoResponse {
    let class_service = state.class_service.as_ref();

    match class_service.transfer_head_teacher(&claims.sub, &payload.new_head_teacher_id, &class_id).await {
        Ok(()) => (
            StatusCode::OK,
            Json(ApiResponse::<String>::success("Admin role transferred".to_string())),
        ).into_response(),
        Err(e) => {
            let message = e.to_string();
            let status = get_error_status(&message);
            (status, Json(ApiResponse::<()>::error(&message))).into_response()
        }
    }
}
