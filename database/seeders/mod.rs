use std::path::PathBuf;

use laravel::model::create;

use crate::actions::tests::{ImportTestPayload, import_test_json, publish};
use crate::models::{Test, TestStatus, User, UserRole};

pub mod posts;

const FULL_TEST_01_JSON: &str = include_str!("../data/toeic_2026_full_test_01.json");

pub async fn run() -> laravel::Result<()> {
    if User::query()
        .filter(User::email.eq("admin@banthi.vn"))
        .first()
        .await?
        .is_none()
    {
        let _ = create!(User {
            name: "Quản trị Lexis",
            email: "admin@banthi.vn",
            password: "password123",
            role: UserRole::Admin,
            target_score: 900u16,
            email_verified_at: Some(laravel::now().timestamp()),
        })
        .await?;
    }

    seed_all_tests_from_disk().await?;
    posts::seed_seo_posts().await?;
    Ok(())
}

/// Fast single-test seeder used by automated feature tests.
pub async fn seed_demo_test() -> laravel::Result<()> {
    let payload: ImportTestPayload = serde_json::from_str(FULL_TEST_01_JSON)
        .map_err(|e| laravel::abort_with(500, format!("Lỗi parse JSON đề 01: {e}")))?;
    upsert_and_publish_test(payload).await
}

/// Scans `database/data/toeic_2026_full_test_*.json`, strictly validates 200 questions each,
/// and publishes every test into the database.
pub async fn seed_all_tests_from_disk() -> laravel::Result<()> {
    let data_dir = PathBuf::from("database/data");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&data_dir)
        .map_err(|e| laravel::abort_with(500, format!("Không đọc được thư mục database/data: {e}")))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("toeic_2026_full_test_") && n.ends_with(".json"))
        })
        .collect();

    files.sort();

    if files.is_empty() {
        return seed_demo_test().await;
    }

    for path in files {
        let raw = std::fs::read_to_string(&path).map_err(|e| {
            laravel::abort_with(500, format!("Không đọc được tệp {}: {e}", path.display()))
        })?;
        let payload: ImportTestPayload = serde_json::from_str(&raw).map_err(|e| {
            laravel::abort_with(500, format!("Lỗi parse JSON {}: {e}", path.display()))
        })?;
        upsert_and_publish_test(payload).await?;
    }

    Ok(())
}

async fn upsert_and_publish_test(payload: ImportTestPayload) -> laravel::Result<()> {
    let slug = payload.slug.clone();
    let expected_audio = payload.full_audio_url.clone();

    if let Some(existing) = Test::query().filter(Test::slug.eq(slug.as_str())).first().await? {
        if existing.total_questions == 200
            && existing.status == TestStatus::Published
            && existing.full_audio_url == expected_audio
        {
            return Ok(());
        }
        existing.delete().await?;
    }

    let test = import_test_json(payload).await?;
    let (_published, report) = publish(test, true).await?;

    if !report.is_valid {
        return Err(laravel::abort_with(
            500,
            format!("Đề '{slug}' không đạt Validator 200 câu: {:?}", report.errors),
        ));
    }

    Ok(())
}
