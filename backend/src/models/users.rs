use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub password_confirm: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub identity: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: User,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateUserRequest {
    pub name: Option<String>,
    pub avatar: Option<String>,
}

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PocketBaseAuthResponse {
    #[serde(rename = "record")]
    pub record: PocketBaseUserResponse,
    pub token: String,
}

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
