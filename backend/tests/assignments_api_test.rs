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
    assignment_ids: Vec<String>,
    user_ids: Vec<String>,
    class_ids: Vec<String>,
}

impl TestCleanup {
    fn new() -> Self {
        Self {
            assignment_ids: Vec::new(),
            user_ids: Vec::new(),
            class_ids: Vec::new(),
        }
    }

    async fn cleanup(self) {
        for assignment_id in &self.assignment_ids {
            let _ = TEST_CLIENT
                .delete(&format!("http://localhost:3000/api/assignments/{}", assignment_id))
                .send()
                .await;
        }
        for user_id in &self.user_ids {
            let _ = delete_pb_user(user_id).await;
        }
        for class_id in &self.class_ids {
            let _ = delete_all_assignments_for_class(class_id).await;
            let _ = delete_class_pb(class_id).await;
        }
    }

    async fn start_fresh() {
        cleanup_all_test_assignments().await;
    }
}

async fn cleanup_all_test_assignments() {
    let client = reqwest::Client::new();
    let token = get_pb_token().await.unwrap_or_default();
    
    let response = client
        .get("http://localhost:8090/api/collections/assignments/records")
        .bearer_auth(&token)
        .send()
        .await;

    if let Ok(resp) = response {
        if let Ok(body) = resp.json::<Value>().await {
            if let Some(items) = body["items"].as_array() {
                for item in items {
                    if let Some(id) = item["id"].as_str() {
                        let _ = client
                            .delete(format!("http://localhost:8090/api/collections/assignments/records/{}", id))
                            .bearer_auth(&token)
                            .send()
                            .await;
                    }
                }
            }
        }
    }
}

