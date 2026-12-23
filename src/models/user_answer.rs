use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Question, UserAttempt};

#[model]
pub struct UserAnswer {
    pub id: u64,
    pub attempt_id: u64,
    pub question_id: u64,
    pub selected_option: Option<String>,
    #[default]
    pub is_correct: bool,
    #[default]
    pub is_flagged: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "attempt_id")]
    pub attempt: BelongsTo<UserAttempt>,
    #[belongs_to]
    pub question: BelongsTo<Question>,
}
