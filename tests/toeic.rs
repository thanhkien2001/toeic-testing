use app::models::{Question, UserAttempt};
use app::seeders::seed_demo_test;
use app::support::html_sanitizer::sanitize_passage_html;
use app::support::scoring::calculate_toeic_scores;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
fn toeic_scoring_curve_matches_ets_bounds() {
    let (l0, r0, t0, acc0) = calculate_toeic_scores(true, 0, 0, 200);
    assert_eq!((l0, r0, t0, acc0), (Some(5), Some(5), Some(10), 0.0));

    let (l96, r99, t_max, _) = calculate_toeic_scores(true, 96, 99, 200);
    assert_eq!((l96, r99, t_max), (Some(495), Some(495), Some(990)));

    let (pl, pr, pt, pacc) = calculate_toeic_scores(false, 0, 24, 30);
    assert_eq!((pl, pr, pt, pacc), (None, None, None, 80.0));
}

#[laravel::test]
fn html_sanitizer_strips_scripts_and_keeps_tables() {
    let dirty = r#"<p>Hello</p><script>alert(1)</script><table class="toeic-table"><tr><td onclick="evil()">A</td></tr></table>"#;
    let clean = sanitize_passage_html(dirty);
    assert!(!clean.contains("<script>"));
    assert!(!clean.contains("onclick"));
    assert!(clean.contains("<table class=\"toeic-table\">"));
    assert!(clean.contains("<td>A</td>"));
}

#[laravel::test]
async fn home_and_seo_endpoints_respond(app: Application) -> laravel::Result<()> {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home");

    app.get("/robots.txt").await.assert_ok().assert_see("Sitemap:");
    app.get("/sitemap.xml").await.assert_ok().assert_see("<urlset");
    app.get("/huong-dan/cach-tinh-diem-toeic")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Guide/ScoreCalculator");

    Ok(())
}

#[laravel::test]
async fn guest_can_complete_practice_exam_without_leaking_answer_keys(
    app: Application,
) -> laravel::Result<()> {
    seed_demo_test().await?;

    // 1. Start a Practice Mode attempt on Part 5 as a guest
    let start_res = app
        .post("/de-thi-toeic/de-thi-thu-toeic-2026-test-01/start")
        .json(json!({
            "mode": "practice",
            "selected_parts": [5],
            "time_limit_minutes": 15
        }))
        .await;

    start_res.assert_redirect();

    let attempt = UserAttempt::query()
        .order_by(UserAttempt::id.desc())
        .first_or_fail()
        .await?;

    let part5_questions = Question::query()
        .filter(Question::test_id.eq(attempt.test_id) & Question::part.eq(5u8))
        .order_by(Question::question_number.asc())
        .get()
        .await?;
    assert_eq!(part5_questions.len(), 30);

    let total_test_questions = Question::query()
        .filter(Question::test_id.eq(attempt.test_id))
        .count()
        .await?;
    assert_eq!(total_test_questions, 200);

    // 2. Open exam room with guest cookie — verify answer key, transcript, explanation are NOT leaked
    let take_res = app
        .get(format!("/attempts/{}", attempt.id))
        .with_cookies_from(&start_res)
        .await;

    take_res
        .assert_ok()
        .assert_inertia()
        .component("Exam/Take")
        .has("questions")
        .each("questions", |q| {
            q.missing("correct_option")
                .missing("transcript")
                .missing("explanation")
                .etc()
        });

    // 3. Auto-save answers via PATCH
    let first_q = &part5_questions[0];
    app.patch(format!("/attempts/{}/progress", attempt.id))
        .with_cookies_from(&start_res)
        .json(json!({
            "answers": [{
                "question_id": first_q.id,
                "selected_option": first_q.correct_option,
                "is_flagged": true
            }],
            "audio_position_ms": 12000
        }))
        .await
        .assert_ok()
        .assert_json_path("ok", true);

    // 4. Submit exam & verify result page reveals answers and explanations
    let submit_res = app
        .post(format!("/attempts/{}/submit", attempt.id))
        .with_cookies_from(&start_res)
        .json(json!({ "answers": [] }))
        .await;
    submit_res.assert_ok();

    let result_res = app
        .get(format!("/ket-qua/{}", attempt.id))
        .with_cookies_from(&start_res)
        .await;

    result_res
        .assert_ok()
        .assert_inertia()
        .component("Exam/Result")
        .has("skillWeaknesses")
        .first("questions", |q| {
            q.has("correct_option").has("explanation").etc()
        });

    Ok(())
}

