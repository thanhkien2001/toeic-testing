use laravel::db::Json;
use laravel::model::create;

use crate::actions::tests::{ImportTestPayload, import_test_json, publish};
use crate::models::{Test, TestDifficulty, TestStatus, User, UserRole};

const FULL_TEST_01_JSON: &str = include_str!("../data/toeic_2026_full_test_01.json");

pub async fn run() -> laravel::Result<()> {
    if User::query()
        .filter(User::email.eq("admin@banthi.vn"))
        .first()
        .await?
        .is_none()
    {
        let _ = create!(User {
            name: "Quản trị BảnThi",
            email: "admin@banthi.vn",
            password: "password123",
            role: UserRole::Admin,
            target_score: 900u16,
            email_verified_at: Some(laravel::now().timestamp()),
        })
        .await?;
    }

    seed_demo_test().await?;
    Ok(())
}

pub async fn seed_demo_test() -> laravel::Result<()> {
    let slug = "de-thi-thu-toeic-2026-test-01";

    if let Some(existing) = Test::query().filter(Test::slug.eq(slug)).first().await? {
        if existing.total_questions == 200 && existing.status == TestStatus::Published {
            return Ok(());
        }
        existing.delete().await?;
    }

    let payload: ImportTestPayload = serde_json::from_str(FULL_TEST_01_JSON)
        .map_err(|e| laravel::abort_with(500, format!("Lỗi parse JSON đề 200 câu: {e}")))?;

    let test = import_test_json(payload).await?;
    let (_published, report) = publish(test, true).await?;

    if !report.is_valid {
        return Err(laravel::abort_with(
            500,
            format!("Đề 200 câu không đạt Validator: {:?}", report.errors),
        ));
    }

    let slug2 = "de-thi-thu-toeic-2026-test-02";
    if Test::query().filter(Test::slug.eq(slug2)).first().await?.is_none() {
        let _ = create!(Test {
            title: "Đề Thi Thử TOEIC 2026 — Bản Số 02 (Logistics & Công Nghệ)".to_owned(),
            slug: slug2.to_owned(),
            status: TestStatus::Draft,
            source: "ai_generated".to_owned(),
            category: "business-tech".to_owned(),
            difficulty: TestDifficulty::Hard,
            tags: Some(Json(vec![
                "2026".into(),
                "hard".into(),
                "logistics".into(),
                "ai-draft".into(),
            ])),
            meta_title: Some("Thi Thử TOEIC 2026 Bản Số 02 — Mức Khó 800+".to_owned()),
            meta_description: Some(
                "Bộ đề thi thử TOEIC nâng cao chuyên sâu chủ đề chuỗi cung ứng, phần mềm doanh nghiệp và các bài đọc ba Part 7."
                    .to_owned(),
            ),
            summary: Some(
                "Đang ở trạng thái Draft trong AI Studio chờ sinh 200 câu tiếp theo."
                    .to_owned(),
            ),
            duration_minutes: 120u16,
            total_questions: 0u16,
            published_at: None::<laravel::time::Timestamp>,
        })
        .await?;
    }

    Ok(())
}
