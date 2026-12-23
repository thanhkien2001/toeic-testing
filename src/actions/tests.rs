use std::collections::BTreeMap;

use laravel::cache;
use laravel::db::{self, Json};
use laravel::model::{create, update};
use laravel::validation::Validate;
use serde::Deserialize;

use crate::models::{PassageItem, Question, QuestionGroup, Test, TestDifficulty, TestStatus};
use crate::support::html_sanitizer::sanitize_passages;
use crate::support::test_validator::{ValidationReport, validate_for_publish};

#[derive(Debug, Deserialize, Validate)]
pub struct ImportTestPayload {
    pub title: String,
    pub slug: String,
    pub category: Option<String>,
    pub difficulty: Option<TestDifficulty>,
    pub tags: Option<Vec<String>>,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    pub summary: Option<String>,
    pub thumbnail_url: Option<String>,
    pub full_audio_url: Option<String>,
    pub full_audio_duration_ms: Option<u32>,
    pub duration_minutes: Option<u16>,
    pub parts: Vec<ImportPartPayload>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ImportPartPayload {
    pub part: u8,
    #[serde(default)]
    pub questions: Vec<ImportQuestionPayload>,
    #[serde(default)]
    pub groups: Vec<ImportGroupPayload>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ImportGroupPayload {
    pub order_index: u16,
    pub audio_url: Option<String>,
    pub audio_start_ms: Option<u32>,
    pub audio_end_ms: Option<u32>,
    pub speaker_count: Option<u8>,
    #[serde(default)]
    pub has_graphic: bool,
    pub transcript: Option<String>,
    #[serde(default)]
    pub passages: Vec<PassageItem>,
    pub questions: Vec<ImportQuestionPayload>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ImportQuestionPayload {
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
    pub skill_tags: Option<Vec<String>>,
}

pub async fn import_test_json(payload: ImportTestPayload) -> laravel::Result<Test> {
    let test = db::transaction(async |_tx| {
        let total_questions: u16 = payload
            .parts
            .iter()
            .map(|p| {
                p.questions.len() + p.groups.iter().map(|g| g.questions.len()).sum::<usize>()
            })
            .sum::<usize>() as u16;

        let test = create!(Test {
            title: &payload.title,
            slug: &payload.slug,
            status: TestStatus::Reviewing,
            source: "ai_generated",
            category: payload.category.as_deref().unwrap_or("ets-style-2026"),
            difficulty: payload.difficulty.unwrap_or(TestDifficulty::Standard),
            tags: payload.tags.map(Json),
            meta_title: payload.meta_title,
            meta_description: payload.meta_description,
            summary: payload.summary,
            thumbnail_url: payload.thumbnail_url,
            full_audio_url: payload.full_audio_url,
            full_audio_duration_ms: payload.full_audio_duration_ms,
            duration_minutes: payload.duration_minutes.unwrap_or(120),
            total_questions,
        })
        .await?;

        for part_block in payload.parts {
            for q in part_block.questions {
                create!(Question {
                    test_id: test.id,
                    group_id: None::<u64>,
                    part: part_block.part,
                    question_number: q.question_number,
                    content: q.content,
                    options: Json(q.options),
                    correct_option: q.correct_option.to_ascii_uppercase(),
                    audio_url: q.audio_url,
                    audio_start_ms: q.audio_start_ms,
                    audio_end_ms: q.audio_end_ms,
                    image_url: q.image_url,
                    transcript: q.transcript,
                    explanation: q.explanation,
                    skill_tags: q.skill_tags.map(Json),
                })
                .await?;
            }

            for g in part_block.groups {
                let sanitized = if g.passages.is_empty() {
                    None
                } else {
                    Some(Json(sanitize_passages(g.passages)))
                };

                let group = create!(QuestionGroup {
                    test_id: test.id,
                    part: part_block.part,
                    order_index: g.order_index,
                    audio_url: g.audio_url,
                    audio_start_ms: g.audio_start_ms,
                    audio_end_ms: g.audio_end_ms,
                    speaker_count: g.speaker_count,
                    has_graphic: g.has_graphic,
                    transcript: g.transcript,
                    passages: sanitized,
                })
                .await?;

                for q in g.questions {
                    create!(Question {
                        test_id: test.id,
                        group_id: Some(group.id),
                        part: part_block.part,
                        question_number: q.question_number,
                        content: q.content,
                        options: Json(q.options),
                        correct_option: q.correct_option.to_ascii_uppercase(),
                        audio_url: q.audio_url,
                        audio_start_ms: q.audio_start_ms,
                        audio_end_ms: q.audio_end_ms,
                        image_url: q.image_url,
                        transcript: q.transcript,
                        explanation: q.explanation,
                        skill_tags: q.skill_tags.map(Json),
                    })
                    .await?;
                }
            }
        }

        Ok(test)
    })
    .await?;

    Ok(test)
}

pub async fn publish(
    mut test: Test,
    strict_200_mode: bool,
) -> laravel::Result<(Test, ValidationReport)> {
    let groups = QuestionGroup::query()
        .filter(QuestionGroup::test_id.eq(test.id))
        .get()
        .await?;

    let questions = Question::query()
        .filter(Question::test_id.eq(test.id))
        .order_by(Question::question_number.asc())
        .get()
        .await?;

    let report = validate_for_publish(&test, &groups, &questions, strict_200_mode);
    if !report.is_valid {
        return Ok((test, report));
    }

    update!(test {
        status: TestStatus::Published,
        total_questions: questions.len() as u16,
        published_at: Some(laravel::now().timestamp()),
    })
    .await?;

    let _ = cache::forget("seo:sitemap_xml").await;

    Ok((test, report))
}
