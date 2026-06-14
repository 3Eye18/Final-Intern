use std::sync::Arc;
use anyhow::Result;
use serde_json::Value;

use crate::infra::database::pocketbase::PocketbaseClient;
use crate::models::enrollment::{Enrollment, PocketBaseEnrollmentResponse};
use crate::models::users::User;

pub struct EnrollmentsRepository {
    client: Arc<PocketbaseClient>,
}

impl EnrollmentsRepository {
    pub fn new(client: Arc<PocketbaseClient>) -> Self {
        Self { client }
    }

    pub async fn create(&self, data: &Value) -> Result<Enrollment> {
        let response = self.client.create("enrollments", &data.to_string()).await?;
        let pb_enrollment: PocketBaseEnrollmentResponse = serde_json::from_str(&response)?;
        Ok(Self::pb_to_enrollment(pb_enrollment))
    }

    pub async fn get_by_id(&self, id: &str) -> Result<Enrollment> {
        let response = self.client.view("enrollments", id).await?;
        let pb_enrollment: PocketBaseEnrollmentResponse = serde_json::from_str(&response)?;
        Ok(Self::pb_to_enrollment(pb_enrollment))
    }

    pub async fn update(&self, id: &str, data: &Value) -> Result<Enrollment> {
        let response = self.client.update("enrollments", id, data.clone()).await?;
        let pb_enrollment: PocketBaseEnrollmentResponse = serde_json::from_str(&response)?;
        Ok(Self::pb_to_enrollment(pb_enrollment))
    }

    pub async fn delete(&self, id: &str) -> Result<()> {
        self.client.delete("enrollments", id).await?;
        Ok(())
    }

    pub async fn get_by_user_and_class(&self, user_id: &str, class_id: &str) -> Result<Option<Enrollment>> {
        let filter = format!(r#"userID = "{}" && classID = "{}""#, user_id, class_id);
        let response = self.client.search("enrollments", crate::infra::api::search_query::SearchQuery {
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
                let pb_enrollment: PocketBaseEnrollmentResponse = serde_json::from_value(item.clone())?;
                return Ok(Some(Self::pb_to_enrollment(pb_enrollment)));
            }
        }
        
        Ok(None)
    }

    pub async fn list_by_class(&self, class_id: &str) -> Result<Vec<Enrollment>> {
        let filter = format!(r#"classID = "{}""#, class_id);
        self.list_with_filter(&filter).await
    }

    pub async fn list_by_user(&self, user_id: &str) -> Result<Vec<Enrollment>> {
        let filter = format!(r#"userID = "{}""#, user_id);
        self.list_with_filter(&filter).await
    }

    async fn list_with_filter(&self, filter: &str) -> Result<Vec<Enrollment>> {
        let response = self.client.search("enrollments", crate::infra::api::search_query::SearchQuery {
            page: None,
            per_page: None,
            sort: None,
            filter: Some(filter.to_string()),
            search: None,
            skip_total: None,
        }).await?;

        let parsed: Value = serde_json::from_str(&response)?;
        let items = parsed["items"].as_array().cloned().unwrap_or_default();
        
        let mut enrollments = Vec::new();
        for item in items {
            if let Ok(pb_enrollment) = serde_json::from_value::<PocketBaseEnrollmentResponse>(item) {
                enrollments.push(Self::pb_to_enrollment(pb_enrollment));
            }
        }
        
        Ok(enrollments)
    }

    pub async fn get_user_by_id(&self, user_id: &str) -> Result<User> {
        let response = self.client.view("users", user_id).await?;
        let pb_user: crate::models::users::PocketBaseUserResponse = serde_json::from_str(&response)?;
        Ok(User::from(pb_user))
    }

    fn pb_to_enrollment(pb: PocketBaseEnrollmentResponse) -> Enrollment {
        Enrollment {
            id: pb.id,
            user: pb.user,
            class: pb.class,
            role: if pb.role == "teacher" {
                crate::models::enrollment::EnrollmentRole::Teacher
            } else {
                crate::models::enrollment::EnrollmentRole::Student
            },
            is_head_teacher: pb.is_head_teacher.unwrap_or(false),
            created: pb.created,
            updated: pb.updated,
        }
    }
}
