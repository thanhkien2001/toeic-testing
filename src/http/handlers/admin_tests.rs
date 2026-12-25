use std::collections::BTreeMap;

use laravel::cache;
use laravel::db::Json as DbJson;
use laravel::head::{self, Head, Robots};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::tests::{ImportTestPayload, import_test_json, publish};
use crate::models::{
    AiGenerationRun, AiGenerationStep, AiRunStatus, Question, QuestionGroup, ReviewGroupDto,
    ReviewQuestionDto, Test, TestDifficulty, TestStatus, User,
};
use crate::support::test_validator::validate_for_publish;
use crate::workflows::generate_toeic_test::GenerateToeicTest;

fn default_difficulty() -> String {
    "standard".to_owned()
}

fn default_category() -> String {
    "ets-style-2026".to_owned()
}

#[laravel::input]
#[validate(authenticated)]
pub struct GenerateTestInput {
    #[validate(required, max_length(200))]
    pub theme: String,
    #[serde(default = "default_difficulty")]
    pub difficulty: String,
    #[serde(default = "default_category")]
    pub category: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PublishTestInput {
    #[serde(default)]
    pub strict_200_mode: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateTestInput {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required, max_length(50))]
    pub difficulty: String,
    #[validate(required, max_length(80))]
    pub category: String,
    #[validate(required, max_length(30))]
    pub status: String,
    #[validate(max_length(2000))]
    pub summary: Option<String>,
    #[validate(max_length(255))]
    pub meta_title: Option<String>,
    #[validate(max_length(500))]
    pub meta_description: Option<String>,
    #[validate(min_value(5), max_value(240))]
    pub duration_minutes: u16,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateQuestionInput {
    pub content: Option<String>,
    pub option_a: Option<String>,
    pub option_b: Option<String>,
    pub option_c: Option<String>,
    pub option_d: Option<String>,
    #[validate(required)]
    pub correct_option: String,
    pub transcript: Option<String>,
    pub explanation: Option<String>,
}

fn ensure_reviewer(user: &User) -> laravel::Result<()> {
    if !user.can_manage_tests() {
        return Err(laravel::abort(403));
    }
    Ok(())
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_reviewer(&user)?;

    head::merge(
        Head::new()
            .title("Quản trị Đề thi & AI Pipeline")
            .robots([Robots::NoIndex, Robots::NoFollow]),
    );

    let tests = Test::query()
        .order_by(Test::created_at.desc())
        .get()
        .await?;

    let ai_runs = AiGenerationRun::query()
        .order_by(AiGenerationRun::created_at.desc())
        .limit(20)
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Tests/Index",
        props! {
            tests,
            aiRuns => ai_runs,
        },
    ))
}

pub async fn generate(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<GenerateTestInput>,
) -> laravel::Result<Redirect> {
    ensure_reviewer(&user)?;

    let difficulty = match input.difficulty.as_str() {
        "easy" => TestDifficulty::Easy,
        "hard" => TestDifficulty::Hard,
        _ => TestDifficulty::Standard,
    };

    let slug = format!(
        "de-thi-toeic-ai-{}",
        laravel::str::random(8).to_lowercase()
    );

    let test = create!(Test {
        title: format!("AI Draft — {}", input.theme),
        slug: &slug,
        status: TestStatus::Generating,
        source: "ai_generated",
        category: &input.category,
        difficulty,
        duration_minutes: 120u16,
        total_questions: 200u16,
    })
    .await?;

    let run = create!(AiGenerationRun {
        test_id: test.id,
        status: AiRunStatus::Queued,
        config: json!({
            "theme": input.theme,
            "difficulty": input.difficulty,
            "category": input.category,
        }),
    })
    .await?;

    let _ = GenerateToeicTest {
        run_id: run.id,
        test_id: test.id,
        theme: input.theme,
        difficulty: input.difficulty,
    }
    .start()
    .await?;

    inertia::flash("toast", "Đã khởi chạy AI Workflow sinh đề mới.")?;

    Ok(Redirect::to(format!("/admin/tests/{}/review", test.slug)).status(303))
}

