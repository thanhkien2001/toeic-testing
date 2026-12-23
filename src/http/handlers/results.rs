use std::collections::BTreeMap;

use laravel::auth::Auth;
use laravel::head::{self, Head, Robots};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{
    AttemptStatus, Question, QuestionGroup, ReviewGroupDto, ReviewQuestionDto, Test, User,
    UserAnswer, UserAttempt,
};
use crate::support::guest::guest_hash_from_request;
use crate::support::scoring::compute_skill_weaknesses;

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

    if attempt.status != AttemptStatus::Completed {
        return Ok(Redirect::to(format!("/attempts/{}", attempt.id)).into_response());
    }

    let test = Test::find_or_fail(attempt.test_id).await?;

    head::merge(
        Head::new()
            .title(format!("Kết quả — {}", test.title))
            .robots([Robots::NoIndex, Robots::NoFollow]),
    );

    let selected_parts = attempt.selected_parts.0.clone();

    let groups: Vec<ReviewGroupDto> = QuestionGroup::query()
        .filter(
            QuestionGroup::test_id.eq(test.id) & QuestionGroup::part.is_in(selected_parts.clone()),
        )
        .order_by(QuestionGroup::part.asc())
        .order_by(QuestionGroup::order_index.asc())
        .get()
        .await?
        .iter()
        .map(ReviewGroupDto::from)
        .collect();

    let questions = Question::query()
        .filter(Question::test_id.eq(test.id) & Question::part.is_in(selected_parts))
        .order_by(Question::question_number.asc())
        .get()
        .await?;

    let existing_answers = UserAnswer::query()
        .filter(UserAnswer::attempt_id.eq(attempt.id))
        .get()
        .await?;

    let mut answers_map: BTreeMap<u64, UserAnswer> = BTreeMap::new();
    let mut answers_json: BTreeMap<u64, serde_json::Value> = BTreeMap::new();
    for ans in existing_answers {
        answers_json.insert(
            ans.question_id,
            json!({
                "selected_option": ans.selected_option,
                "is_correct": ans.is_correct,
                "is_flagged": ans.is_flagged,
            }),
        );
        answers_map.insert(ans.question_id, ans);
    }

    let skill_weaknesses = compute_skill_weaknesses(&questions, &answers_map);
    let review_questions: Vec<ReviewQuestionDto> =
        questions.iter().map(ReviewQuestionDto::from).collect();

    let page: Page = inertia::render(
        "Exam/Result",
        props! {
            attempt,
            test => json!({
                "id": test.id,
                "title": test.title,
                "slug": test.slug,
                "full_audio_url": test.full_audio_url,
            }),
            groups,
            questions => review_questions,
            answers => answers_json,
            skillWeaknesses => skill_weaknesses,
            isGuestAttempt => user.is_none(),
        },
    );

    Ok(page.into_response())
}
