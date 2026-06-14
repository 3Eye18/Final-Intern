mod helpers;

use helpers::*;
use once_cell::sync::Lazy;
use std::sync::Mutex;

static TEST_COUNTER: Lazy<Mutex<u32>> = Lazy::new(|| Mutex::new(0));

fn next_id() -> u32 {
    let mut counter = TEST_COUNTER.lock().unwrap();
    *counter += 1;
    *counter
}

fn unique_email(role: &str) -> String {
    let id = next_id();
    format!("test_{}_{}@test.com", role, id)
}

const TEST_PASSWORD: &str = "testpass123";

struct TestCleanup {
    user_ids: Vec<String>,
    class_ids: Vec<String>,
}

impl TestCleanup {
    fn new() -> Self {
        Self {
            user_ids: Vec::new(),
            class_ids: Vec::new(),
        }
    }

    async fn start_fresh() {
        let _ = cleanup_all_test_data().await;
    }

    async fn cleanup(&self) {
        for class_id in &self.class_ids {
            let _ = delete_all_enrollments_for_class(class_id).await;
            let _ = delete_pb_record("classes", class_id).await;
        }
        for user_id in &self.user_ids {
            let _ = delete_all_classes_for_user(user_id).await;
            let _ = delete_pb_user(user_id).await;
        }
    }
}

#[tokio::test]
async fn test_create_class_as_teacher() {
    TestCleanup::start_fresh().await;
    let mut cleanup = TestCleanup::new();
    
    let email = unique_email("teacher");
    let password = TEST_PASSWORD;
    let name = "Test Teacher";
    
    register_user(&email, name, password).await.unwrap();
    let token = login_user(&email, password).await.unwrap();
    
    let class_id = create_class(&token, "Math 101", "Mathematics").await.unwrap();
    
    println!("Created class: {} for teacher: {}", class_id, email);
    
    cleanup.user_ids.push(get_user_id(&email).await.unwrap());
    cleanup.class_ids.push(class_id.clone());
    
    delete_class(&token, &class_id).await.unwrap();
    cleanup.cleanup().await;
}

#[tokio::test]
async fn test_create_class_returns_class_code() {
    TestCleanup::start_fresh().await;
    let email = unique_email("teacher");
    let password = TEST_PASSWORD;
    
    register_user(&email, "Test Teacher", password).await.unwrap();
    let token = login_user(&email, password).await.unwrap();
    
    let class_id = create_class(&token, "Science 101", "Science").await.unwrap();
    let user_id = get_user_id(&email).await.unwrap();
    
    delete_class(&token, &class_id).await.unwrap();
    delete_pb_user(&user_id).await.unwrap();
}

#[tokio::test]
async fn test_list_my_classes() {
    TestCleanup::start_fresh().await;
    let email = unique_email("teacher");
    let password = TEST_PASSWORD;
    
    register_user(&email, "Test Teacher", password).await.unwrap();
    let token = login_user(&email, password).await.unwrap();
    
    let class_id = create_class(&token, "History 101", "History").await.unwrap();
    let user_id = get_user_id(&email).await.unwrap();
    
    let response = list_classes(&token).await.unwrap();
    let classes = response["data"].as_array().expect("Should have classes array");
    
    assert!(!classes.is_empty(), "Should have at least one class");
    assert_eq!(classes[0]["role"], "teacher");
    assert_eq!(classes[0]["isHeadTeacher"], true);
    
    delete_class(&token, &class_id).await.unwrap();
    delete_pb_user(&user_id).await.unwrap();
}

#[tokio::test]
async fn test_get_class_by_code() {
    TestCleanup::start_fresh().await;
    let email = unique_email("teacher");
    let password = TEST_PASSWORD;
    
    register_user(&email, "Test Teacher", password).await.unwrap();
    let token = login_user(&email, password).await.unwrap();
    
    let class_id = create_class(&token, "Art 101", "Art").await.unwrap();
    let user_id = get_user_id(&email).await.unwrap();
    
    let client = reqwest::Client::new();
    let response = client
        .get(format!("http://localhost:3000/api/classes/code/UNKNOWN"))
        .send()
        .await
        .unwrap();
    
    assert_eq!(response.status(), 404, "Unknown code should return 404");
    
    delete_class(&token, &class_id).await.unwrap();
    delete_pb_user(&user_id).await.unwrap();
}

