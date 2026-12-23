use std::collections::BTreeMap;

use laravel::db::Json;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{QuestionGroup, Test};

#[model]
pub struct Question {
    pub id: u64,
    pub test_id: u64,
    pub group_id: Option<u64>,
    pub part: u8,
    pub question_number: u16,
    pub content: Option<String>,
    pub options: Json<BTreeMap<String, String>>,
    pub correct_option: String,

    pub audio_url: Option<String>,
    pub audio_start_ms: Option<u32>,
    pub audio_end_ms: Option<u32>,
    pub image_url: Option<String>,

    pub transcript: Option<String>,
    pub explanation: Option<String>,
    pub skill_tags: Option<Json<Vec<String>>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub test: BelongsTo<Test>,
    #[belongs_to(foreign_key = "group_id")]
    pub group: BelongsTo<Option<QuestionGroup>>,
}

/// Compile-time safe DTO for an active exam: answer key, transcript, and explanation do not exist here.
#[derive(Clone, Debug, Serialize)]
pub struct ExamQuestionDto {
    pub id: u64,
    pub group_id: Option<u64>,
    pub part: u8,
    pub question_number: u16,
    pub content: Option<String>,
    pub options: BTreeMap<String, String>,
    pub audio_url: Option<String>,
    pub audio_start_ms: Option<u32>,
    pub audio_end_ms: Option<u32>,
    pub image_url: Option<String>,
}

impl From<&Question> for ExamQuestionDto {
    fn from(q: &Question) -> Self {
        Self {
            id: q.id,
            group_id: q.group_id,
            part: q.part,
            question_number: q.question_number,
            content: q.content.clone(),
            options: q.options.0.clone(),
            audio_url: q.audio_url.clone(),
            audio_start_ms: q.audio_start_ms,
            audio_end_ms: q.audio_end_ms,
            image_url: q.image_url.clone(),
        }
    }
}

/// Full DTO sent on completed results or admin review screens.
#[derive(Clone, Debug, Serialize)]
pub struct ReviewQuestionDto {
    pub id: u64,
    pub group_id: Option<u64>,
    pub part: u8,
    pub question_number: u16,
    pub content: Option<String>,
    pub options: BTreeMap<String, String>,
    pub correct_option: String,
    pub audio_url: Option<String>,
    pub audio_start_ms: Option<u32>,
    pub audio_end_ms: Option<u32>,
    pub image_url: Option<String>,
    pub transcript: Option<String>,
    pub explanation: Option<String>,
    pub skill_tags: Vec<String>,
}

impl From<&Question> for ReviewQuestionDto {
    fn from(q: &Question) -> Self {
        Self {
            id: q.id,
            group_id: q.group_id,
            part: q.part,
            question_number: q.question_number,
            content: q.content.clone(),
            options: q.options.0.clone(),
            correct_option: q.correct_option.clone(),
            audio_url: q.audio_url.clone(),
            audio_start_ms: q.audio_start_ms,
            audio_end_ms: q.audio_end_ms,
            image_url: q.image_url.clone(),
            transcript: q.transcript.clone(),
            explanation: q.explanation.clone(),
            skill_tags: q
                .skill_tags
                .as_ref()
                .map(|t| t.0.clone())
                .unwrap_or_default(),
        }
    }
}
