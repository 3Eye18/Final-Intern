use anyhow;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use tracing::{error, info};

use crate::infra::api::search_query::SearchQuery;

pub struct PocketbaseClient {
  pocketbase_url: Arc<String>,
  pocketbase_token: Arc<String>,
  client: Client,
}

impl PocketbaseClient {
  pub async fn search(&self, collection: &str, params: SearchQuery) -> anyhow::Result<String> {
    let response = self
      .client
      .get(&format!(
        "{}/api/collections/{}/records",
        self.pocketbase_url, collection
      ))
      .bearer_auth(&self.pocketbase_token)
      .query(&params)
      .header("Accept", "application/json")
      .send()
      .await?;

    let status = response.status();
    let body = response.text().await?;
    if !status.is_success() {
      return Err(anyhow::anyhow!("HTTP {}: {}", status, body));
    }
    Ok(body)
  }

  pub async fn search_with_expand(
    &self,
    collection: &str,
    expand: &str,
    params: SearchQuery,
  ) -> anyhow::Result<String> {
    let mut query_params = std::collections::HashMap::new();
    query_params.insert("expand".to_string(), expand.to_string());
    if let Some(filter) = params.filter {
      query_params.insert("filter".to_string(), filter);
    }
    if let Some(sort) = params.sort {
      query_params.insert("sort".to_string(), sort);
    }
    if let Some(page) = params.page {
      query_params.insert("page".to_string(), page.to_string());
    }
    if let Some(per_page) = params.per_page {
      query_params.insert("perPage".to_string(), per_page.to_string());
    }
    if let Some(search) = params.search {
      query_params.insert("search".to_string(), search);
    }

    let response = self
      .client
      .get(&format!(
        "{}/api/collections/{}/records",
        self.pocketbase_url, collection
      ))
      .bearer_auth(&self.pocketbase_token)
      .query(&query_params)
      .header("Accept", "application/json")
      .send()
      .await?;

    let status = response.status();
    let body = response.text().await?;
    if !status.is_success() {
      return Err(anyhow::anyhow!("HTTP {}: {}", status, body));
    }
    Ok(body)
  }

  pub async fn get_with_expand(
    &self,
    collection: &str,
    id: &str,
    expand_field: &str,
  ) -> anyhow::Result<String> {
    let response = self
      .client
      .get(&format!(
        "{}/api/collections/{}/records/{}",
        self.pocketbase_url, collection, id
      ))
      .bearer_auth(&self.pocketbase_token)
      .query(&[("expand", expand_field)])
      .header("Accept", "application/json")
      .send()
      .await?;

    let status = response.status();
    let body = response.text().await?;
    if !status.is_success() {
      return Err(anyhow::anyhow!("HTTP {}: {}", status, body));
    }
    Ok(body)
  }

  pub async fn view(&self, collection: &str, id: &str) -> anyhow::Result<String> {
    let response = self
      .client
      .get(&format!(
        "{}/api/collections/{}/records/{}",
        self.pocketbase_url, collection, id
      ))
      .bearer_auth(&self.pocketbase_token)
      .header("Accept", "application/json")
      .send()
      .await?;

    let status = response.status();
    let body = response.text().await?;
    if !status.is_success() {
      return Err(anyhow::anyhow!("HTTP {}: {}", status, body));
    }
    Ok(body)
  }

  pub async fn create(&self, collection: &str, data: &str) -> anyhow::Result<String> {
    let url = format!(
      "{}/api/collections/{}/records",
      self.pocketbase_url, collection
    );

    let data_value: serde_json::Value = serde_json::from_str(data)?;

    let response = self
      .client
      .post(&url)
      .bearer_auth(&self.pocketbase_token)
      .header("Accept", "application/json")
      .header("Content-Type", "application/json")
      .json(&data_value)
      .send()
      .await?;

    let status = response.status();
    let body = response.text().await?;

    if !status.is_success() {
      return Err(anyhow::anyhow!("HTTP {}: {}", status, body));
    }

    Ok(body)
  }

