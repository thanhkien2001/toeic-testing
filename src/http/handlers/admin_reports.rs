use laravel::auth::Auth;
use laravel::head::{self, Head, Robots};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Question, QuestionReport, ReportStatus, User};

#[laravel::query]
pub struct ReportFilters {
    pub status: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct StoreReportInput {
    #[validate(required, max_length(50))]
    pub reason: String,
    #[validate(max_length(1000))]
    pub message: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateReportInput {
    #[validate(required)]
    pub status: String,
    #[validate(max_length(1000))]
    pub admin_note: Option<String>,
}

pub async fn store(
    auth: Auth<User>,
    question: Question,
    Valid(input): Valid<StoreReportInput>,
) -> laravel::Result<Json<serde_json::Value>> {
    let user = auth.user().await?;
    let clean_reason = match input.reason.as_str() {
        "wrong_answer" | "audio_issue" | "typo" | "explanation" | "other" => input.reason,
        _ => "other".to_owned(),
    };
    let clean_msg = input
        .message
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());

    let report = create!(QuestionReport {
        test_id: question.test_id,
        question_id: question.id,
        user_id: user.map(|u| u.id),
        reason: &clean_reason,
        message: clean_msg,
        status: ReportStatus::Open,
    })
    .await?;

    Ok(Json(json!({
        "ok": true,
        "report_id": report.id,
    })))
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Page> {
    if !user.can_manage_tests() {
        return Err(laravel::abort(403));
    }

    head::merge(
        Head::new()
            .title("Hộp thư báo lỗi câu hỏi")
            .robots([Robots::NoIndex, Robots::NoFollow]),
    );

    let active_status = filters.status.as_deref().unwrap_or("open");

    let mut query = QuestionReport::query()
        .with(QuestionReport::test)
        .with(QuestionReport::question)
        .with(QuestionReport::user);

    match active_status {
        "resolved" => query = query.filter(QuestionReport::status.eq(ReportStatus::Resolved)),
        "dismissed" => query = query.filter(QuestionReport::status.eq(ReportStatus::Dismissed)),
        "all" => {}
        _ => query = query.filter(QuestionReport::status.eq(ReportStatus::Open)),
    }

    let reports = query
        .order_by(QuestionReport::created_at.desc())
        .limit(100)
        .get()
        .await?;

    let counts = json!({
        "open": QuestionReport::query().filter(QuestionReport::status.eq(ReportStatus::Open)).count().await?,
        "resolved": QuestionReport::query().filter(QuestionReport::status.eq(ReportStatus::Resolved)).count().await?,
        "dismissed": QuestionReport::query().filter(QuestionReport::status.eq(ReportStatus::Dismissed)).count().await?,
    });

    let rows: Vec<serde_json::Value> = reports
        .into_iter()
        .map(|r| {
            let test_slug = r.test.try_loaded().map(|t| t.slug.clone()).unwrap_or_default();
            let test_title = r
                .test
                .try_loaded()
                .map(|t| t.title.clone())
                .unwrap_or_else(|| format!("Đề #{}", r.test_id));
            let question_number = r.question.try_loaded().map(|q| q.question_number).unwrap_or(0);
            let part = r.question.try_loaded().map(|q| q.part).unwrap_or(0);
            let question_preview = r
                .question
                .try_loaded()
                .and_then(|q| q.content.clone())
                .unwrap_or_default();
            let reporter = r
                .user
                .try_loaded()
                .and_then(|opt| opt.as_ref())
                .map(|u| format!("{} ({})", u.name, u.email))
                .unwrap_or_else(|| "Khách vãng lai".to_owned());

            json!({
                "id": r.id,
                "reason": r.reason,
                "message": r.message,
                "status": r.status,
                "admin_note": r.admin_note,
                "test_slug": test_slug,
                "test_title": test_title,
                "question_id": r.question_id,
                "question_number": question_number,
                "part": part,
                "question_preview": question_preview,
                "reporter": reporter,
                "created_at": r.created_at.format("%d/%m/%Y %H:%M"),
            })
        })
        .collect();

    Ok(inertia::render(
        "Admin/Reports/Index",
        props! {
            reports => rows,
            counts,
            activeStatus => active_status,
        },
    ))
}

pub async fn update_status(
    Authenticated(user): Authenticated<User>,
    mut report: QuestionReport,
    Valid(input): Valid<UpdateReportInput>,
) -> laravel::Result<Redirect> {
    if !user.can_manage_tests() {
        return Err(laravel::abort(403));
    }

    let next_status = match input.status.as_str() {
        "resolved" => ReportStatus::Resolved,
        "dismissed" => ReportStatus::Dismissed,
        "open" => ReportStatus::Open,
        _ => {
            inertia::flash("error", "Trạng thái báo lỗi không hợp lệ.")?;
            return Ok(Redirect::to("/admin/reports").status(303));
        }
    };

    let note = input
        .admin_note
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());

    update!(report {
        status: next_status,
        admin_note: note,
    })
    .await?;

    inertia::flash("toast", "Đã cập nhật trạng thái báo lỗi.")?;
    Ok(Redirect::back().status(303))
}
