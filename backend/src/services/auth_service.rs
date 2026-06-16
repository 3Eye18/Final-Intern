use std::sync::Arc;
use anyhow::Result;

use crate::repositories::users_repository::UsersRepository;
use crate::infra::jwt::jwt::{Claims, generate_token as jwt_generate, validate_token as jwt_validate};
use crate::models::users::User;

/// Business logic for authentication — register, login, profile CRUD, and JWT validation.
pub struct AuthService {
    users_repository: Arc<UsersRepository>,
}

impl AuthService {
    pub fn new(users_repository: Arc<UsersRepository>) -> Self {
        Self { users_repository }
    }

    /// Creates a new user in PocketBase, requests a verification email, and returns a JWT.
    pub async fn register(&self, email: &str, password: &str, name: &str) -> Result<(String, User)> {
        let data = serde_json::json!({
            "email": email,
            "password": password,
            "passwordConfirm": password,
            "name": name,
            "emailVisibility": true,
            "verified": false,
        });

        let user = self.users_repository.create(&data).await?;

        let _ = self.users_repository.request_verification(email).await;

        let token = jwt_generate(&user.id, &user.name, &user.email)?;
        tracing::debug!("Generated token for new user: {}", &user.id);

        Ok((token, user))
    }

    /// Authenticates via PocketBase, checks email verification, and returns a JWT.
    pub async fn login(&self, identity: &str, password: &str) -> Result<(String, User)> {
        let (_token, user) = self.users_repository.auth_with_password(identity, password).await?;

        if !user.verified {
            return Err(anyhow::anyhow!("Please verify your email before logging in"));
        }

        let token = jwt_generate(&user.id, &user.name, &user.email)?;
        tracing::debug!("Generated token for login: {}", &user.id);

        Ok((token, user))
    }

    /// Retrieves a user by their PocketBase record ID.
    pub async fn get_user_by_id(&self, id: &str) -> Result<User> {
        self.users_repository.get_by_id(id).await
    }

    /// Updates a user's profile fields (currently only name).
    pub async fn update_user(&self, id: &str, name: Option<&str>) -> Result<User> {
        let mut data = serde_json::Map::new();
        if let Some(n) = name {
            data.insert("name".to_string(), serde_json::json!(n));
        }

        self.users_repository.update(id, &serde_json::Value::Object(data)).await
    }

    /// Permanently deletes a user account.
    pub async fn delete_user(&self, id: &str) -> Result<()> {
        self.users_repository.delete(id).await
    }

    /// Parses and validates a JWT string, returning the embedded claims on success.
    pub fn validate_token(&self, token: &str) -> Result<Claims> {
        tracing::debug!("Validating token: {}", &token[..30.min(token.len())]);
        let claims = jwt_validate(token)?;
        tracing::debug!("Token validated successfully for user: {}", claims.sub);
        Ok(claims)
    }
}
