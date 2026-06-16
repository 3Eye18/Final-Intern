use std::{env, sync::Arc};
use anyhow::Result;

use crate::infra::database::pocketbase::{PocketbaseClient, create_pocketbase_connection};
use crate::repositories::{
    users_repository::UsersRepository,
    classes_repository::ClassesRepository,
    enrollments_repository::EnrollmentsRepository,
};
use crate::services::auth_service::AuthService;
use crate::services::class_service::ClassService;

/// Shared application state injected into every handler via Axum's `State` extractor.
/// Holds Arc-wrapped repositories, services, and the PocketBase client.
#[derive(Clone)]
pub struct AppState {
    pub pocketbase_client: Arc<PocketbaseClient>,
    pub users_repository: Arc<UsersRepository>,
    pub classes_repository: Arc<ClassesRepository>,
    pub enrollments_repository: Arc<EnrollmentsRepository>,
    pub auth_service: Arc<AuthService>,
    pub class_service: Arc<ClassService>,
}

/// Reads env vars, creates a PocketBase admin connection, and wires up all
/// repositories and services into a single AppState.
pub async fn create_app_state() -> Result<AppState> {
    let pocketbase_url = env::var("POCKETBASE_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8090".to_string());
    let pocketbase_auth_url = env::var("POCKETBASE_AUTH_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8090/api/admins/auth-with-password".to_string());
    let pocketbase_admin_email = env::var("PB_ADMIN_EMAIL")
        .unwrap_or_else(|_| "admin@example.com".to_string());
    let pocketbase_admin_password = env::var("PB_ADMIN_PASSWORD")
        .unwrap_or_else(|_| "admin12345678".to_string());

    let pocketbase_client = create_pocketbase_connection(
        pocketbase_url,
        pocketbase_auth_url,
        pocketbase_admin_email,
        pocketbase_admin_password,
    )
    .await
    .map_err(|err| anyhow::anyhow!("Cannot create Pocketbase client: {:?}", err))?;

    let pocketbase = Arc::new(pocketbase_client);

    tracing::info!("PocketBase connection established successfully");

    Ok(AppState {
        users_repository: Arc::new(UsersRepository::new(pocketbase.clone())),
        classes_repository: Arc::new(ClassesRepository::new(pocketbase.clone())),
        enrollments_repository: Arc::new(EnrollmentsRepository::new(pocketbase.clone())),
        auth_service: Arc::new(AuthService::new(Arc::new(UsersRepository::new(pocketbase.clone())))),
        class_service: Arc::new(ClassService::new(
            Arc::new(ClassesRepository::new(pocketbase.clone())),
            Arc::new(EnrollmentsRepository::new(pocketbase.clone())),
        )),
        pocketbase_client: pocketbase,
    })
}
