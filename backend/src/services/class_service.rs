use std::sync::Arc;
use anyhow::Result;
use serde_json::json;

use crate::repositories::classes_repository::ClassesRepository;
use crate::repositories::enrollments_repository::EnrollmentsRepository;
use crate::models::class::{Class, CreateClassRequest, JoinClassRequest, ClassMembers, ClassWithRole, UserWithRole};
use crate::models::enrollment::Enrollment;

/// Business logic for classroom management — CRUD, join/leave, members, role transfer.
pub struct ClassService {
    classes_repository: Arc<ClassesRepository>,
    enrollments_repository: Arc<EnrollmentsRepository>,
}

impl ClassService {
    pub fn new(
        classes_repository: Arc<ClassesRepository>,
        enrollments_repository: Arc<EnrollmentsRepository>,
    ) -> Self {
        Self { classes_repository, enrollments_repository }
    }

    /// Creates a class and enrolls the teacher as the head teacher.
    pub async fn create_class(&self, teacher_id: &str, request: &CreateClassRequest) -> Result<Class> {
        let class_data = json!({
            "name": request.name,
            "description": request.description,
        });

        let class = self.classes_repository.create(teacher_id, &class_data).await?;

        let enrollment_data = json!({
            "userID": teacher_id,
            "classID": class.id,
            "role": "teacher",
            "isHeadTeacher": true
        });
        self.enrollments_repository.create(&enrollment_data).await?;

        Ok(class)
    }

    /// Fetches a single class by its record ID.
    pub async fn get_class_by_id(&self, id: &str) -> Result<Class> {
        self.classes_repository.get_by_id(id).await
    }

    /// Looks up a class by its join code (e.g. "ABC12345").
    pub async fn get_class_by_code(&self, code: &str) -> Result<Option<Class>> {
        self.classes_repository.get_by_class_code(code).await
    }

    /// Returns all classes the given user belongs to, each annotated with their role.
    pub async fn list_user_classes(&self, user_id: &str) -> Result<Vec<ClassWithRole>> {
        let enrollments = self.enrollments_repository.list_by_user(user_id).await?;

        let mut classes_with_role = Vec::new();

        for enrollment in enrollments {
            if let Ok(class) = self.classes_repository.get_by_id(&enrollment.class).await {
                let role = match enrollment.role {
                    crate::models::enrollment::EnrollmentRole::Teacher => "teacher",
                    crate::models::enrollment::EnrollmentRole::Student => "student",
                };

                classes_with_role.push(ClassWithRole {
                    class,
                    role: role.to_string(),
                    is_head_teacher: enrollment.is_head_teacher,
                });
            }
        }

        Ok(classes_with_role)
    }

    /// Returns all members (teachers and students) of a class.
    pub async fn list_class_members(&self, class_id: &str) -> Result<ClassMembers> {
        let enrollments = self.enrollments_repository.list_by_class(class_id).await?;

        let mut teachers = Vec::new();
        let mut students = Vec::new();

        for enrollment in enrollments {
            if let Ok(user) = self.get_user_info(&enrollment.user).await {
                let user_with_role = UserWithRole {
                    id: user.0,
                    name: user.1,
                    email: user.2,
                    is_head_teacher: enrollment.is_head_teacher,
                };

                match enrollment.role {
                    crate::models::enrollment::EnrollmentRole::Teacher => {
                        teachers.push(user_with_role);
                    }
                    crate::models::enrollment::EnrollmentRole::Student => {
                        students.push(user_with_role);
                    }
                }
            }
        }

        Ok(ClassMembers { teachers, students })
    }

    /// Fetches a user's id, name, and email from the users collection.
    async fn get_user_info(&self, user_id: &str) -> Result<(String, String, String)> {
        let user = self.enrollments_repository.get_user_by_id(user_id).await?;
        Ok((user.id, user.name, user.email))
    }

    /// Removes a user from a class (head teachers must transfer admin first).
    pub async fn leave_class(&self, user_id: &str, class_id: &str) -> Result<()> {
        let enrollment = self.enrollments_repository.get_by_user_and_class(user_id, class_id).await?;

        let enrollment = match enrollment {
            Some(e) => e,
            None => return Err(anyhow::anyhow!("Not enrolled in this class")),
        };

        if enrollment.is_head_teacher {
            return Err(anyhow::anyhow!("Head teacher cannot leave. Transfer admin role first."));
        }

        self.enrollments_repository.delete(&enrollment.id).await
    }

    /// Transfers head-teacher role from the current user to another teacher.
    pub async fn transfer_head_teacher(&self, current_id: &str, new_head_id: &str, class_id: &str) -> Result<()> {
        let current_enrollment = self.enrollments_repository.get_by_user_and_class(current_id, class_id).await?
            .ok_or_else(|| anyhow::anyhow!("Not enrolled in this class"))?;

        if !current_enrollment.is_head_teacher {
            return Err(anyhow::anyhow!("Only head teacher can transfer admin role"));
        }

        let new_enrollment = self.enrollments_repository.get_by_user_and_class(new_head_id, class_id).await?
            .ok_or_else(|| anyhow::anyhow!("New head teacher is not a member of this class"))?;

        if new_enrollment.role != crate::models::enrollment::EnrollmentRole::Teacher {
            return Err(anyhow::anyhow!("New head teacher must be a teacher in this class"));
        }

        let demote_data = json!({ "isHeadTeacher": false });
        self.enrollments_repository.update(&current_enrollment.id, &demote_data).await?;

        let promote_data = json!({ "isHeadTeacher": true });
        self.enrollments_repository.update(&new_enrollment.id, &promote_data).await?;

        Ok(())
    }

    /// Updates a class's name and/or description.
    pub async fn update_class(&self, id: &str, request: &CreateClassRequest) -> Result<Class> {
        let class_data = json!({
            "name": request.name,
            "description": request.description,
        });

        self.classes_repository.update(id, &class_data).await
    }

    /// Deletes a class and all its enrollments.
    pub async fn delete_class(&self, class_id: &str) -> Result<()> {
        let enrollments = self.enrollments_repository.list_by_class(class_id).await?;

        for enrollment in enrollments {
            let _ = self.enrollments_repository.delete(&enrollment.id).await;
        }

        self.classes_repository.delete(class_id).await
    }

    /// Enrolls a user as a student in a class identified by its join code.
    pub async fn join_class(&self, user_id: &str, request: &JoinClassRequest) -> Result<Enrollment> {
        let class = self.classes_repository.get_by_class_code(&request.class_code).await?
            .ok_or_else(|| anyhow::anyhow!("Class not found"))?;

        let existing = self.enrollments_repository.get_by_user_and_class(user_id, &class.id).await?;
        if existing.is_some() {
            return Err(anyhow::anyhow!("Already enrolled in this class"));
        }

        let enrollment_data = json!({
            "userID": user_id,
            "classID": class.id,
            "role": "student",
            "isHeadTeacher": false
        });

        let enrollment = self.enrollments_repository.create(&enrollment_data).await?;
        Ok(enrollment)
    }

    /// Returns a user's enrollment record for a specific class, if it exists.
    pub async fn get_user_enrollment(&self, user_id: &str, class_id: &str) -> Result<Option<Enrollment>> {
        self.enrollments_repository.get_by_user_and_class(user_id, class_id).await
    }
}
