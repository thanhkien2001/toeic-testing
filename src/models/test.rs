use laravel::db::Json;
use laravel::head::{Head, OgImage, OgType};
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{AiGenerationRun, Question, QuestionGroup, UserAttempt};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TestStatus {
    Draft,
    Generating,
    Reviewing,
    Published,
    Archived,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TestDifficulty {
    Easy,
    Standard,
    Hard,
}

#[model(route_key = "slug")]
pub struct Test {
    pub id: u64,
    pub title: String,
    pub slug: String,
    #[default]
    pub status: TestStatus,
    #[default]
    pub source: String,
    #[default]
    pub category: String,
    #[default]
    pub difficulty: TestDifficulty,
    pub tags: Option<Json<Vec<String>>>,

    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    pub summary: Option<String>,
    pub thumbnail_url: Option<String>,

    pub full_audio_url: Option<String>,
    pub full_audio_duration_ms: Option<u32>,
    #[default]
    pub duration_minutes: u16,
    #[default]
    pub total_questions: u16,
    #[default]
    pub attempt_count: u32,

    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub question_groups: HasMany<QuestionGroup>,
    #[has_many]
    pub questions: HasMany<Question>,
    #[has_many]
    pub attempts: HasMany<UserAttempt>,
    #[has_many]
    pub ai_runs: HasMany<AiGenerationRun>,
}

impl From<&Test> for Head {
    fn from(test: &Test) -> Self {
        let title = test.meta_title.as_deref().unwrap_or(&test.title);
        let description = test
            .meta_description
            .as_deref()
            .or(test.summary.as_deref())
            .unwrap_or("Thi thử TOEIC chuẩn định dạng mới 200 câu trong 120 phút, chấm điểm 10–990 và giải thích chi tiết tiếng Việt.");

        let mut head = if title.chars().count() > 55 {
            Head::new().exact_title(title)
        } else {
            Head::new().title(title)
        }
        .description(description)
        .canonical()
        .og_type(OgType::Article);

        if let Some(thumb) = &test.thumbnail_url {
            head = head.og_image(OgImage::new(thumb).alt(&test.title).size(1200, 630));
        }

        if test.status != TestStatus::Published {
            head = head.hidden_from_robots();
        }

        head
    }
}

#[factory(Test)]
pub struct TestFactory;

impl TestFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Test> {
        let title = format!("Đề Thi Thử TOEIC 2026 — {}", fake.words(2));
        let slug = format!("de-thi-thu-toeic-{}", laravel::str::random(8).to_lowercase());

        create!(Test {
            title: &title,
            slug: &slug,
            status: TestStatus::Published,
            source: "ai_generated",
            category: "ets-style-2026",
            difficulty: TestDifficulty::Standard,
            tags: Some(Json(vec!["2026".to_owned(), "new-format".to_owned()])),
            meta_title: Some(format!("{title} — Có Đáp Án & Giải Thích")),
            meta_description: Some(
                "Đề thi thử TOEIC 200 câu chuẩn format mới 120 phút kèm audio đa giọng và giải thích chi tiết."
                    .to_owned(),
            ),
            summary: Some(
                "Bộ đề mô phỏng sát format TOEIC quốc tế với ngữ cảnh văn phòng, thương mại và dịch vụ."
                    .to_owned(),
            ),
            duration_minutes: 120u16,
            total_questions: 200u16,
            published_at: Some(laravel::now()),
        })
    }

    pub fn draft(self) -> Self {
        self.state(|t, _| t.status(TestStatus::Draft).published_at(None::<Timestamp>))
    }
}
