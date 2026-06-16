use std::sync::Arc;
use anyhow::Result;
use serde_json::Value;

use crate::infra::database::pocketbase::PocketbaseClient;
use crate::models::users::{PocketBaseAuthResponse, PocketBaseUserResponse, User};

/// Data access layer for the PocketBase `users` collection.
pub struct UsersRepository {
    client: Arc<PocketbaseClient>,
}

impl UsersRepository {
    pub fn new(client: Arc<PocketbaseClient>) -> Self {
        Self { client }
    }

    /// Creates a new user record in PocketBase.
    pub async fn create(&self, data: &Value) -> Result<User> {
        let response = self.client.create("users", &data.to_string()).await?;
        let pb_user: PocketBaseUserResponse = serde_json::from_str(&response)?;
        Ok(User::from(pb_user))
    }

    /// Fetches a single user by their record ID.
    pub async fn get_by_id(&self, id: &str) -> Result<User> {
        let response = self.client.view("users", id).await?;
        let pb_user: PocketBaseUserResponse = serde_json::from_str(&response)?;
        Ok(User::from(pb_user))
    }

    /// Updates a user record in PocketBase.
    pub async fn update(&self, id: &str, data: &Value) -> Result<User> {
        let response = self.client.update("users", id, data.clone()).await?;
        let pb_user: PocketBaseUserResponse = serde_json::from_str(&response)?;
        Ok(User::from(pb_user))
    }

    /// Deletes a user record from PocketBase.
    pub async fn delete(&self, id: &str) -> Result<()> {
        self.client.delete("users", id).await?;
        Ok(())
    }

    /// Authenticates a user via PocketBase's auth-with-password endpoint.
    pub async fn auth_with_password(&self, identity: &str, password: &str) -> Result<(String, User)> {
        let credentials = serde_json::json!({
            "identity": identity,
            "password": password
        });

        let response = self.client.auth_with_password("users", &credentials.to_string()).await?;
        let pb_response: PocketBaseAuthResponse = serde_json::from_str(&response)?;

        let token = pb_response.token;
        let user = User::from(pb_response.record);

        Ok((token, user))
    }

    /// Sends a verification email via PocketBase's request-verification endpoint.
    pub async fn request_verification(&self, email: &str) -> Result<()> {
        let _ = self.client.request_verification("users", email).await?;
        Ok(())
    }

    /// Lists users with optional filter, page, and per-page params.
    pub async fn list(&self, filter: Option<&str>, page: Option<i32>, per_page: Option<i32>) -> Result<Vec<User>> {
        let response = self.client.search("users", crate::infra::api::search_query::SearchQuery {
            page: None,
            per_page: None,
            sort: None,
            filter: filter.map(|s| s.to_string()),
            search: None,
            skip_total: None,
        }).await?;

        let parsed: Value = serde_json::from_str(&response)?;
        let items = parsed["items"].as_array().cloned().unwrap_or_default();

        let mut users = Vec::new();
        for item in items {
            if let Ok(pb_user) = serde_json::from_value::<PocketBaseUserResponse>(item) {
                users.push(User::from(pb_user));
            }
        }

        Ok(users)
    }
}