#[laravel::test]
async fn guest_resume_claim_target_score_and_admin_authorization(
    app: Application,
) -> laravel::Result<()> {
    seed_demo_test().await?;

    // 1. Guest starts an exam -> Home exposes activeAttempt for resume banner
    let start_res = app
        .post("/de-thi-toeic/de-thi-thu-toeic-2026-test-01/start")
        .json(json!({
            "mode": "practice",
            "selected_parts": [5],
            "time_limit_minutes": 20
        }))
        .await;
    start_res.assert_redirect();

    app.get("/")
        .with_cookies_from(&start_res)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .has("activeAttempt");

    // 2. Guest registers -> claims attempt, visits History, updates target score via PATCH
    let reg_res = app
        .post("/register")
        .with_cookies_from(&start_res)
        .json(json!({
            "name": "Tester Retention",
            "email": "retention@example.com",
            "password": "Password123!",
            "target_score": 700
        }))
        .await;
    reg_res.assert_redirect();

    app.get("/tai-khoan/lich-su")
        .with_cookies_from(&reg_res)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Account/History")
        .has("attempts")
        .has("recommendedTests")
        .has("activeAttempt");

    let patch_res = app
        .patch("/tai-khoan/muc-tieu")
        .with_cookies_from(&reg_res)
        .json(json!({ "target_score": 860 }))
        .await;
    patch_res.assert_redirect();

    app.get("/tai-khoan/lich-su")
        .with_cookies_from(&reg_res)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("targetScore", 860);

    // 3. Regular user cannot access /admin/tests (403 Forbidden)
    app.get("/admin/tests")
        .with_cookies_from(&reg_res)
        .await
        .assert_status(403);

    Ok(())
}

#[laravel::test]
async fn admin_control_center_manages_dashboard_users_tests_questions_and_reports(
    app: Application,
) -> laravel::Result<()> {
    use app::models::{QuestionReport, ReportStatus, User, UserRole};

    seed_demo_test().await?;

    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    let q101 = Question::query()
        .filter(Question::question_number.eq(101u16))
        .first_or_fail()
        .await?;

    // 1. Regular user is blocked from all admin control center routes
    app.get("/admin").acting_as(&member).await.assert_status(403);
    app.get("/admin/users")
        .acting_as(&member)
        .await
        .assert_status(403);
    app.get("/admin/reports")
        .acting_as(&member)
        .await
        .assert_status(403);

    // 2. Member submits a question report
    app.post(format!("/questions/{}/report", q101.id))
        .acting_as(&member)
        .json(json!({
            "reason": "explanation",
            "message": "Nên bổ sung thêm ví dụ cho giới từ by."
        }))
        .await
        .assert_ok()
        .assert_json_path("ok", true);

    let report = QuestionReport::query()
        .order_by(QuestionReport::id.desc())
        .first_or_fail()
        .await?;
    assert_eq!(report.status, ReportStatus::Open);

    // 3. Admin views dashboard, users, reports
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Dashboard")
        .has("kpis")
        .has("dailyActivity");

    app.get("/admin/users")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Users/Index")
        .has("users");

    app.get("/admin/reports")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Reports/Index")
        .has("reports");

    // 4. Admin updates member role -> Reviewer
    app.patch(format!("/admin/users/{}/role", member.id))
        .acting_as(&admin)
        .json(json!({ "role": "reviewer" }))
        .await
        .assert_redirect();

    let updated_member = User::find_or_fail(member.id).await?;
    assert_eq!(updated_member.role, UserRole::Reviewer);

    // 5. Admin edits a test metadata & hot-edits Q101 explanation
    app.patch("/admin/tests/de-thi-thu-toeic-2026-test-01")
        .acting_as(&admin)
        .json(json!({
            "title": "Đề Thi Thử TOEIC 2026 — Bản Full 200 Câu Số 01",
            "difficulty": "standard",
            "category": "ets-style-2026",
            "status": "published",
            "duration_minutes": 120,
            "summary": "Cập nhật tóm tắt chuẩn SEO."
        }))
        .await
        .assert_redirect();

    app.patch(format!("/admin/questions/{}", q101.id))
        .acting_as(&admin)
        .json(json!({
            "content": q101.content,
            "option_a": q101.options.0.get("A"),
            "option_b": q101.options.0.get("B"),
            "option_c": q101.options.0.get("C"),
            "option_d": q101.options.0.get("D"),
            "correct_option": q101.correct_option,
            "explanation": "Giải thích đã được Admin cập nhật rõ hơn."
        }))
        .await
        .assert_redirect();

    let updated_q101 = Question::find_or_fail(q101.id).await?;
    assert_eq!(
        updated_q101.explanation.as_deref(),
        Some("Giải thích đã được Admin cập nhật rõ hơn.")
    );

    // 6. Admin resolves the question report
    app.patch(format!("/admin/reports/{}", report.id))
        .acting_as(&admin)
        .json(json!({
            "status": "resolved",
            "admin_note": "Đã bổ sung giải thích chi tiết."
        }))
        .await
        .assert_redirect();

    let resolved = QuestionReport::find_or_fail(report.id).await?;
    assert_eq!(resolved.status, ReportStatus::Resolved);

    Ok(())
}