async fn delete_all_assignments_for_class(class_id: &str) {
    let client = reqwest::Client::new();
    let token = get_pb_token().await.unwrap_or_default();
    
    let response = client
        .get("http://localhost:8090/api/collections/assignments/records")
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
                            .delete(format!("http://localhost:8090/api/collections/assignments/records/{}", id))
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
async fn test_create_assignment_as_teacher() {
    TestCleanup::start_fresh().await;
    let mut cleanup = TestCleanup::new();
    
    let email = unique_email("teacher");
    let password = TEST_PASSWORD;
    
    register_user(&email, "Test Teacher", password).await.unwrap();
    let token = login_user(&email, password).await.unwrap();
    
    let class_id = create_class(&token, "Math 201", "Mathematics").await.unwrap();
    let user_id = get_user_id(&email).await.unwrap();
    
    let response = TEST_CLIENT
        .post(&format!("{}/api/classes/{}/assignments", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", token))
        .json(&serde_json::json!({
            "title": "Math Homework 1",
            "description": "Complete exercises 1-10",
            "dueDate": "2025-06-01 23:59:59",
            "points": 50.0,
            "allowSubmission": true
        }))
        .send()
        .await
        .unwrap();
    
    assert_eq!(response.status(), 201, "Teacher should be able to create assignment");
    
    let body: Value = response.json().await.unwrap();
    assert_eq!(body["data"]["title"], "Math Homework 1");
    assert_eq!(body["data"]["points"].as_f64().unwrap(), 50.0);
    
    let assignment_id = body["data"]["id"].as_str().unwrap().to_string();
    cleanup.assignment_ids.push(assignment_id);
    cleanup.user_ids.push(user_id);
    cleanup.class_ids.push(class_id);
    
    cleanup.cleanup().await;
}

#[tokio::test]
async fn test_student_cannot_create_assignment() {
    TestCleanup::start_fresh().await;
    let mut cleanup = TestCleanup::new();
    
    let teacher_email = unique_email("teacher");
    let student_email = unique_email("student");
    let password = TEST_PASSWORD;
    
    register_user(&teacher_email, "Test Teacher", password).await.unwrap();
    register_user(&student_email, "Test Student", password).await.unwrap();
    
    let teacher_token = login_user(&teacher_email, password).await.unwrap();
    let student_token = login_user(&student_email, password).await.unwrap();
    
    let class_id = create_class(&teacher_token, "Science 201", "Science").await.unwrap();
    let student_user_id = get_user_id(&student_email).await.unwrap();
    
    let student_id = get_user_id(&student_email).await.unwrap();
    let teacher_id = get_user_id(&teacher_email).await.unwrap();
    
    let _ = enroll_student(&student_token, &student_id, &class_id).await;
    
    let response = TEST_CLIENT
        .post(&format!("{}/api/classes/{}/assignments", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", student_token))
        .json(&serde_json::json!({
            "title": "Student Assignment",
            "description": "Should fail"
        }))
        .send()
        .await
        .unwrap();
    
    assert_eq!(response.status(), 400, "Student should not be able to create assignment");
    
    cleanup.user_ids.push(student_user_id);
    cleanup.user_ids.push(teacher_id);
    cleanup.class_ids.push(class_id);
    
    cleanup.cleanup().await;
}

async fn enroll_student(token: &str, student_id: &str, class_id: &str) -> Result<(), String> {
    let client = reqwest::Client::new();
    let pb_token = get_pb_token().await?;
    
    let response = client
        .post("http://localhost:8090/api/collections/enrollments/records")
        .bearer_auth(&pb_token)
        .json(&serde_json::json!({
            "userID": student_id,
            "classID": class_id,
            "role": "student"
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !response.status().is_success() {
        return Err(format!("Failed to enroll student"));
    }

    Ok(())
}

#[tokio::test]
async fn test_list_assignments_for_class() {
    TestCleanup::start_fresh().await;
    let mut cleanup = TestCleanup::new();
    
    let email = unique_email("teacher");
    let password = TEST_PASSWORD;
    
    register_user(&email, "Test Teacher", password).await.unwrap();
    let token = login_user(&email, password).await.unwrap();
    
    let class_id = create_class(&token, "History 201", "History").await.unwrap();
    let user_id = get_user_id(&email).await.unwrap();
    
    for i in 1..=3 {
        let response = TEST_CLIENT
            .post(&format!("{}/api/classes/{}/assignments", BASE_URL, class_id))
            .header("Authorization", format!("Bearer {}", token))
            .json(&serde_json::json!({
                "title": format!("History Essay {}", i),
                "description": format!("Write essay {}", i)
            }))
            .send()
            .await
            .unwrap();
        
        let body: Value = response.json().await.unwrap();
        let assignment_id = body["data"]["id"].as_str().unwrap().to_string();
        cleanup.assignment_ids.push(assignment_id);
    }
    
    let list_response = TEST_CLIENT
        .get(&format!("{}/api/classes/{}/assignments", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .unwrap();
    
    assert_eq!(list_response.status(), 200, "Should be able to list assignments");
    
    let list_body: Value = list_response.json().await.unwrap();
    assert!(list_body["data"].as_array().unwrap().len() >= 3, "Should have at least 3 assignments");
    
    cleanup.user_ids.push(user_id);
    cleanup.class_ids.push(class_id);
    
    cleanup.cleanup().await;
}

#[tokio::test]
async fn test_update_assignment() {
    TestCleanup::start_fresh().await;
    let mut cleanup = TestCleanup::new();
    
    let email = unique_email("teacher");
    let password = TEST_PASSWORD;
    
    register_user(&email, "Test Teacher", password).await.unwrap();
    let token = login_user(&email, password).await.unwrap();
    
    let class_id = create_class(&token, "English 201", "English").await.unwrap();
    let user_id = get_user_id(&email).await.unwrap();
    
    let create_response = TEST_CLIENT
        .post(&format!("{}/api/classes/{}/assignments", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", token))
        .json(&serde_json::json!({
            "title": "Original Title",
            "description": "Original description"
        }))
        .send()
        .await
        .unwrap();
    
    let body: Value = create_response.json().await.unwrap();
    let assignment_id = body["data"]["id"].as_str().unwrap().to_string();
    
    let update_response = TEST_CLIENT
        .patch(&format!("{}/api/assignments/{}", BASE_URL, assignment_id))
        .header("Authorization", format!("Bearer {}", token))
        .json(&serde_json::json!({
            "title": "Updated Title",
            "points": 75.0
        }))
        .send()
        .await
        .unwrap();
    
    assert_eq!(update_response.status(), 200, "Should be able to update assignment");
    
    let update_body: Value = update_response.json().await.unwrap();
    assert_eq!(update_body["data"]["title"], "Updated Title");
    assert_eq!(update_body["data"]["points"].as_f64().unwrap(), 75.0);
    
    cleanup.assignment_ids.push(assignment_id);
    cleanup.user_ids.push(user_id);
    cleanup.class_ids.push(class_id);
    
    cleanup.cleanup().await;
}

#[tokio::test]
async fn test_delete_assignment() {
    TestCleanup::start_fresh().await;
    let mut cleanup = TestCleanup::new();
    
    let email = unique_email("teacher");
    let password = TEST_PASSWORD;
    
    register_user(&email, "Test Teacher", password).await.unwrap();
    let token = login_user(&email, password).await.unwrap();
    
    let class_id = create_class(&token, "Art 201", "Art").await.unwrap();
    let user_id = get_user_id(&email).await.unwrap();
    
    let create_response = TEST_CLIENT
        .post(&format!("{}/api/classes/{}/assignments", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", token))
        .json(&serde_json::json!({
            "title": "Art Project",
            "description": "Create a painting"
        }))
        .send()
        .await
        .unwrap();
    
    let body: Value = create_response.json().await.unwrap();
    let assignment_id = body["data"]["id"].as_str().unwrap().to_string();
    
    let delete_response = TEST_CLIENT
        .delete(&format!("{}/api/assignments/{}", BASE_URL, assignment_id))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .unwrap();
    
    assert_eq!(delete_response.status(), 200, "Should be able to delete assignment");
    
    cleanup.user_ids.push(user_id);
    cleanup.class_ids.push(class_id);
    
    cleanup.cleanup().await;
}

#[tokio::test]
async fn test_get_assignment() {
    TestCleanup::start_fresh().await;
    let mut cleanup = TestCleanup::new();
    
    let email = unique_email("teacher");
    let password = TEST_PASSWORD;
    
    register_user(&email, "Test Teacher", password).await.unwrap();
    let token = login_user(&email, password).await.unwrap();
    
    let class_id = create_class(&token, "Music 201", "Music").await.unwrap();
    let user_id = get_user_id(&email).await.unwrap();
    
    let create_response = TEST_CLIENT
        .post(&format!("{}/api/classes/{}/assignments", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", token))
        .json(&serde_json::json!({
            "title": "Music Theory Quiz",
            "description": "Answer all questions"
        }))
        .send()
        .await
        .unwrap();
    
    let body: Value = create_response.json().await.unwrap();
    let assignment_id = body["data"]["id"].as_str().unwrap().to_string();
    
    let get_response = TEST_CLIENT
        .get(&format!("{}/api/assignments/{}", BASE_URL, assignment_id))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .unwrap();
    
    assert_eq!(get_response.status(), 200, "Should be able to get assignment");
    
    let get_body: Value = get_response.json().await.unwrap();
    assert_eq!(get_body["data"]["title"], "Music Theory Quiz");
    
    cleanup.assignment_ids.push(assignment_id);
    cleanup.user_ids.push(user_id);
    cleanup.class_ids.push(class_id);
    
    cleanup.cleanup().await;
}
