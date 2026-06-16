use serde::Serialize;

/// Generic API response wrapper used by all endpoints.
/// Contains a `success` flag, optional `data`, and optional `message`.
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: Option<String>,
}

impl<T> ApiResponse<T> {
    /// Creates a successful response with the given data.
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            message: None,
        }
    }

    /// Creates an error response with a message (no data).
    pub fn error(message: &str) -> ApiResponse<()> {
        ApiResponse {
            success: false,
            data: None,
            message: Some(message.to_string()),
        }
    }
}

impl ApiResponse<()> {
    /// Creates a successful response with no data payload.
    pub fn success_null() -> ApiResponse<()> {
        ApiResponse {
            success: true,
            data: None,
            message: None,
        }
    }
}
