use serde::{Deserialize, Serialize};

/// A user record returned by the API after PocketBase fields are flattened.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub email: String,
    pub name: String,
    pub avatar: Option<String>,
    pub verified: bool,
    pub created: String,
    pub updated: String,
}

/// Payload for POST /api/auth/register.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub password_confirm: String,
    pub name: String,
}

/// Payload for POST /api/auth/login.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub identity: String,
    pub password: String,
}

/// Response body returned after successful register or login.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: User,
}

/// Payload for PUT /api/auth/me.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateUserRequest {
    pub name: Option<String>,
    pub avatar: Option<String>,
}

/// Raw PocketBase user record as returned by the API (snake_case fields).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PocketBaseUserResponse {
    pub id: String,
    pub email: String,
    pub name: String,
    pub avatar: Option<String>,
    pub email_visibility: Option<bool>,
    pub verified: Option<bool>,
    pub created: String,
    pub updated: String,
}

/// Raw PocketBase auth response containing both the record and JWT token.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PocketBaseAuthResponse {
    #[serde(rename = "record")]
    pub record: PocketBaseUserResponse,
    pub token: String,
}

/// Converts the raw PocketBase response into our cleaner User struct.
impl From<PocketBaseUserResponse> for User {
    fn from(resp: PocketBaseUserResponse) -> Self {
        User {
            id: resp.id,
            email: resp.email,
            name: resp.name,
            avatar: resp.avatar,
            verified: resp.verified.unwrap_or(false),
            created: resp.created,
            updated: resp.updated,
        }
    }
}
