use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Class {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    #[serde(rename = "classCode")]
    pub class_code: String,
    #[serde(rename = "coverImage")]
    pub cover_image: Option<String>,
    #[serde(rename = "allowStudentPosts")]
    pub allow_student_posts: Option<bool>,
    pub created: String,
    pub updated: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateClassRequest {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateClassRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    #[serde(rename = "coverImage")]
    pub cover_image: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JoinClassRequest {
    #[serde(rename = "classCode")]
    pub class_code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassWithTeacher {
    #[serde(flatten)]
    pub class: Class,
    #[serde(rename = "teacherName")]
    pub teacher_name: String,
    #[serde(rename = "studentCount")]
    pub student_count: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PocketBaseClassResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    #[serde(rename = "classCode")]
    pub class_code: String,
    #[serde(rename = "coverImage")]
    pub cover_image: Option<String>,
    #[serde(rename = "allowStudentPosts")]
    pub allow_student_posts: Option<bool>,
    pub created: String,
    pub updated: String,
    pub expand: Option<PocketBaseClassExpand>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PocketBaseClassExpand {
    pub teacher: Option<PocketBaseUserBrief>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PocketBaseUserBrief {
    pub id: String,
    pub name: String,
    pub email: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserWithRole {
    pub id: String,
    pub name: String,
    pub email: String,
    #[serde(rename = "isHeadTeacher")]
    pub is_head_teacher: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassMembers {
    pub teachers: Vec<UserWithRole>,
    pub students: Vec<UserWithRole>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassWithRole {
    #[serde(flatten)]
    pub class: Class,
    pub role: String,
    #[serde(rename = "isHeadTeacher")]
    pub is_head_teacher: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferAdminRequest {
    #[serde(rename = "newHeadTeacherId")]
    pub new_head_teacher_id: String,
}
