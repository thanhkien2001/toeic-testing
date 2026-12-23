use laravel::db::Json;
use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;
use laravel::validation::Validate;
use serde::{Deserialize, Serialize};

use crate::models::{Question, Test};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Validate)]
pub struct PassageItem {
    #[serde(rename = "type")]
    pub kind: String,
    pub doc_type: Option<String>,
    pub title: Option<String>,
    pub content: String,
}

#[model]
pub struct QuestionGroup {
    pub id: u64,
    pub test_id: u64,
    pub part: u8,
    pub order_index: u16,
    pub audio_url: Option<String>,
    pub audio_start_ms: Option<u32>,
    pub audio_end_ms: Option<u32>,
    pub speaker_count: Option<u8>,
    #[default]
    pub has_graphic: bool,
    pub transcript: Option<String>,
    pub passages: Option<Json<Vec<PassageItem>>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub test: BelongsTo<Test>,
    #[has_many(foreign_key = "group_id")]
    pub questions: HasMany<Question>,
}

/// Stripped DTO sent to the active exam room — never exposes `transcript`.
#[derive(Clone, Debug, Serialize)]
pub struct ExamGroupDto {
    pub id: u64,
    pub part: u8,
    pub order_index: u16,
    pub audio_url: Option<String>,
    pub audio_start_ms: Option<u32>,
    pub audio_end_ms: Option<u32>,
    pub speaker_count: Option<u8>,
    pub has_graphic: bool,
    pub passages: Vec<PassageItem>,
}

impl From<&QuestionGroup> for ExamGroupDto {
    fn from(g: &QuestionGroup) -> Self {
        Self {
            id: g.id,
            part: g.part,
            order_index: g.order_index,
            audio_url: g.audio_url.clone(),
            audio_start_ms: g.audio_start_ms,
            audio_end_ms: g.audio_end_ms,
            speaker_count: g.speaker_count,
            has_graphic: g.has_graphic,
            passages: g
                .passages
                .as_ref()
                .map(|j| j.0.clone())
                .unwrap_or_default(),
        }
    }
}

/// Full DTO sent only after attempt completion or inside Admin Review.
#[derive(Clone, Debug, Serialize)]
pub struct ReviewGroupDto {
    pub id: u64,
    pub part: u8,
    pub order_index: u16,
    pub audio_url: Option<String>,
    pub audio_start_ms: Option<u32>,
    pub audio_end_ms: Option<u32>,
    pub speaker_count: Option<u8>,
    pub has_graphic: bool,
    pub transcript: Option<String>,
    pub passages: Vec<PassageItem>,
}

impl From<&QuestionGroup> for ReviewGroupDto {
    fn from(g: &QuestionGroup) -> Self {
        Self {
            id: g.id,
            part: g.part,
            order_index: g.order_index,
            audio_url: g.audio_url.clone(),
            audio_start_ms: g.audio_start_ms,
            audio_end_ms: g.audio_end_ms,
            speaker_count: g.speaker_count,
            has_graphic: g.has_graphic,
            transcript: g.transcript.clone(),
            passages: g
                .passages
                .as_ref()
                .map(|j| j.0.clone())
                .unwrap_or_default(),
        }
    }
}
