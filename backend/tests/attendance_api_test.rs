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
    attendance_ids: Vec<String>,
    user_ids: Vec<String>,
    class_ids: Vec<String>,
}

impl TestCleanup {
    fn new() -> Self {
        Self {
            attendance_ids: Vec::new(),
            user_ids: Vec::new(),
            class_ids: Vec::new(),
        }
    }

    async fn cleanup(self) {
        for attendance_id in &self.attendance_ids {
            let _ = TEST_CLIENT
                .delete(&format!("http://localhost:3000/api/attendance/{}", attendance_id))
                .send()
                .await;
        }
        for user_id in &self.user_ids {
            let _ = delete_pb_user(user_id).await;
        }
        for class_id in &self.class_ids {
            let _ = delete_class_pb(class_id).await;
        }
    }

    async fn start_fresh() {
        cleanup_all_test_attendance().await;
    }
}

async fn cleanup_all_test_attendance() {
    let client = reqwest::Client::new();
    let token = get_pb_token().await.unwrap_or_default();
    
    let response = client
        .get("http://localhost:8090/api/collections/attendance/records")
        .bearer_auth(&token)
        .send()
        .await;

    if let Ok(resp) = response {
        if let Ok(body) = resp.json::<Value>().await {
            if let Some(items) = body["items"].as_array() {
                for item in items {
                    if let Some(id) = item["id"].as_str() {
                        let _ = client
                            .delete(format!("http://localhost:8090/api/collections/attendance/records/{}", id))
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

async fn enroll_student(student_id: &str, class_id: &str) -> Result<(), String> {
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
async fn test_mark_attendance_as_teacher() {
    TestCleanup::start_fresh().await;
    let mut cleanup = TestCleanup::new();
    
    let teacher_email = unique_email("teacher");
    let student_email = unique_email("student");
    let password = TEST_PASSWORD;
    
    register_user(&teacher_email, "Test Teacher", password).await.unwrap();
    register_user(&student_email, "Test Student", password).await.unwrap();
    
    let teacher_token = login_user(&teacher_email, password).await.unwrap();
    
    let class_id = create_class(&teacher_token, "Math Class", "Mathematics").await.unwrap();
    let student_id = get_user_id(&student_email).await.unwrap();
    let teacher_id = get_user_id(&teacher_email).await.unwrap();
    
    let _ = enroll_student(&student_id, &class_id).await;
    
    let response = TEST_CLIENT
        .post(&format!("{}/api/classes/{}/attendance", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", teacher_token))
        .json(&serde_json::json!({
            "classID": class_id,
            "date": "2024-01-15",
            "records": [{
                "studentID": student_id,
                "status": "present",
                "notes": "On time"
            }]
        }))
        .send()
        .await
        .unwrap();
    
    assert_eq!(response.status(), 201, "Teacher should be able to mark attendance");
    
    let body: Value = response.json().await.unwrap();
    let attendance_id = body["data"][0]["id"].as_str().unwrap().to_string();
    cleanup.attendance_ids.push(attendance_id);
    cleanup.user_ids.push(student_id);
    cleanup.user_ids.push(teacher_id);
    cleanup.class_ids.push(class_id);
    
    cleanup.cleanup().await;
}

#[tokio::test]
async fn test_get_attendance() {
    TestCleanup::start_fresh().await;
    let mut cleanup = TestCleanup::new();
    
    let teacher_email = unique_email("teacher");
    let student_email = unique_email("student");
    let password = TEST_PASSWORD;
    
    register_user(&teacher_email, "Test Teacher", password).await.unwrap();
    register_user(&student_email, "Test Student", password).await.unwrap();
    
    let teacher_token = login_user(&teacher_email, password).await.unwrap();
    
    let class_id = create_class(&teacher_token, "Science Class", "Science").await.unwrap();
    let student_id = get_user_id(&student_email).await.unwrap();
    let teacher_id = get_user_id(&teacher_email).await.unwrap();
    
    let _ = enroll_student(&student_id, &class_id).await;
    
    let create_response = TEST_CLIENT
        .post(&format!("{}/api/classes/{}/attendance", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", teacher_token))
        .json(&serde_json::json!({
            "classID": class_id,
            "date": "2024-01-16",
            "records": [{
                "studentID": student_id,
                "status": "absent",
                "notes": "Sick"
            }]
        }))
        .send()
        .await
        .unwrap();
    
    let body: Value = create_response.json().await.unwrap();
    let attendance_id = body["data"][0]["id"].as_str().unwrap().to_string();
    cleanup.attendance_ids.push(attendance_id.clone());
    
    let get_response = TEST_CLIENT
        .get(&format!("{}/api/attendance/{}", BASE_URL, attendance_id))
        .header("Authorization", format!("Bearer {}", teacher_token))
        .send()
        .await
        .unwrap();
    
    assert_eq!(get_response.status(), 200, "Should be able to get attendance");
    
    cleanup.user_ids.push(student_id);
    cleanup.user_ids.push(teacher_id);
    cleanup.class_ids.push(class_id);
    
    cleanup.cleanup().await;
}

#[tokio::test]
async fn test_update_attendance() {
    TestCleanup::start_fresh().await;
    let mut cleanup = TestCleanup::new();
    
    let teacher_email = unique_email("teacher");
    let student_email = unique_email("student");
    let password = TEST_PASSWORD;
    
    register_user(&teacher_email, "Test Teacher", password).await.unwrap();
    register_user(&student_email, "Test Student", password).await.unwrap();
    
    let teacher_token = login_user(&teacher_email, password).await.unwrap();
    
    let class_id = create_class(&teacher_token, "History Class", "History").await.unwrap();
    let student_id = get_user_id(&student_email).await.unwrap();
    let teacher_id = get_user_id(&teacher_email).await.unwrap();
    
    let _ = enroll_student(&student_id, &class_id).await;
    
    let create_response = TEST_CLIENT
        .post(&format!("{}/api/classes/{}/attendance", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", teacher_token))
        .json(&serde_json::json!({
            "classID": class_id,
            "date": "2024-01-17",
            "records": [{
                "studentID": student_id,
                "status": "present",
                "notes": ""
            }]
        }))
        .send()
        .await
        .unwrap();
    
    let body: Value = create_response.json().await.unwrap();
    let attendance_id = body["data"][0]["id"].as_str().unwrap().to_string();
    
    let update_response = TEST_CLIENT
        .patch(&format!("{}/api/attendance/{}", BASE_URL, attendance_id))
        .header("Authorization", format!("Bearer {}", teacher_token))
        .json(&serde_json::json!({
            "status": "late",
            "notes": "Arrived 10 min late"
        }))
        .send()
        .await
        .unwrap();
    
    assert_eq!(update_response.status(), 200, "Should be able to update attendance");
    
    let update_body: Value = update_response.json().await.unwrap();
    assert_eq!(update_body["data"]["status"].as_str().unwrap(), "late");
    
    cleanup.attendance_ids.push(attendance_id);
    cleanup.user_ids.push(student_id);
    cleanup.user_ids.push(teacher_id);
    cleanup.class_ids.push(class_id);
    
    cleanup.cleanup().await;
}

#[tokio::test]
async fn test_delete_attendance() {
    TestCleanup::start_fresh().await;
    let mut cleanup = TestCleanup::new();
    
    let teacher_email = unique_email("teacher");
    let student_email = unique_email("student");
    let password = TEST_PASSWORD;
    
    register_user(&teacher_email, "Test Teacher", password).await.unwrap();
    register_user(&student_email, "Test Student", password).await.unwrap();
    
    let teacher_token = login_user(&teacher_email, password).await.unwrap();
    
    let class_id = create_class(&teacher_token, "English Class", "English").await.unwrap();
    let student_id = get_user_id(&student_email).await.unwrap();
    let teacher_id = get_user_id(&teacher_email).await.unwrap();
    
    let _ = enroll_student(&student_id, &class_id).await;
    
    let create_response = TEST_CLIENT
        .post(&format!("{}/api/classes/{}/attendance", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", teacher_token))
        .json(&serde_json::json!({
            "classID": class_id,
            "date": "2024-01-18",
            "records": [{
                "studentID": student_id,
                "status": "present"
            }]
        }))
        .send()
        .await
        .unwrap();
    
    let body: Value = create_response.json().await.unwrap();
    let attendance_id = body["data"][0]["id"].as_str().unwrap().to_string();
    
    let delete_response = TEST_CLIENT
        .delete(&format!("{}/api/attendance/{}", BASE_URL, attendance_id))
        .header("Authorization", format!("Bearer {}", teacher_token))
        .send()
        .await
        .unwrap();
    
    assert_eq!(delete_response.status(), 200, "Should be able to delete attendance");
    
    cleanup.user_ids.push(student_id);
    cleanup.user_ids.push(teacher_id);
    cleanup.class_ids.push(class_id);
    
    cleanup.cleanup().await;
}