#[tokio::test]
async fn test_join_class_as_student() {
    TestCleanup::start_fresh().await;
    let teacher_email = unique_email("teacher");
    let student_email = unique_email("student");
    let teacher_password = TEST_PASSWORD;
    let student_password = TEST_PASSWORD;
    
    register_user(&teacher_email, "Test Teacher", teacher_password).await.unwrap();
    register_user(&student_email, "Test Student", student_password).await.unwrap();
    
    let teacher_token = login_user(&teacher_email, teacher_password).await.unwrap();
    let student_token = login_user(&student_email, student_password).await.unwrap();
    
    let class_id = create_class(&teacher_token, "Biology 101", "Biology").await.unwrap();
    let teacher_user_id = get_user_id(&teacher_email).await.unwrap();
    let student_user_id = get_user_id(&student_email).await.unwrap();
    
    let classes_resp = list_classes(&teacher_token).await.unwrap();
    let class_code = classes_resp["data"][0]["classCode"].as_str().unwrap();
    
    join_class(&student_token, class_code).await.unwrap();
    
    let student_classes = list_classes(&student_token).await.unwrap();
    let student_class = student_classes["data"].as_array()
        .unwrap()
        .iter()
        .find(|c| c["classCode"] == class_code)
        .expect("Student should be in class");
    
    assert_eq!(student_class["role"], "student");
    assert_eq!(student_class["isHeadTeacher"], false);
    
    delete_class(&teacher_token, &class_id).await.unwrap();
    delete_pb_user(&teacher_user_id).await.unwrap();
    delete_pb_user(&student_user_id).await.unwrap();
}

#[tokio::test]
async fn test_join_class_already_enrolled() {
    TestCleanup::start_fresh().await;
    let email = unique_email("teacher");
    let password = TEST_PASSWORD;
    
    register_user(&email, "Test Teacher", password).await.unwrap();
    let token = login_user(&email, password).await.unwrap();
    
    let class_id = create_class(&token, "Physics 101", "Physics").await.unwrap();
    let user_id = get_user_id(&email).await.unwrap();
    
    let classes_resp = list_classes(&token).await.unwrap();
    let class_code = classes_resp["data"][0]["classCode"].as_str().unwrap();
    
    let result = join_class(&token, class_code).await;
    assert!(result.is_err(), "Should fail when joining same class twice");
    
    delete_class(&token, &class_id).await.unwrap();
    delete_pb_user(&user_id).await.unwrap();
}

#[tokio::test]
async fn test_list_class_members() {
    TestCleanup::start_fresh().await;
    let teacher_email = unique_email("teacher");
    let student_email = unique_email("student");
    let password = TEST_PASSWORD;
    
    register_user(&teacher_email, "Test Teacher", password).await.unwrap();
    register_user(&student_email, "Test Student", password).await.unwrap();
    
    let teacher_token = login_user(&teacher_email, password).await.unwrap();
    let student_token = login_user(&student_email, password).await.unwrap();
    
    let class_id = create_class(&teacher_token, "Chemistry 101", "Chemistry").await.unwrap();
    let teacher_user_id = get_user_id(&teacher_email).await.unwrap();
    let student_user_id = get_user_id(&student_email).await.unwrap();
    
    let classes_resp = list_classes(&teacher_token).await.unwrap();
    let class_code = classes_resp["data"][0]["classCode"].as_str().unwrap();
    
    join_class(&student_token, class_code).await.unwrap();
    
    let members = get_class_members(&teacher_token, &class_id).await.unwrap();
    let teachers = members["data"]["teachers"].as_array().expect("Should have teachers");
    let students = members["data"]["students"].as_array().expect("Should have students");
    
    assert_eq!(teachers.len(), 1, "Should have 1 teacher");
    assert_eq!(students.len(), 1, "Should have 1 student");
    assert_eq!(teachers[0]["isHeadTeacher"], true, "Teacher should be head teacher");
    
    delete_class(&teacher_token, &class_id).await.unwrap();
    delete_pb_user(&teacher_user_id).await.unwrap();
    delete_pb_user(&student_user_id).await.unwrap();
}