#[laravel::test]
fn article_renderer_builds_vietnamese_slugs_toc_and_sanitizes_xss() {
    use app::support::article_renderer::{render_article, slugify_vi};

    assert_eq!(
        slugify_vi("Mẹo Làm Part 5 TOEIC — Tránh Bẫy Đối Chiếu!"),
        "meo-lam-part-5-toeic-tranh-bay-doi-chieu"
    );

    let md = "## Mẹo đọc nhanh\n\nNội dung **quan trọng** có [link](/luyen-tap/part-5).\n\n### Bẫy giới từ\n\n<script>alert(1)</script>";
    let rendered = render_article(md);
    assert_eq!(rendered.toc.len(), 2);
    assert_eq!(rendered.toc[0].id, "meo-doc-nhanh");
    assert_eq!(rendered.toc[1].level, 3);
    assert!(rendered.html.contains("<h2 id=\"meo-doc-nhanh\">"));
    assert!(rendered.html.contains("<strong>quan trọng</strong>"));
    assert!(rendered.html.contains("href=\"/luyen-tap/part-5\""));
    assert!(!rendered.html.contains("<script>"));
}

fn app_with_seo_env() -> Application {
    app::testing::configure()
        .with_envs([
            ("GA4_MEASUREMENT_ID", "G-LEXISTEST99"),
            ("GOOGLE_SITE_VERIFICATION", "gsc-verify-token-xyz"),
            ("BING_SITE_VERIFICATION", "bing-verify-token-abc"),
        ])
        .create()
}

#[laravel::test(app = app_with_seo_env)]
async fn seo_blog_and_analytics_verification_tags_work_end_to_end(
    app: Application,
) -> laravel::Result<()> {
    use app::models::{Post, PostStatus, User};

    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    // 1. Verification meta tags & GA4 shared props render from env
    app.get("/")
        .await
        .assert_ok()
        .assert_head()
        .meta("google-site-verification", "gsc-verify-token-xyz")
        .meta("msvalidate.01", "bing-verify-token-abc");

    app.get("/")
        .await
        .assert_ok()
        .assert_see("https://www.googletagmanager.com/gtag/js?id=G-LEXISTEST99")
        .assert_inertia()
        .equals("analytics.ga4_id", "G-LEXISTEST99");

    // 2. Regular member cannot access /admin/posts
    app.get("/admin/posts")
        .acting_as(&member)
        .await
        .assert_status(403);

    // 3. Admin creates a published SEO article with Vietnamese title -> auto slug + sitemap
    app.post("/admin/posts")
        .acting_as(&admin)
        .json(json!({
            "title": "Kinh nghiệm thi TOEIC trên máy tính IIG 2026",
            "category": "meo-thi",
            "excerpt": "Hướng dẫn chi tiết thao tác thi TOEIC trên máy tính.",
            "body": "## Quy trình phòng thi\n\nKiểm tra tai nghe trước khi làm bài.\n\n### Lưu ý phần đọc\n\nDùng chức năng đánh dấu câu khó.",
            "cta_label": "Thi thử Full Test ngay",
            "cta_url": "/de-thi-toeic",
            "status": "published"
        }))
        .await
        .assert_redirect();

    let post = Post::query()
        .filter(Post::slug.eq("kinh-nghiem-thi-toeic-tren-may-tinh-iig-2026"))
        .first_or_fail()
        .await?;
    assert_eq!(post.status, PostStatus::Published);

    // 4. Public hub, article detail (Article + BreadcrumbList schema), and sitemap.xml
    app.get("/cam-nang")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Blog/Index")
        .has("posts");

    app.get(format!("/cam-nang/{}", post.slug))
        .await
        .assert_ok()
        .assert_head()
        .schema("Article")
        .schema("BreadcrumbList");

    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_see("/cam-nang/kinh-nghiem-thi-toeic-tren-may-tinh-iig-2026");

    // 5. Updating to Draft hides article from public (404), Admin can still preview & delete
    app.patch(format!("/admin/posts/{}", post.slug))
        .acting_as(&admin)
        .json(json!({
            "title": post.title,
            "slug": post.slug,
            "category": "meo-thi",
            "body": post.body,
            "status": "draft"
        }))
        .await
        .assert_redirect();

    app.get(format!("/cam-nang/{}", post.slug))
        .await
        .assert_status(404);

    app.get(format!("/cam-nang/{}", post.slug))
        .acting_as(&admin)
        .await
        .assert_ok();

    app.delete(format!("/admin/posts/{}", post.slug))
        .acting_as(&admin)
        .await
        .assert_redirect();

    assert!(Post::find(post.id).await?.is_none());

    Ok(())
}
