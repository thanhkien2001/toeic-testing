use laravel::db::Json;
use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Test, User, UserAnswer};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AttemptMode {
    Full,
    Practice,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AttemptStatus {
    InProgress,
    Completed,
    Expired,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PartBreakdownItem {
    pub part: u8,
    pub correct: u16,
    pub total: u16,
    pub answered: u16,
    pub accuracy_percent: f64,
}

#[model]
pub struct UserAttempt {
    pub id: u64,
    pub user_id: Option<u64>,
    pub guest_token: Option<String>,
    pub test_id: u64,
    #[default]
    pub mode: AttemptMode,
    pub selected_parts: Json<Vec<u8>>,
    #[default]
    pub status: AttemptStatus,

    pub time_limit_seconds: Option<u32>,
    pub started_at: Timestamp,
    pub expires_at: Option<Timestamp>,
    #[default]
    pub audio_position_ms: u32,
    pub last_saved_at: Option<Timestamp>,
    pub submitted_at: Option<Timestamp>,
    #[default]
    pub time_spent_seconds: u32,

    #[default]
    pub total_questions_assigned: u16,
    #[default]
    pub answered_count: u16,
    pub listening_correct: Option<u16>,
    pub reading_correct: Option<u16>,
    pub listening_score: Option<u16>,
    pub reading_score: Option<u16>,
    pub total_score: Option<u16>,
    pub accuracy_percent: Option<Decimal>,
    pub part_breakdown: Option<Json<Vec<PartBreakdownItem>>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
    #[belongs_to]
    pub test: BelongsTo<Test>,
    #[has_many(foreign_key = "attempt_id")]
    pub answers: HasMany<UserAnswer>,
}

impl UserAttempt {
    pub fn is_owned_by(&self, user: Option<&User>, guest_hash: Option<&str>) -> bool {
        if let Some(u) = user {
            if self.user_id == Some(u.id) {
                return true;
            }
            if u.is_admin() {
                return true;
            }
        }

        if let (Some(stored), Some(incoming)) = (self.guest_token.as_deref(), guest_hash)
            && stored == incoming
        {
            return true;
        }

        false
    }
}