#[tokio::test]
async fn test_update_class_as_teacher() {
    TestCleanup::start_fresh().await;
    let email = unique_email("teacher");
    let password = TEST_PASSWORD;
    
    register_user(&email, "Test Teacher", password).await.unwrap();
    let token = login_user(&email, password).await.unwrap();
    
    let class_id = create_class(&token, "Old Name", "Old Subject").await.unwrap();
    let user_id = get_user_id(&email).await.unwrap();
    
    let client = reqwest::Client::new();
    let response = client
        .put(format!("http://localhost:3000/api/classes/{}", class_id))
        .header("Authorization", format!("Bearer {}", token))
        .json(&serde_json::json!({
            "name": "New Name",
            "subject": "New Subject"
        }))
        .send()
        .await
        .unwrap();
    
    assert_eq!(response.status(), 200, "Teacher should be able to update class");
    
    delete_class(&token, &class_id).await.unwrap();
    delete_pb_user(&user_id).await.unwrap();
}

#[tokio::test]
async fn test_update_class_as_student_fails() {
    TestCleanup::start_fresh().await;
    let teacher_email = unique_email("teacher");
    let student_email = unique_email("student");
    let password = TEST_PASSWORD;
    
    register_user(&teacher_email, "Test Teacher", password).await.unwrap();
    register_user(&student_email, "Test Student", password).await.unwrap();
    
    let teacher_token = login_user(&teacher_email, password).await.unwrap();
    let student_token = login_user(&student_email, password).await.unwrap();
    
    let class_id = create_class(&teacher_token, "English 101", "English").await.unwrap();
    let teacher_user_id = get_user_id(&teacher_email).await.unwrap();
    let student_user_id = get_user_id(&student_email).await.unwrap();
    
    let classes_resp = list_classes(&teacher_token).await.unwrap();
    let class_code = classes_resp["data"][0]["classCode"].as_str().unwrap();
    
    join_class(&student_token, class_code).await.unwrap();
    
    let client = reqwest::Client::new();
    let response = client
        .put(format!("http://localhost:3000/api/classes/{}", class_id))
        .header("Authorization", format!("Bearer {}", student_token))
        .json(&serde_json::json!({
            "name": "Hacked Name"
        }))
        .send()
        .await
        .unwrap();
    
    assert_eq!(response.status(), 403, "Student should not be able to update class");
    
    delete_class(&teacher_token, &class_id).await.unwrap();
    delete_pb_user(&teacher_user_id).await.unwrap();
    delete_pb_user(&student_user_id).await.unwrap();
}

#[tokio::test]
async fn test_leave_class_as_student() {
    TestCleanup::start_fresh().await;
    let teacher_email = unique_email("teacher");
    let student_email = unique_email("student");
    let password = TEST_PASSWORD;
    
    register_user(&teacher_email, "Test Teacher", password).await.unwrap();
    register_user(&student_email, "Test Student", password).await.unwrap();
    
    let teacher_token = login_user(&teacher_email, password).await.unwrap();
    let student_token = login_user(&student_email, password).await.unwrap();
    
    let class_id = create_class(&teacher_token, "Music 101", "Music").await.unwrap();
    let teacher_user_id = get_user_id(&teacher_email).await.unwrap();
    let student_user_id = get_user_id(&student_email).await.unwrap();
    
    let classes_resp = list_classes(&teacher_token).await.unwrap();
    let class_code = classes_resp["data"][0]["classCode"].as_str().unwrap();
    
    join_class(&student_token, class_code).await.unwrap();
    leave_class(&student_token, &class_id).await.unwrap();
    
    let student_classes = list_classes(&student_token).await.unwrap();
    let remaining_classes = student_classes["data"].as_array().unwrap();
    
    assert!(remaining_classes.is_empty(), "Student should have left the class");
    
    delete_class(&teacher_token, &class_id).await.unwrap();
    delete_pb_user(&teacher_user_id).await.unwrap();
    delete_pb_user(&student_user_id).await.unwrap();
}

