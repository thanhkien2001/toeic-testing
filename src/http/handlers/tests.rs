use std::collections::BTreeMap;

use laravel::auth::Auth;
use laravel::head::schema::{Breadcrumbs, Faq, Thing};
use laravel::head::{self, Head, Robots};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::attempts::latest_active_attempt;
use crate::models::{Question, Test, TestDifficulty, TestStatus, User, UserAttempt};
use crate::support::guest::guest_hash_from_request;

#[laravel::query]
pub struct TestFilters {
    pub q: Option<String>,
    pub category: Option<String>,
    pub difficulty: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

pub async fn index(
    auth: Auth<User>,
    Query(filters): Query<TestFilters>,
    request: Request,
) -> laravel::Result<Page> {
    let has_active_filter = filters.q.is_some()
        || filters.category.is_some()
        || filters.difficulty.is_some();

    let app_url = laravel::config().app.url.clone();
    let list_url = format!("{}/de-thi-toeic", app_url.trim_end_matches('/'));

    let mut head = Head::new()
        .title("Kho Đề Thi Thử TOEIC 2026 Có Đáp Án & File Nghe")
        .description("Tổng hợp bộ đề thi thử TOEIC Listening & Reading 200 câu chuẩn định dạng mới, hỗ trợ Full Test 120 phút và luyện tập từng Part.")
        .schema(
            Breadcrumbs::new()
                .item("Trang chủ", &app_url)
                .item("Kho đề thi TOEIC", &list_url),
        )
        .schema(
            Thing::new("CollectionPage")
                .set("name", "Kho Đề Thi Thử TOEIC Online 2026")
                .set("url", list_url.as_str())
                .set("inLanguage", "vi"),
        );

    if has_active_filter {
        head = head
            .robots([Robots::NoIndex, Robots::Follow])
            .canonical_url("/de-thi-toeic");
    } else {
        head = head.canonical_with_query(["page"]);
    }
    head::merge(head);

    let mut query = Test::query().filter(Test::status.eq(TestStatus::Published));

    if let Some(ref cat) = filters.category {
        query = query.filter(Test::category.eq(cat.clone()));
    }

    if let Some(ref diff) = filters.difficulty {
        let parsed = match diff.as_str() {
            "easy" => Some(TestDifficulty::Easy),
            "standard" => Some(TestDifficulty::Standard),
            "hard" => Some(TestDifficulty::Hard),
            _ => None,
        };
        if let Some(d) = parsed {
            query = query.filter(Test::difficulty.eq(d));
        }
    }

    let tests = query
        .order_by(Test::published_at.desc())
        .order_by(Test::id.desc())
        .get()
        .await?;

    let filtered: Vec<Test> = if let Some(ref needle) = filters.q {
        let needle_lower = needle.to_lowercase();
        tests
            .into_iter()
            .filter(|t| {
                t.title.to_lowercase().contains(&needle_lower)
                    || t.summary
                        .as_deref()
                        .unwrap_or("")
                        .to_lowercase()
                        .contains(&needle_lower)
            })
            .collect()
    } else {
        tests
    };

    let user = auth.user().await?;
    let guest_hash = guest_hash_from_request(&request);
    let active_attempt = latest_active_attempt(user.as_ref(), guest_hash.as_deref()).await?;

    Ok(inertia::render(
        "Tests/Index",
        props! {
            tests => filtered,
            activeAttempt => active_attempt,
            filters => json!({
                "q": filters.q,
                "category": filters.category,
                "difficulty": filters.difficulty,
            }),
        },
    ))
}

pub async fn show(
    auth: Auth<User>,
    test: Test,
    request: Request,
) -> laravel::Result<Page> {
    let user = auth.user().await?;
    if test.status != TestStatus::Published && !user.as_ref().is_some_and(User::can_manage_tests) {
        return Err(laravel::abort(404));
    }

    let app_url = laravel::config().app.url.clone();
    let page_url = format!("{}/de-thi-toeic/{}", app_url.trim_end_matches('/'), test.slug);

    head::merge(&test);
    head::merge(
        Head::new()
            .schema(
                Breadcrumbs::new()
                    .item("Trang chủ", &app_url)
                    .item("Đề thi thử TOEIC", format!("{}/de-thi-toeic", app_url.trim_end_matches('/')))
                    .item(&test.title, &page_url),
            )
            .schema(
                Thing::new("LearningResource")
                    .set("name", test.title.as_str())
                    .set("url", page_url.as_str())
                    .set("inLanguage", "en")
                    .set("timeRequired", format!("PT{}M", test.duration_minutes))
                    .set("isAccessibleForFree", true),
            )
            .schema(
                Faq::new()
                    .question(
                        "Đề thi thử TOEIC này có tính điểm thang 10–990 không?",
                        "Có. Khi chọn chế độ Full Test 120 phút, hệ thống quy đổi số câu đúng Listening và Reading theo đường cong chuẩn ETS từ 10 đến 990 điểm.",
                    )
                    .question(
                        "Có thể luyện riêng từng Part 1 đến Part 7 không?",
                        "Có. Ở chế độ Practice Mode, bạn tự chọn các Part muốn luyện, tùy chỉnh thời gian và được phép tua audio kèm tốc độ phát.",
                    ),
            ),
    );

    let questions = Question::query()
        .filter(Question::test_id.eq(test.id))
        .get()
        .await?;

    let mut part_counts: BTreeMap<u8, u16> = BTreeMap::new();
    let mut tag_counts: BTreeMap<String, u16> = BTreeMap::new();
    for q in &questions {
        *part_counts.entry(q.part).or_insert(0) += 1;
        if let Some(tags) = &q.skill_tags {
            for tag in &tags.0 {
                *tag_counts.entry(tag.clone()).or_insert(0) += 1;
            }
        }
    }

    let mut top_skills: Vec<(String, u16)> = tag_counts.into_iter().collect();
    top_skills.sort_by_key(|a| std::cmp::Reverse(a.1));
    top_skills.truncate(10);

    let guest_hash = guest_hash_from_request(&request);
    let recent_attempts = if let Some(u) = &user {
        UserAttempt::query()
            .filter(UserAttempt::test_id.eq(test.id) & UserAttempt::user_id.eq(u.id))
            .order_by(UserAttempt::started_at.desc())
            .limit(5)
            .get()
            .await?
    } else if let Some(gh) = guest_hash {
        UserAttempt::query()
            .filter(UserAttempt::test_id.eq(test.id) & UserAttempt::guest_token.eq(gh))
            .order_by(UserAttempt::started_at.desc())
            .limit(5)
            .get()
            .await?
    } else {
        Vec::new()
    };

    Ok(inertia::render(
        "Tests/Show",
        props! {
            test,
            partCounts => part_counts,
            topSkills => top_skills,
            recentAttempts => recent_attempts,
        },
    ))
}