  pub async fn update(
    &self,
    collection: &str,
    id: &str,
    data: Value,
  ) -> anyhow::Result<String> {
    let response = self
      .client
      .patch(&format!(
        "{}/api/collections/{}/records/{}",
        self.pocketbase_url, collection, id
      ))
      .bearer_auth(&self.pocketbase_token)
      .header("Accept", "application/json")
      .json(&data)
      .send()
      .await?;

    let status = response.status();
    let body = response.text().await?;
    if !status.is_success() {
      return Err(anyhow::anyhow!("HTTP {}: {}", status, body));
    }
    Ok(body)
  }

  pub async fn delete(&self, collection: &str, id: &str) -> anyhow::Result<String> {
    let response = self
      .client
      .delete(&format!(
        "{}/api/collections/{}/records/{}",
        self.pocketbase_url, collection, id
      ))
      .bearer_auth(&self.pocketbase_token)
      .header("Accept", "application/json")
      .send()
      .await?;

    let status = response.status();
    let body = response.text().await?;
    if !status.is_success() {
      return Err(anyhow::anyhow!("HTTP {}: {}", status, body));
    }
    Ok(body)
  }

  pub async fn auth_with_password(
    &self,
    collection: &str,
    credentials: &str,
  ) -> anyhow::Result<String> {
    let url = format!(
      "{}/api/collections/{}/auth-with-password",
      self.pocketbase_url, collection
    );

    let credentials_value: serde_json::Value = serde_json::from_str(credentials)?;

    let response = self
      .client
      .post(&url)
      .header("Accept", "application/json")
      .header("Content-Type", "application/json")
      .json(&credentials_value)
      .send()
      .await?;

    let status = response.status();
    let body = response.text().await?;

    if !status.is_success() {
      return Err(anyhow::anyhow!("HTTP {}: {}", status, body));
    }

    Ok(body)
  }

  pub async fn request_verification(
    &self,
    collection: &str,
    email: &str,
  ) -> anyhow::Result<String> {
    let url = format!(
      "{}/api/collections/{}/request-verification",
      self.pocketbase_url, collection
    );

    let credentials_value = serde_json::json!({ "email": email });

    let response = self
      .client
      .post(&url)
      .header("Accept", "application/json")
      .header("Content-Type", "application/json")
      .json(&credentials_value)
      .send()
      .await?;

    let status = response.status();
    let body = response.text().await?;

    if !status.is_success() {
      return Err(anyhow::anyhow!("HTTP {}: {}", status, body));
    }

    Ok(body)
  }
}

#[derive(Serialize, Deserialize, Debug)]
struct PocketbaseLoginRequest {
  identity: String,
  password: String,
}

pub async fn create_pocketbase_connection(
  host_url: String,
  auth_url: String,
  identity: String,
  password: String,
) -> anyhow::Result<PocketbaseClient> {
  let client = Client::builder()
    .pool_max_idle_per_host(10)
    .timeout(std::time::Duration::from_secs(30))
    .connect_timeout(std::time::Duration::from_secs(10))
    .build()?;

  let login_request = PocketbaseLoginRequest {
    identity,
    password,
  };

  let response = client
    .post(&auth_url)
    .header("Accept", "application/json")
    .json(&login_request)
    .send()
    .await
    .map_err(|err| {
      error!("Pocketbase login error: {:?}", err);
      err
    })?;

  let login_response: Value = response.json().await?;
  let token = login_response
    .get("token")
    .and_then(|val| val.as_str())
    .ok_or_else(|| anyhow::anyhow!("Fatal: Cannot get Pocketbase token from response"))?
    .to_string();

  info!("✅ Successfully created Pocketbase connection!");

  Ok(PocketbaseClient {
    pocketbase_url: Arc::new(host_url),
    pocketbase_token: Arc::new(token),
    client,
  })
}