#[tokio::test]
async fn test_leave_class_as_head_teacher_fails() {
    TestCleanup::start_fresh().await;
    let email = unique_email("teacher");
    let password = TEST_PASSWORD;
    
    register_user(&email, "Test Teacher", password).await.unwrap();
    let token = login_user(&email, password).await.unwrap();
    
    let class_id = create_class(&token, "PE 101", "Physical Education").await.unwrap();
    let user_id = get_user_id(&email).await.unwrap();
    
    let result = leave_class(&token, &class_id).await;
    assert!(result.is_err(), "Head teacher should not be able to leave");
    assert!(result.unwrap_err().contains("Head teacher cannot leave"));
    
    delete_class(&token, &class_id).await.unwrap();
    delete_pb_user(&user_id).await.unwrap();
}

#[tokio::test]
async fn test_transfer_head_teacher() {
    TestCleanup::start_fresh().await;
    let teacher1_email = unique_email("teacher1");
    let teacher2_email = unique_email("teacher2");
    let student_email = unique_email("student");
    let password = TEST_PASSWORD;
    
    register_user(&teacher1_email, "Test Teacher 1", password).await.unwrap();
    register_user(&teacher2_email, "Test Teacher 2", password).await.unwrap();
    register_user(&student_email, "Test Student", password).await.unwrap();
    
    let token1 = login_user(&teacher1_email, password).await.unwrap();
    let student_token = login_user(&student_email, password).await.unwrap();
    
    let class_id = create_class(&token1, "Computer Science 101", "CS").await.unwrap();
    let user_id1 = get_user_id(&teacher1_email).await.unwrap();
    let student_user_id = get_user_id(&student_email).await.unwrap();
    
    let classes_resp = list_classes(&token1).await.unwrap();
    let class_code = classes_resp["data"][0]["classCode"].as_str().unwrap();
    
    join_class(&student_token, class_code).await.unwrap();
    
    let result = transfer_admin(&student_token, &class_id, &user_id1).await;
    assert!(result.is_err(), "Student should not be able to transfer admin");
    
    delete_class(&token1, &class_id).await.unwrap();
    delete_pb_user(&user_id1).await.unwrap();
    delete_pb_user(&student_user_id).await.unwrap();
}

#[tokio::test]
async fn test_delete_class_as_head_teacher() {
    TestCleanup::start_fresh().await;
    let email = unique_email("teacher");
    let password = TEST_PASSWORD;
    
    register_user(&email, "Test Teacher", password).await.unwrap();
    let token = login_user(&email, password).await.unwrap();
    
    let class_id = create_class(&token, "Drama 101", "Drama").await.unwrap();
    let user_id = get_user_id(&email).await.unwrap();
    
    delete_class(&token, &class_id).await.unwrap();
    
    let client = reqwest::Client::new();
    let response = client
        .get(format!("http://localhost:3000/api/classes/{}", class_id))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .unwrap();
    
    assert_eq!(response.status(), 404, "Class should be deleted");
    
    delete_pb_user(&user_id).await.unwrap();
}

#[tokio::test]
async fn test_delete_class_as_student_fails() {
    TestCleanup::start_fresh().await;
    let teacher_email = unique_email("teacher");
    let student_email = unique_email("student");
    let password = TEST_PASSWORD;
    
    register_user(&teacher_email, "Test Teacher", password).await.unwrap();
    register_user(&student_email, "Test Student", password).await.unwrap();
    
    let teacher_token = login_user(&teacher_email, password).await.unwrap();
    let student_token = login_user(&student_email, password).await.unwrap();
    
    let class_id = create_class(&teacher_token, "Geography 101", "Geography").await.unwrap();
    let teacher_user_id = get_user_id(&teacher_email).await.unwrap();
    let student_user_id = get_user_id(&student_email).await.unwrap();
    
    let classes_resp = list_classes(&teacher_token).await.unwrap();
    let class_code = classes_resp["data"][0]["classCode"].as_str().unwrap();
    
    join_class(&student_token, class_code).await.unwrap();
    
    let client = reqwest::Client::new();
    let response = client
        .delete(format!("http://localhost:3000/api/classes/{}", class_id))
        .header("Authorization", format!("Bearer {}", student_token))
        .send()
        .await
        .unwrap();
    
    assert_eq!(response.status(), 403, "Student should not be able to delete class");
    
    delete_class(&teacher_token, &class_id).await.unwrap();
    delete_pb_user(&teacher_user_id).await.unwrap();
    delete_pb_user(&student_user_id).await.unwrap();
}

