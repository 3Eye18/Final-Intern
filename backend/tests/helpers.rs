use once_cell::sync::Lazy;
use reqwest::Client;
use serde_json::Value;

static TEST_CLIENT: Lazy<Client> = Lazy::new(|| {
    Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .unwrap()
});

const BASE_URL: &str = "http://localhost:3000";
const PB_URL: &str = "http://localhost:8090";
const PB_ADMIN: &str = "ngvu182002@gmail.com";
const PB_ADMIN_PASS: &str = "ThirdEye18!";

pub struct TestUser {
    pub id: String,
    pub email: String,
    pub name: String,
    pub password: String,
    pub token: String,
}

pub async fn register_user(email: &str, name: &str, password: &str) -> Result<(), String> {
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

pub async fn login_user(email: &str, password: &str) -> Result<String, String> {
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

pub async fn create_class(token: &str, name: &str, subject: &str) -> Result<String, String> {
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
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(format!("Create class failed: {} - {}", status, body));
    }

    let body: Value = response.json().await.map_err(|e| e.to_string())?;
    let class_code = body["data"]["classCode"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "No classCode in response".to_string())?;
    
    let class_id = body["data"]["id"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "No id in response".to_string())?;

    Ok(class_id)
}

pub async fn join_class(token: &str, class_code: &str) -> Result<(), String> {
    let response = TEST_CLIENT
        .post(&format!("{}/api/classes/join", BASE_URL))
        .header("Authorization", format!("Bearer {}", token))
        .json(&serde_json::json!({
            "classCode": class_code
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(format!("Join class failed: {} - {}", status, body));
    }

    Ok(())
}

pub async fn leave_class(token: &str, class_id: &str) -> Result<(), String> {
    let response = TEST_CLIENT
        .post(&format!("{}/api/classes/{}/leave", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(format!("Leave class failed: {} - {}", status, body));
    }

    Ok(())
}

pub async fn delete_class(token: &str, class_id: &str) -> Result<(), String> {
    let response = TEST_CLIENT
        .delete(&format!("{}/api/classes/{}", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(format!("Delete class failed: {} - {}", status, body));
    }

    Ok(())
}

pub async fn list_classes(token: &str) -> Result<Value, String> {
    let response = TEST_CLIENT
        .get(&format!("{}/api/classes", BASE_URL))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !response.status().is_success() {
        return Err(format!("List classes failed: {}", response.status()));
    }

    let body: Value = response.json().await.map_err(|e| e.to_string())?;
    Ok(body)
}

pub async fn get_class_members(token: &str, class_id: &str) -> Result<Value, String> {
    let response = TEST_CLIENT
        .get(&format!("{}/api/classes/{}/members", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !response.status().is_success() {
        return Err(format!("Get members failed: {}", response.status()));
    }

    let body: Value = response.json().await.map_err(|e| e.to_string())?;
    Ok(body)
}

pub async fn transfer_admin(token: &str, class_id: &str, new_head_teacher_id: &str) -> Result<(), String> {
    let response = TEST_CLIENT
        .post(&format!("{}/api/classes/{}/transfer-admin", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", token))
        .json(&serde_json::json!({
            "newHeadTeacherId": new_head_teacher_id
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(format!("Transfer admin failed: {} - {}", status, body));
    }

    Ok(())
}

pub async fn get_user_id(email: &str) -> Result<String, String> {
    let client = reqwest::Client::new();
    
    let response = client
        .get(format!("{}/api/collections/users/records", PB_URL))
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
        .post(format!("{}/api/collections/_superusers/auth-with-password", PB_URL))
        .json(&serde_json::json!({
            "identity": PB_ADMIN,
            "password": PB_ADMIN_PASS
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

pub async fn delete_pb_user(user_id: &str) -> Result<(), String> {
    let client = reqwest::Client::new();
    
    client
        .delete(format!("{}/api/collections/users/records/{}", PB_URL, user_id))
        .bearer_auth(get_pb_token().await?)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    Ok(())
}

pub async fn delete_pb_record(collection: &str, record_id: &str) -> Result<(), String> {
    let client = reqwest::Client::new();
    
    client
        .delete(format!("{}/api/collections/{}/records/{}", PB_URL, collection, record_id))
        .bearer_auth(get_pb_token().await?)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    Ok(())
}

pub async fn delete_all_enrollments_for_class(class_id: &str) -> Result<(), String> {
    let client = reqwest::Client::new();
    
    let response = client
        .get(format!("{}/api/collections/enrollments/records", PB_URL))
        .query(&[("filter", &format!("classID = \"{}\"", class_id))])
        .bearer_auth(get_pb_token().await?)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let body: Value = response.json().await.map_err(|e| e.to_string())?;
    
    if let Some(items) = body["items"].as_array() {
        for item in items {
            if let Some(id) = item["id"].as_str() {
                let _ = delete_pb_record("enrollments", id).await;
            }
        }
    }

    Ok(())
}

pub async fn delete_all_classes_for_user(user_id: &str) -> Result<(), String> {
    let client = reqwest::Client::new();
    
    let response = client
        .get(format!("{}/api/collections/enrollments/records", PB_URL))
        .query(&[("filter", &format!("userID = \"{}\"", user_id))])
        .bearer_auth(get_pb_token().await?)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let body: Value = response.json().await.map_err(|e| e.to_string())?;
    
    if let Some(items) = body["items"].as_array() {
        for item in items {
            if let Some(class_id) = item["classID"].as_str() {
                let _ = delete_all_enrollments_for_class(class_id).await;
                let _ = delete_pb_record("classes", class_id).await;
            }
        }
    }

    Ok(())
}

pub async fn cleanup_all_test_data() -> Result<(), String> {
    let client = reqwest::Client::new();
    let token = get_pb_token().await?;
    
    let response = client
        .get(format!("{}/api/collections/enrollments/records", PB_URL))
        .bearer_auth(&token)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let body: Value = response.json().await.map_err(|e| e.to_string())?;
    
    if let Some(items) = body["items"].as_array() {
        for item in items {
            if let Some(id) = item["id"].as_str() {
                let _ = delete_pb_record("enrollments", id).await;
            }
        }
    }
    
    let response = client
        .get(format!("{}/api/collections/classes/records", PB_URL))
        .bearer_auth(&token)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let body: Value = response.json().await.map_err(|e| e.to_string())?;
    
    if let Some(items) = body["items"].as_array() {
        for item in items {
            if let Some(id) = item["id"].as_str() {
                let _ = delete_pb_record("classes", id).await;
            }
        }
    }

    Ok(())
}
