use serde::{Deserialize, Serialize};

/// A classroom record returned by the API.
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
    #[serde(default)]
    pub created: Option<String>,
    #[serde(default)]
    pub updated: Option<String>,
}

/// Payload for POST /api/classes (create).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateClassRequest {
    pub name: String,
    pub description: Option<String>,
}

/// Payload for PUT /api/classes/:id (update).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateClassRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    #[serde(rename = "coverImage")]
    pub cover_image: Option<String>,
}

/// Payload for POST /api/classes/join.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JoinClassRequest {
    #[serde(rename = "classCode")]
    pub class_code: String,
}

/// Class with the teacher's name and student count (for list views).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassWithTeacher {
    #[serde(flatten)]
    pub class: Class,
    #[serde(rename = "teacherName")]
    pub teacher_name: String,
    #[serde(rename = "studentCount")]
    pub student_count: i32,
}

/// Raw PocketBase class record with optional `expand` for related data.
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
    #[serde(default)]
    pub created: Option<String>,
    #[serde(default)]
    pub updated: Option<String>,
    pub expand: Option<PocketBaseClassExpand>,
}

/// Expanded teacher info attached to a class record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PocketBaseClassExpand {
    pub teacher: Option<PocketBaseUserBrief>,
}

/// Brief user info used inside expand objects.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PocketBaseUserBrief {
    pub id: String,
    pub name: String,
    pub email: String,
}

/// A member of a class shown in the members list.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserWithRole {
    pub id: String,
    pub name: String,
    pub email: String,
    #[serde(rename = "isHeadTeacher")]
    pub is_head_teacher: bool,
}

/// Grouped class members — teachers and students as separate lists.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassMembers {
    pub teachers: Vec<UserWithRole>,
    pub students: Vec<UserWithRole>,
}

/// A class with the current user's role and head-teacher status attached.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassWithRole {
    #[serde(flatten)]
    pub class: Class,
    pub role: String,
    #[serde(rename = "isHeadTeacher")]
    pub is_head_teacher: bool,
}

/// Payload for POST /api/classes/:id/transfer-admin.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferAdminRequest {
    #[serde(rename = "newHeadTeacherId")]
    pub new_head_teacher_id: String,
}
