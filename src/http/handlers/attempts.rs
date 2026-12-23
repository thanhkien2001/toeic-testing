use std::collections::BTreeMap;

use laravel::auth::Auth;
use laravel::head::{self, Head, Robots};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::actions::attempts::{AnswerInput, save_progress, start_attempt, submit_attempt};
use crate::models::{
    AttemptMode, AttemptStatus, ExamGroupDto, ExamQuestionDto, Question, QuestionGroup, Test, User,
    UserAnswer, UserAttempt,
};
use crate::support::guest::{ensure_guest_identity, guest_hash_from_request};

#[laravel::input]
#[validate(anyone)]
pub struct StartAttemptInput {
    #[serde(default = "default_mode")]
    pub mode: String,
    #[serde(default)]
    pub selected_parts: Vec<u8>,
    pub time_limit_minutes: Option<u16>,
}

fn default_mode() -> String {
    "full".to_owned()
}

#[laravel::input]
#[validate(anyone)]
pub struct SaveProgressInput {
    #[serde(default)]
    pub answers: Vec<AnswerInputPayload>,
    pub audio_position_ms: Option<u32>,
}

#[laravel::input]
#[derive(Debug, Clone)]
pub struct AnswerInputPayload {
    pub question_id: u64,
    pub selected_option: Option<String>,
    #[serde(default)]
    pub is_flagged: bool,
}

impl From<AnswerInputPayload> for AnswerInput {
    fn from(value: AnswerInputPayload) -> Self {
        Self {
            question_id: value.question_id,
            selected_option: value.selected_option,
            is_flagged: value.is_flagged,
        }
    }
}

pub async fn store(
    auth: Auth<User>,
    test: Test,
    valid_req: ValidRequest<StartAttemptInput>,
) -> laravel::Result<Response> {
    let (input, request) = valid_req.into_parts();
    let user = auth.user().await?;
    let (guest_hash, maybe_cookie) = if user.is_some() {
        (None, None)
    } else {
        let (h, c) = ensure_guest_identity(&request);
        (Some(h), c)
    };

    let mode = if input.mode.eq_ignore_ascii_case("practice") {
        AttemptMode::Practice
    } else {
        AttemptMode::Full
    };

    let attempt = start_attempt(
        &test,
        user.as_ref(),
        guest_hash,
        mode,
        input.selected_parts,
        input.time_limit_minutes,
    )
    .await?;

    let mut response = Redirect::to(format!("/attempts/{}", attempt.id)).into_response();
    if let Some(cookie) = maybe_cookie {
        response = response.with_cookie(cookie);
    }

    Ok(response)
}

pub async fn show(
    auth: Auth<User>,
    attempt: UserAttempt,
    request: Request,
) -> laravel::Result<Response> {
    let user = auth.user().await?;
    let guest_hash = guest_hash_from_request(&request);
    if !attempt.is_owned_by(user.as_ref(), guest_hash.as_deref()) {
        return Err(laravel::abort(404));
    }

    if attempt.status == AttemptStatus::Completed {
        return Ok(Redirect::to(format!("/ket-qua/{}", attempt.id)).into_response());
    }

    let test = Test::find_or_fail(attempt.test_id).await?;

    head::merge(
        Head::new()
            .title(format!("Phòng thi — {}", test.title))
            .robots([Robots::NoIndex, Robots::NoFollow]),
    );

    let selected_parts = attempt.selected_parts.0.clone();

    let groups: Vec<ExamGroupDto> = QuestionGroup::query()
        .filter(
            QuestionGroup::test_id.eq(test.id) & QuestionGroup::part.is_in(selected_parts.clone()),
        )
        .order_by(QuestionGroup::part.asc())
        .order_by(QuestionGroup::order_index.asc())
        .get()
        .await?
        .iter()
        .map(ExamGroupDto::from)
        .collect();

    let questions: Vec<ExamQuestionDto> = Question::query()
        .filter(Question::test_id.eq(test.id) & Question::part.is_in(selected_parts))
        .order_by(Question::question_number.asc())
        .get()
        .await?
        .iter()
        .map(ExamQuestionDto::from)
        .collect();

    let existing_answers = UserAnswer::query()
        .filter(UserAnswer::attempt_id.eq(attempt.id))
        .get()
        .await?;

    let mut saved_answers: BTreeMap<u64, serde_json::Value> = BTreeMap::new();
    for ans in existing_answers {
        saved_answers.insert(
            ans.question_id,
            json!({
                "selected_option": ans.selected_option,
                "is_flagged": ans.is_flagged,
            }),
        );
    }

    let server_now = laravel::now().timestamp();

    let page: Page = inertia::render(
        "Exam/Take",
        props! {
            attempt => json!({
                "id": attempt.id,
                "mode": attempt.mode,
                "selected_parts": attempt.selected_parts.0,
                "started_at": attempt.started_at,
                "expires_at": attempt.expires_at,
                "server_now": server_now,
                "audio_position_ms": attempt.audio_position_ms,
                "time_limit_seconds": attempt.time_limit_seconds,
            }),
            test => json!({
                "id": test.id,
                "title": test.title,
                "slug": test.slug,
                "full_audio_url": test.full_audio_url,
                "full_audio_duration_ms": test.full_audio_duration_ms,
            }),
            groups,
            questions,
            savedAnswers => saved_answers,
        },
    );

    Ok(page.into_response())
}

pub async fn update_progress(
    auth: Auth<User>,
    attempt: UserAttempt,
    valid_req: ValidRequest<SaveProgressInput>,
) -> laravel::Result<Json<serde_json::Value>> {
    let (input, request) = valid_req.into_parts();
    let user = auth.user().await?;
    let guest_hash = guest_hash_from_request(&request);
    if !attempt.is_owned_by(user.as_ref(), guest_hash.as_deref()) {
        return Err(laravel::abort(404));
    }

    let mapped: Vec<AnswerInput> = input.answers.into_iter().map(Into::into).collect();
    let saved = save_progress(attempt, mapped, input.audio_position_ms).await?;

    Ok(Json(json!({
        "ok": true,
        "answered_count": saved.answered_count,
        "last_saved_at": saved.last_saved_at,
    })))
}

pub async fn submit(
    auth: Auth<User>,
    attempt: UserAttempt,
    valid_req: ValidRequest<SaveProgressInput>,
) -> laravel::Result<Response> {
    let (input, request) = valid_req.into_parts();
    let user = auth.user().await?;
    let guest_hash = guest_hash_from_request(&request);
    if !attempt.is_owned_by(user.as_ref(), guest_hash.as_deref()) {
        return Err(laravel::abort(404));
    }

    let mapped: Vec<AnswerInput> = input.answers.into_iter().map(Into::into).collect();
    let completed = submit_attempt(attempt.id, mapped, input.audio_position_ms).await?;

    if request.wants_json() && request.header("X-Inertia").is_none() {
        return Ok(Json(json!({
            "attempt_id": completed.id,
            "redirect_url": format!("/ket-qua/{}", completed.id),
            "total_score": completed.total_score,
        }))
        .into_response());
    }

    Ok(Redirect::to(format!("/ket-qua/{}", completed.id))
        .status(303)
        .into_response())
}
