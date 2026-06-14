use serde::{Deserialize, Serialize};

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
    pub created: String,
    pub updated: String,
}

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

impl std::fmt::Display for EnrollmentRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EnrollmentRole::Student => write!(f, "student"),
            EnrollmentRole::Teacher => write!(f, "teacher"),
        }
    }
}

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
    pub created: String,
    pub updated: String,
    pub expand: Option<PocketBaseEnrollmentExpand>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PocketBaseEnrollmentExpand {
    pub user: Option<super::class::PocketBaseUserBrief>,
}