pub async fn import(
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Json<serde_json::Value>> {
    ensure_reviewer(&user)?;

    let payload: ImportTestPayload = request.json()?;
    let test = import_test_json(payload).await?;

    Ok(Json(json!({
        "ok": true,
        "test_id": test.id,
        "slug": test.slug,
        "review_url": format!("/admin/tests/{}/review", test.slug),
    })))
}

pub async fn review(
    Authenticated(user): Authenticated<User>,
    test: Test,
) -> laravel::Result<Page> {
    ensure_reviewer(&user)?;

    head::merge(
        Head::new()
            .title(format!("Duyệt đề — {}", test.title))
            .robots([Robots::NoIndex, Robots::NoFollow]),
    );

    let groups = QuestionGroup::query()
        .filter(QuestionGroup::test_id.eq(test.id))
        .order_by(QuestionGroup::part.asc())
        .order_by(QuestionGroup::order_index.asc())
        .get()
        .await?;

    let questions = Question::query()
        .filter(Question::test_id.eq(test.id))
        .order_by(Question::question_number.asc())
        .get()
        .await?;

    let validation = validate_for_publish(&test, &groups, &questions, false);
    let strict_validation = validate_for_publish(&test, &groups, &questions, true);

    let latest_run = AiGenerationRun::query()
        .filter(AiGenerationRun::test_id.eq(test.id))
        .order_by(AiGenerationRun::created_at.desc())
        .first()
        .await?;

    let steps = if let Some(ref run) = latest_run {
        AiGenerationStep::query()
            .filter(AiGenerationStep::run_id.eq(run.id))
            .order_by(AiGenerationStep::id.asc())
            .get()
            .await?
    } else {
        Vec::new()
    };

    let review_groups: Vec<ReviewGroupDto> = groups.iter().map(ReviewGroupDto::from).collect();
    let review_questions: Vec<ReviewQuestionDto> =
        questions.iter().map(ReviewQuestionDto::from).collect();

    Ok(inertia::render(
        "Admin/Tests/Review",
        props! {
            test,
            groups => review_groups,
            questions => review_questions,
            validation,
            strictValidation => strict_validation,
            latestRun => latest_run,
            steps,
        },
    ))
}

pub async fn publish_test(
    Authenticated(user): Authenticated<User>,
    test: Test,
    Valid(input): Valid<PublishTestInput>,
) -> laravel::Result<Redirect> {
    if !user.is_admin() {
        return Err(laravel::abort(403));
    }

    let (updated, report) = publish(test, input.strict_200_mode).await?;
    if !report.is_valid {
        inertia::flash(
            "error",
            format!(
                "Chưa thể xuất bản: {}",
                report.errors.first().cloned().unwrap_or_default()
            ),
        )?;
        return Ok(Redirect::to(format!("/admin/tests/{}/review", updated.slug)).status(303));
    }

    inertia::flash("toast", "Đã xuất bản đề thi và cập nhật sitemap.xml.")?;
    Ok(Redirect::to(format!("/de-thi-toeic/{}", updated.slug)).status(303))
}

pub async fn run_status(
    Authenticated(user): Authenticated<User>,
    run: AiGenerationRun,
) -> laravel::Result<Json<serde_json::Value>> {
    ensure_reviewer(&user)?;

    let steps = AiGenerationStep::query()
        .filter(AiGenerationStep::run_id.eq(run.id))
        .order_by(AiGenerationStep::id.asc())
        .get()
        .await?;

    Ok(Json(json!({
        "run": run,
        "steps": steps,
    })))
}

pub async fn update_test(
    Authenticated(user): Authenticated<User>,
    mut test: Test,
    Valid(input): Valid<UpdateTestInput>,
) -> laravel::Result<Redirect> {
    ensure_reviewer(&user)?;

    let difficulty = match input.difficulty.as_str() {
        "easy" => TestDifficulty::Easy,
        "hard" => TestDifficulty::Hard,
        _ => TestDifficulty::Standard,
    };

    let status = match input.status.as_str() {
        "draft" => TestStatus::Draft,
        "reviewing" => TestStatus::Reviewing,
        "published" => {
            if !user.is_admin() {
                return Err(laravel::abort(403));
            }
            TestStatus::Published
        }
        "archived" => TestStatus::Archived,
        _ => test.status,
    };

    let next_published_at = if status == TestStatus::Published {
        test.published_at.or_else(|| Some(laravel::now().timestamp()))
    } else {
        test.published_at
    };

    let slug = test.slug.clone();
    update!(test {
        title: input.title.trim(),
        difficulty,
        category: input.category.trim(),
        status,
        summary: input.summary.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()),
        meta_title: input.meta_title.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()),
        meta_description: input.meta_description.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()),
        duration_minutes: input.duration_minutes,
        published_at: next_published_at,
    })
    .await?;

    let _ = cache::forget("seo:sitemap_xml").await;
    inertia::flash("toast", "Đã lưu thông tin bộ đề và cập nhật sitemap.")?;

    Ok(Redirect::to(format!("/admin/tests/{slug}/review")).status(303))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    test: Test,
) -> laravel::Result<Redirect> {
    if !user.is_admin() {
        return Err(laravel::abort(403));
    }

    let title = test.title.clone();
    test.delete().await?;
    let _ = cache::forget("seo:sitemap_xml").await;

    inertia::flash("toast", format!("Đã xóa bộ đề \"{title}\"."))?;
    Ok(Redirect::to("/admin/tests").status(303))
}

pub async fn update_question(
    Authenticated(user): Authenticated<User>,
    mut question: Question,
    Valid(input): Valid<UpdateQuestionInput>,
) -> laravel::Result<Redirect> {
    ensure_reviewer(&user)?;

    let correct = input.correct_option.trim().to_ascii_uppercase();
    let valid_opts: &[&str] = if question.part == 2 {
        &["A", "B", "C"]
    } else {
        &["A", "B", "C", "D"]
    };

    if !valid_opts.contains(&correct.as_str()) {
        inertia::flash(
            "error",
            format!("Đáp án đúng '{}' không hợp lệ cho Part {}.", correct, question.part),
        )?;
        return Ok(Redirect::back().status(303));
    }

    let mut opts = BTreeMap::new();
    opts.insert("A".to_owned(), input.option_a.unwrap_or_default().trim().to_owned());
    opts.insert("B".to_owned(), input.option_b.unwrap_or_default().trim().to_owned());
    opts.insert("C".to_owned(), input.option_c.unwrap_or_default().trim().to_owned());
    if question.part != 2 {
        opts.insert("D".to_owned(), input.option_d.unwrap_or_default().trim().to_owned());
    }

    let qnum = question.question_number;
    let content = input
        .content
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    let transcript = input
        .transcript
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    let explanation = input
        .explanation
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());

    update!(question {
        content,
        options: DbJson(opts),
        correct_option: correct,
        transcript,
        explanation,
    })
    .await?;

    inertia::flash("toast", format!("Đã lưu chỉnh sửa Câu #{qnum}."))?;
    Ok(Redirect::back().status(303))
}