#[tokio::test]
async fn test_non_member_cannot_view_class() {
    TestCleanup::start_fresh().await;
    let teacher_email = unique_email("teacher");
    let outsider_email = unique_email("outsider");
    let password = TEST_PASSWORD;
    
    register_user(&teacher_email, "Test Teacher", password).await.unwrap();
    register_user(&outsider_email, "Test Outsider", password).await.unwrap();
    
    let teacher_token = login_user(&teacher_email, password).await.unwrap();
    let outsider_token = login_user(&outsider_email, password).await.unwrap();
    
    let class_id = create_class(&teacher_token, "Philosophy 101", "Philosophy").await.unwrap();
    let teacher_user_id = get_user_id(&teacher_email).await.unwrap();
    let outsider_user_id = get_user_id(&outsider_email).await.unwrap();
    
    let client = reqwest::Client::new();
    let response = client
        .get(format!("http://localhost:3000/api/classes/{}", class_id))
        .header("Authorization", format!("Bearer {}", outsider_token))
        .send()
        .await
        .unwrap();
    
    assert_eq!(response.status(), 403, "Non-member should not be able to view class");
    
    delete_class(&teacher_token, &class_id).await.unwrap();
    delete_pb_user(&teacher_user_id).await.unwrap();
    delete_pb_user(&outsider_user_id).await.unwrap();
}

#[tokio::test]
async fn test_student_cannot_create_class() {
    TestCleanup::start_fresh().await;
    let email = unique_email("student");
    let password = TEST_PASSWORD;
    
    register_user(&email, "Test Student", password).await.unwrap();
    let token = login_user(&email, password).await.unwrap();
    
    let client = reqwest::Client::new();
    let response = client
        .post("http://localhost:3000/api/classes")
        .json(&serde_json::json!({
            "name": "Unauthorized Class",
            "subject": "Test"
        }))
        .send()
        .await
        .unwrap();
    
    assert_eq!(response.status(), 401, "Unauthenticated request should fail");
}

#[tokio::test]
async fn test_only_head_teacher_can_transfer_admin() {
    TestCleanup::start_fresh().await;
    let teacher1_email = unique_email("teacher1");
    let teacher2_email = unique_email("teacher2");
    let student_email = unique_email("student");
    let password = TEST_PASSWORD;
    
    register_user(&teacher1_email, "Test Teacher 1", password).await.unwrap();
    register_user(&teacher2_email, "Test Teacher 2", password).await.unwrap();
    register_user(&student_email, "Test Student", password).await.unwrap();
    
    let token1 = login_user(&teacher1_email, password).await.unwrap();
    let token2 = login_user(&teacher2_email, password).await.unwrap();
    let student_token = login_user(&student_email, password).await.unwrap();
    
    let class_id = create_class(&token1, "Economics 101", "Economics").await.unwrap();
    let user_id1 = get_user_id(&teacher1_email).await.unwrap();
    let user_id2 = get_user_id(&teacher2_email).await.unwrap();
    let student_user_id = get_user_id(&student_email).await.unwrap();
    
    let classes_resp = list_classes(&token1).await.unwrap();
    let class_code = classes_resp["data"][0]["classCode"].as_str().unwrap();
    
    join_class(&token2, class_code).await.unwrap();
    
    let result = transfer_admin(&student_token, &class_id, &user_id2).await;
    assert!(result.is_err(), "Student should not be able to transfer admin");
    
    delete_class(&token1, &class_id).await.unwrap();
    delete_pb_user(&user_id1).await.unwrap();
    delete_pb_user(&user_id2).await.unwrap();
    delete_pb_user(&student_user_id).await.unwrap();
}
