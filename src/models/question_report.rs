use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Question, Test, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReportStatus {
    Open,
    Resolved,
    Dismissed,
}

#[model]
pub struct QuestionReport {
    pub id: u64,
    pub test_id: u64,
    pub question_id: u64,
    pub user_id: Option<u64>,
    pub reason: String,
    pub message: Option<String>,
    #[default]
    pub status: ReportStatus,
    pub admin_note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub test: BelongsTo<Test>,
    #[belongs_to]
    pub question: BelongsTo<Question>,
    #[belongs_to(foreign_key = "user_id")]
    pub user: BelongsTo<Option<User>>,
}
