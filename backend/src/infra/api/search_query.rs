use serde::{Deserialize, Serialize};

/// Query parameters for PocketBase record search/list, serialized as camelCase.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchQuery {
  pub page: Option<i32>,
  pub per_page: Option<i32>,
  pub sort: Option<String>,
  pub filter: Option<String>,
  pub search: Option<String>,
  pub skip_total: Option<bool>,
}
