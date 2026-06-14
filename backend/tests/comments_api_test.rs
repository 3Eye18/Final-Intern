use reqwest::Client;
use serde_json::Value;
use once_cell::sync::Lazy;

static TEST_CLIENT: Lazy<Client> = Lazy::new(|| {
    Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .unwrap()
});

const BASE_URL: &str = "http://localhost:3000";
const TEST_PASSWORD: &str = "TestPassword123!";

fn unique_email(prefix: &str) -> String {
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{}_{}@test.com", prefix, timestamp)
}

struct TestCleanup {
    comment_ids: Vec<String>,
    announcement_ids: Vec<String>,
    user_ids: Vec<String>,
    class_ids: Vec<String>,
}

impl TestCleanup {
    fn new() -> Self {
        Self {
            comment_ids: Vec::new(),
            announcement_ids: Vec::new(),
            user_ids: Vec::new(),
            class_ids: Vec::new(),
        }
    }

    async fn cleanup(self) {
        for comment_id in &self.comment_ids {
            let _ = TEST_CLIENT
                .delete(&format!("http://localhost:3000/api/comments/{}", comment_id))
                .send()
                .await;
        }
        for user_id in &self.user_ids {
            let _ = delete_pb_user(user_id).await;
        }
        for class_id in &self.class_ids {
            let _ = delete_all_announcements_for_class(class_id).await;
            let _ = delete_class_pb(class_id).await;
        }
    }
}

async fn cleanup_all_test_comments() {
    let client = reqwest::Client::new();
    let token = get_pb_token().await.unwrap_or_default();
    
    let response = client
        .get("http://localhost:8090/api/collections/comments/records")
        .bearer_auth(&token)
        .send()
        .await;

    if let Ok(resp) = response {
        if let Ok(body) = resp.json::<Value>().await {
            if let Some(items) = body["items"].as_array() {
                for item in items {
                    if let Some(id) = item["id"].as_str() {
                        let _ = client
                            .delete(format!("http://localhost:8090/api/collections/comments/records/{}", id))
                            .bearer_auth(&token)
                            .send()
                            .await;
                    }
                }
            }
        }
    }
}

async fn delete_all_announcements_for_class(class_id: &str) {
    let client = reqwest::Client::new();
    let token = get_pb_token().await.unwrap_or_default();
    
    let response = client
        .get("http://localhost:8090/api/collections/announcements/records")
        .query(&[("filter", &format!("classID = \"{}\"", class_id))])
        .bearer_auth(&token)
        .send()
        .await;

    if let Ok(resp) = response {
        if let Ok(body) = resp.json::<Value>().await {
            if let Some(items) = body["items"].as_array() {
                for item in items {
                    if let Some(id) = item["id"].as_str() {
                        let _ = client
                            .delete(format!("http://localhost:8090/api/collections/announcements/records/{}", id))
                            .bearer_auth(&token)
                            .send()
                            .await;
                    }
                }
            }
        }
    }
}

async fn delete_class_pb(class_id: &str) {
    let client = reqwest::Client::new();
    let token = get_pb_token().await.unwrap_or_default();
    let _ = client
        .delete(format!("http://localhost:8090/api/collections/classes/records/{}", class_id))
        .bearer_auth(&token)
        .send()
        .await;
}

