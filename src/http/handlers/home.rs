use laravel::head::schema::{Organization, WebSite};
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::{Test, TestStatus};

pub async fn show() -> laravel::Result<Page> {
    let app_url = laravel::config().app.url.clone();

    head::merge(
        Head::new()
            .exact_title("Lexis TOEIC — Thi Thử TOEIC Online Chuẩn 2026 & Chấm Điểm 10–990")
            .description("Nền tảng thi thử TOEIC Listening & Reading 200 câu chuẩn format mới, file nghe đa giọng Anh–Mỹ–Úc–Canada, phân tích kỹ năng yếu và giải thích chi tiết tiếng Việt.")
            .canonical()
            .schema(WebSite::new().name("Lexis TOEIC").url(&app_url))
            .schema(Organization::new().name("Lexis TOEIC").url(&app_url)),
    );

    let featured_tests = Test::query()
        .filter(Test::status.eq(TestStatus::Published))
        .order_by(Test::published_at.desc())
        .limit(6)
        .get()
        .await?;

    let total_tests = Test::query()
        .filter(Test::status.eq(TestStatus::Published))
        .count()
        .await?;

    let total_attempts: u64 = featured_tests
        .iter()
        .map(|t| u64::from(t.attempt_count))
        .sum();

    Ok(inertia::render(
        "Home",
        props! {
            featuredTests => featured_tests,
            stats => json!({
                "total_tests": total_tests,
                "total_attempts": total_attempts,
                "questions_per_test": 200,
                "accents": 4,
            }),
        },
    ))
}
