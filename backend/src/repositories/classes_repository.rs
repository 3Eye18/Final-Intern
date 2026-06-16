use std::sync::Arc;
use anyhow::Result;
use serde_json::Value;
use rand::Rng;

use crate::infra::database::pocketbase::PocketbaseClient;
use crate::models::class::{Class, PocketBaseClassResponse};

/// Data access layer for the PocketBase `classes` collection.
pub struct ClassesRepository {
    client: Arc<PocketbaseClient>,
}

impl ClassesRepository {
    pub fn new(client: Arc<PocketbaseClient>) -> Self {
        Self { client }
    }

    /// Generates a random 8-character alphanumeric class code (uppercase + digits).
    fn generate_class_code() -> String {
        let chars: Vec<char> = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789".chars().collect();
        let mut rng = rand::thread_rng();
        (0..8)
            .map(|_| chars[rng.gen_range(0..chars.len())])
            .collect()
    }

    /// Creates a class record in PocketBase with an auto-generated class code.
    pub async fn create(&self, _teacher_id: &str, data: &Value) -> Result<Class> {
        let mut class_data = data.clone();
        if let Some(obj) = class_data.as_object_mut() {
            obj.insert("classCode".to_string(), serde_json::json!(Self::generate_class_code()));
        }

        let response = self.client.create("classes", &class_data.to_string()).await?;
        let pb_class: PocketBaseClassResponse = serde_json::from_str(&response)?;
        Ok(Self::pb_to_class(pb_class))
    }

    /// Fetches a single class by its record ID.
    pub async fn get_by_id(&self, id: &str) -> Result<Class> {
        let response = self.client.view("classes", id).await?;
        let pb_class: PocketBaseClassResponse = serde_json::from_str(&response)?;
        Ok(Self::pb_to_class(pb_class))
    }

    /// Updates a class record in PocketBase.
    pub async fn update(&self, id: &str, data: &Value) -> Result<Class> {
        let response = self.client.update("classes", id, data.clone()).await?;
        let pb_class: PocketBaseClassResponse = serde_json::from_str(&response)?;
        Ok(Self::pb_to_class(pb_class))
    }

    /// Deletes a class record from PocketBase.
    pub async fn delete(&self, id: &str) -> Result<()> {
        self.client.delete("classes", id).await?;
        Ok(())
    }

    /// Looks up a class by its unique join code (e.g. "ABC12345").
    pub async fn get_by_class_code(&self, code: &str) -> Result<Option<Class>> {
        let filter = format!(r#"classCode = "{}""#, code);
        let response = self.client.search("classes", crate::infra::api::search_query::SearchQuery {
            page: Some(1),
            per_page: Some(1),
            sort: None,
            filter: Some(filter),
            search: None,
            skip_total: None,
        }).await?;

        let parsed: Value = serde_json::from_str(&response)?;
        let items = parsed["items"].as_array();

        if let Some(items) = items {
            if let Some(item) = items.first() {
                let pb_class: PocketBaseClassResponse = serde_json::from_value(item.clone())?;
                return Ok(Some(Self::pb_to_class(pb_class)));
            }
        }

        Ok(None)
    }

    /// Lists classes with an optional filter.
    pub async fn list(&self, filter: Option<&str>) -> Result<Vec<Class>> {
        let response = self.client.search("classes", crate::infra::api::search_query::SearchQuery {
            page: None,
            per_page: None,
            sort: None,
            filter: filter.map(|s| s.to_string()),
            search: None,
            skip_total: None,
        }).await?;

        let parsed: Value = serde_json::from_str(&response)?;
        let items = parsed["items"].as_array().cloned().unwrap_or_default();

        let mut classes = Vec::new();
        for item in items {
            if let Ok(pb_class) = serde_json::from_value::<PocketBaseClassResponse>(item) {
                classes.push(Self::pb_to_class(pb_class));
            }
        }

        Ok(classes)
    }

    /// Converts a raw PocketBase class response into our domain Class struct.
    fn pb_to_class(pb: PocketBaseClassResponse) -> Class {
        Class {
            id: pb.id,
            name: pb.name,
            description: pb.description,
            class_code: pb.class_code,
            cover_image: pb.cover_image,
            allow_student_posts: pb.allow_student_posts,
            created: pb.created,
            updated: pb.updated,
        }
    }
}