async fn register_user(email: &str, name: &str, password: &str) -> Result<(), String> {
    let response = TEST_CLIENT
        .post(&format!("{}/api/auth/register", BASE_URL))
        .json(&serde_json::json!({
            "email": email,
            "name": name,
            "password": password,
            "password_confirm": password
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if response.status() == 400 {
        return Ok(());
    }

    if !response.status().is_success() {
        return Err(format!("Register failed: {}", response.status()));
    }

    Ok(())
}

async fn login_user(email: &str, password: &str) -> Result<String, String> {
    let response = TEST_CLIENT
        .post(&format!("{}/api/auth/login", BASE_URL))
        .json(&serde_json::json!({
            "identity": email,
            "password": password
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !response.status().is_success() {
        return Err(format!("Login failed: {}", response.status()));
    }

    let body: Value = response.json().await.map_err(|e| e.to_string())?;
    body["data"]["token"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "No token in response".to_string())
}

async fn create_class(token: &str, name: &str, subject: &str) -> Result<String, String> {
    let response = TEST_CLIENT
        .post(&format!("{}/api/classes", BASE_URL))
        .header("Authorization", format!("Bearer {}", token))
        .json(&serde_json::json!({
            "name": name,
            "subject": subject,
            "description": "Test class"
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !response.status().is_success() {
        return Err(format!("Create class failed"));
    }

    let body: Value = response.json().await.map_err(|e| e.to_string())?;
    body["data"]["id"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "No id in response".to_string())
}

async fn create_announcement(token: &str, class_id: &str, title: &str, content: &str) -> Result<String, String> {
    let response = TEST_CLIENT
        .post(&format!("{}/api/classes/{}/announcements", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", token))
        .json(&serde_json::json!({
            "title": title,
            "content": content
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !response.status().is_success() {
        return Err(format!("Create announcement failed"));
    }

    let body: Value = response.json().await.map_err(|e| e.to_string())?;
    body["data"]["id"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "No id in response".to_string())
}

async fn get_user_id(email: &str) -> Result<String, String> {
    let client = reqwest::Client::new();
    
    let response = client
        .get("http://localhost:8090/api/collections/users/records")
        .query(&[("filter", &format!("email = \"{}\"", email))])
        .bearer_auth(get_pb_token().await?)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let body: Value = response.json().await.map_err(|e| e.to_string())?;
    body["items"]
        .as_array()
        .and_then(|arr| arr.first())
        .and_then(|item| item["id"].as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| "User not found".to_string())
}

async fn get_pb_token() -> Result<String, String> {
    let client = reqwest::Client::new();
    
    let response = client
        .post("http://localhost:8090/api/collections/_superusers/auth-with-password")
        .json(&serde_json::json!({
            "identity": "ngvu182002@gmail.com",
            "password": "ThirdEye18!"
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let body: Value = response.json().await.map_err(|e| e.to_string())?;
    body["token"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "No admin token".to_string())
}

async fn delete_pb_user(user_id: &str) -> Result<(), String> {
    let client = reqwest::Client::new();
    
    client
        .delete(format!("http://localhost:8090/api/collections/users/records/{}", user_id))
        .bearer_auth(get_pb_token().await?)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tokio::test]
async fn test_create_comment_on_announcement() {
    TestCleanup::start_fresh().await;
    let mut cleanup = TestCleanup::new();
    
    let email = unique_email("teacher");
    let password = TEST_PASSWORD;
    
    register_user(&email, "Test Teacher", password).await.unwrap();
    let token = login_user(&email, password).await.unwrap();
    
    let class_id = create_class(&token, "English 101", "English").await.unwrap();
    let user_id = get_user_id(&email).await.unwrap();
    let announcement_id = create_announcement(&token, &class_id, "Test Announcement", "Test content").await.unwrap();
    
    let response = TEST_CLIENT
        .post(&format!("{}/api/comments", BASE_URL))
        .header("Authorization", format!("Bearer {}", token))
        .json(&serde_json::json!({
            "parentType": "announcement",
            "parentID": announcement_id,
            "content": "This is a test comment"
        }))
        .send()
        .await
        .unwrap();
    
    assert_eq!(response.status(), 201, "Should be able to create comment");
    
    let body: Value = response.json().await.unwrap();
    assert_eq!(body["data"]["content"], "This is a test comment");
    
    let comment_id = body["data"]["id"].as_str().unwrap().to_string();
    cleanup.comment_ids.push(comment_id);
    cleanup.announcement_ids.push(announcement_id);
    cleanup.user_ids.push(user_id);
    cleanup.class_ids.push(class_id);
    
    cleanup.cleanup().await;
}

#[tokio::test]
async fn test_list_comments_for_announcement() {
    TestCleanup::start_fresh().await;
    let mut cleanup = TestCleanup::new();
    
    let email = unique_email("teacher");
    let password = TEST_PASSWORD;
    
    register_user(&email, "Test Teacher", password).await.unwrap();
    let token = login_user(&email, password).await.unwrap();
    
    let class_id = create_class(&token, "Physics 101", "Physics").await.unwrap();
    let user_id = get_user_id(&email).await.unwrap();
    let announcement_id = create_announcement(&token, &class_id, "Physics News", "Test content").await.unwrap();
    
    for i in 1..=3 {
        let response = TEST_CLIENT
            .post(&format!("{}/api/comments", BASE_URL))
            .header("Authorization", format!("Bearer {}", token))
            .json(&serde_json::json!({
                "parentType": "announcement",
                "parentID": announcement_id,
                "content": format!("Comment {}", i)
            }))
            .send()
            .await
            .unwrap();
        
        let body: Value = response.json().await.unwrap();
        let comment_id = body["data"]["id"].as_str().unwrap().to_string();
        cleanup.comment_ids.push(comment_id);
    }
    
    let list_response = TEST_CLIENT
        .get(&format!("{}/api/comments", BASE_URL))
        .query(&[
            ("parentType", "announcement"),
            ("parentID", &announcement_id)
        ])
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .unwrap();
    
    assert_eq!(list_response.status(), 200, "Should be able to list comments");
    
    let list_body: Value = list_response.json().await.unwrap();
    assert!(list_body["data"].as_array().unwrap().len() >= 3, "Should have at least 3 comments");
    
    cleanup.announcement_ids.push(announcement_id);
    cleanup.user_ids.push(user_id);
    cleanup.class_ids.push(class_id);
    
    cleanup.cleanup().await;
}

#[tokio::test]
async fn test_update_comment() {
    TestCleanup::start_fresh().await;
    let mut cleanup = TestCleanup::new();
    
    let email = unique_email("teacher");
    let password = TEST_PASSWORD;
    
    register_user(&email, "Test Teacher", password).await.unwrap();
    let token = login_user(&email, password).await.unwrap();
    
    let class_id = create_class(&token, "Biology 101", "Biology").await.unwrap();
    let user_id = get_user_id(&email).await.unwrap();
    let announcement_id = create_announcement(&token, &class_id, "Bio News", "Test content").await.unwrap();
    
    let create_response = TEST_CLIENT
        .post(&format!("{}/api/comments", BASE_URL))
        .header("Authorization", format!("Bearer {}", token))
        .json(&serde_json::json!({
            "parentType": "announcement",
            "parentID": announcement_id,
            "content": "Original comment"
        }))
        .send()
        .await
        .unwrap();
    
    let body: Value = create_response.json().await.unwrap();
    let comment_id = body["data"]["id"].as_str().unwrap().to_string();
    cleanup.comment_ids.push(comment_id.clone());
    
    let update_response = TEST_CLIENT
        .patch(&format!("{}/api/comments/{}", BASE_URL, comment_id))
        .header("Authorization", format!("Bearer {}", token))
        .json(&serde_json::json!({
            "content": "Updated comment"
        }))
        .send()
        .await
        .unwrap();
    
    assert_eq!(update_response.status(), 200, "Should be able to update comment");
    
    let update_body: Value = update_response.json().await.unwrap();
    assert_eq!(update_body["data"]["content"], "Updated comment");
    
    cleanup.announcement_ids.push(announcement_id);
    cleanup.user_ids.push(user_id);
    cleanup.class_ids.push(class_id);
    
    cleanup.cleanup().await;
}

#[tokio::test]
async fn test_delete_comment() {
    TestCleanup::start_fresh().await;
    let mut cleanup = TestCleanup::new();
    
    let email = unique_email("teacher");
    let password = TEST_PASSWORD;
    
    register_user(&email, "Test Teacher", password).await.unwrap();
    let token = login_user(&email, password).await.unwrap();
    
    let class_id = create_class(&token, "Chemistry 101", "Chemistry").await.unwrap();
    let user_id = get_user_id(&email).await.unwrap();
    let announcement_id = create_announcement(&token, &class_id, "Chem News", "Test content").await.unwrap();
    
    let create_response = TEST_CLIENT
        .post(&format!("{}/api/comments", BASE_URL))
        .header("Authorization", format!("Bearer {}", token))
        .json(&serde_json::json!({
            "parentType": "announcement",
            "parentID": announcement_id,
            "content": "Comment to delete"
        }))
        .send()
        .await
        .unwrap();
    
    let body: Value = create_response.json().await.unwrap();
    let comment_id = body["data"]["id"].as_str().unwrap().to_string();
    
    let delete_response = TEST_CLIENT
        .delete(&format!("{}/api/comments/{}", BASE_URL, comment_id))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .unwrap();
    
    assert_eq!(delete_response.status(), 200, "Should be able to delete comment");
    
    cleanup.announcement_ids.push(announcement_id);
    cleanup.user_ids.push(user_id);
    cleanup.class_ids.push(class_id);
    
    cleanup.cleanup().await;
}

impl TestCleanup {
    async fn start_fresh() {
        cleanup_all_test_comments().await;
    }
}
