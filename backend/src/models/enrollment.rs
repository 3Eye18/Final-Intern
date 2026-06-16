use serde::{Deserialize, Serialize};

/// An enrollment record linking a user to a class with a role.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Enrollment {
    pub id: String,
    #[serde(rename = "userID")]
    pub user: String,
    #[serde(rename = "classID")]
    pub class: String,
    pub role: EnrollmentRole,
    #[serde(rename = "isHeadTeacher")]
    pub is_head_teacher: bool,
    #[serde(default)]
    pub created: Option<String>,
    #[serde(default)]
    pub updated: Option<String>,
}

/// The possible roles a user can have within a class.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum EnrollmentRole {
    Student,
    Teacher,
}

impl Default for EnrollmentRole {
    fn default() -> Self {
        EnrollmentRole::Student
    }
}

/// Serializes the role to a lowercase string for PocketBase.
impl std::fmt::Display for EnrollmentRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EnrollmentRole::Student => write!(f, "student"),
            EnrollmentRole::Teacher => write!(f, "teacher"),
        }
    }
}

/// Raw PocketBase enrollment record with optional user expand.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PocketBaseEnrollmentResponse {
    pub id: String,
    #[serde(rename = "userID")]
    pub user: String,
    #[serde(rename = "classID")]
    pub class: String,
    pub role: String,
    #[serde(rename = "isHeadTeacher")]
    pub is_head_teacher: Option<bool>,
    #[serde(default)]
    pub created: Option<String>,
    #[serde(default)]
    pub updated: Option<String>,
    pub expand: Option<PocketBaseEnrollmentExpand>,
}

/// Expanded user info attached to an enrollment record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PocketBaseEnrollmentExpand {
    pub user: Option<super::class::PocketBaseUserBrief>,
}
