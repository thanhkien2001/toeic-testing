use laravel::auth::Auth;
use laravel::head::schema::{Organization, WebSite};
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::attempts::latest_active_attempt;
use crate::models::{Test, TestStatus, User};
use crate::support::guest::guest_hash_from_request;

pub async fn show(auth: Auth<User>, request: Request) -> laravel::Result<Page> {
    let app_url = laravel::config().app.url.clone();

    head::merge(
        Head::new()
            .exact_title("Lexis TOEIC — Thi Thử TOEIC Online Chuẩn 2026 & Chấm Điểm 10–990")
            .description("Nền tảng thi thử TOEIC Listening & Reading 200 câu chuẩn format mới, file nghe đa giọng Anh–Mỹ–Úc–Canada, phân tích kỹ năng yếu và giải thích chi tiết tiếng Việt.")
            .canonical()
            .schema(WebSite::new().name("Lexis TOEIC").url(&app_url))
            .schema(Organization::new().name("Lexis TOEIC").url(&app_url)),
    );

    let all_published = Test::query()
        .filter(Test::status.eq(TestStatus::Published))
        .order_by(Test::published_at.desc())
        .order_by(Test::id.desc())
        .get()
        .await?;

    let total_tests = all_published.len() as u64;
    let total_attempts: u64 = all_published.iter().map(|t| u64::from(t.attempt_count)).sum();
    let featured_tests: Vec<Test> = all_published.into_iter().take(6).collect();

    let user = auth.user().await?;
    let guest_hash = guest_hash_from_request(&request);
    let active_attempt = latest_active_attempt(user.as_ref(), guest_hash.as_deref()).await?;

    Ok(inertia::render(
        "Home",
        props! {
            featuredTests => featured_tests,
            activeAttempt => active_attempt,
            stats => json!({
                "total_tests": total_tests,
                "total_attempts": total_attempts,
                "questions_per_test": 200,
                "accents": 4,
            }),
        },
    ))
}
