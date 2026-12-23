use laravel::model::{BelongsTo, HasMany, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::Test;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AiRunStatus {
    Queued,
    Running,
    NeedsReview,
    Completed,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AiStepStatus {
    Pending,
    Running,
    Succeeded,
    Failed,
}

#[model]
pub struct AiGenerationRun {
    pub id: u64,
    pub test_id: u64,
    pub workflow_id: Option<String>,
    #[default]
    pub status: AiRunStatus,
    pub config: Value,
    #[default]
    pub total_cost_usd: Decimal,
    pub error_message: Option<String>,
    pub started_at: Option<Timestamp>,
    pub finished_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub test: BelongsTo<Test>,
    #[has_many(foreign_key = "run_id")]
    pub steps: HasMany<AiGenerationStep>,
}

#[model]
pub struct AiGenerationStep {
    pub id: u64,
    pub run_id: u64,
    pub step_key: String,
    #[default]
    pub status: AiStepStatus,
    #[default]
    pub attempt_count: u8,
    pub provider: Option<String>,
    #[default]
    pub input_tokens: u32,
    #[default]
    pub output_tokens: u32,
    #[default]
    pub tts_characters: u32,
    #[default]
    pub cost_usd: Decimal,
    pub output_payload: Option<Value>,
    pub error_message: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "run_id")]
    pub run: BelongsTo<AiGenerationRun>,
}
