use std::collections::BTreeMap;

use laravel::db::{self, Json};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::Deserialize;

use crate::models::{
    AttemptMode, AttemptStatus, Question, Test, TestStatus, User, UserAnswer, UserAttempt,
};
use crate::support::scoring;

const SUBMIT_GRACE_SECONDS: i64 = 15;

#[derive(Debug, Clone, Deserialize)]
pub struct AnswerInput {
    pub question_id: u64,
    pub selected_option: Option<String>,
    #[serde(default)]
    pub is_flagged: bool,
}

pub async fn start_attempt(
    test: &Test,
    user: Option<&User>,
    guest_hash: Option<String>,
    mode: AttemptMode,
    mut selected_parts: Vec<u8>,
    custom_time_limit_minutes: Option<u16>,
) -> laravel::Result<UserAttempt> {
    if test.status != TestStatus::Published {
        let can_preview = user.is_some_and(User::can_manage_tests);
        if !can_preview {
            return Err(laravel::abort(404));
        }
    }

    if mode == AttemptMode::Full || selected_parts.is_empty() {
        selected_parts = vec![1, 2, 3, 4, 5, 6, 7];
    } else {
        selected_parts.sort_unstable();
        selected_parts.dedup();
        selected_parts.retain(|p| (1..=7).contains(p));
        if selected_parts.is_empty() {
            selected_parts = vec![1, 2, 3, 4, 5, 6, 7];
        }
    }

    let question_count = Question::query()
        .filter(Question::test_id.eq(test.id) & Question::part.is_in(selected_parts.clone()))
        .count()
        .await? as u16;

    let started = laravel::now();
    let time_limit_seconds: Option<u32> = match mode {
        AttemptMode::Full => Some(u32::from(test.duration_minutes) * 60),
        AttemptMode::Practice => custom_time_limit_minutes
            .filter(|&m| m > 0)
            .map(|m| u32::from(m) * 60),
    };

    let expires_at = time_limit_seconds.map(|secs| started.plus((secs as i64).seconds()).timestamp());

    let attempt = create!(UserAttempt {
        user_id: user.map(|u| u.id),
        guest_token: if user.is_some() { None } else { guest_hash },
        test_id: test.id,
        mode,
        selected_parts: Json(selected_parts),
        status: AttemptStatus::InProgress,
        time_limit_seconds,
        started_at: started.timestamp(),
        expires_at,
        audio_position_ms: 0u32,
        total_questions_assigned: question_count,
    })
    .await?;

    Ok(attempt)
}

pub async fn save_progress(
    mut attempt: UserAttempt,
    answers: Vec<AnswerInput>,
    audio_position_ms: Option<u32>,
) -> laravel::Result<UserAttempt> {
    if attempt.status != AttemptStatus::InProgress {
        return Err(laravel::abort_with(409, "Bài thi đã kết thúc."));
    }

    let now = laravel::now();
    if let Some(expires_at) = attempt.expires_at
        && now.timestamp() > expires_at.plus(SUBMIT_GRACE_SECONDS.seconds())
    {
        return Err(laravel::abort_with(409, "Bài thi đã hết thời gian làm bài."));
    }

    let attempt_id = attempt.id;
    let test_id = attempt.test_id;

    let valid_q_ids: std::collections::HashSet<u64> = Question::query()
        .filter(Question::test_id.eq(test_id))
        .get()
        .await?
        .into_iter()
        .map(|q| q.id)
        .collect();

    db::transaction(async |tx| {
        let now_ts = now.timestamp();

        for item in &answers {
            if !valid_q_ids.contains(&item.question_id) {
                continue;
            }
            let normalized_opt = item
                .selected_option
                .as_deref()
                .map(|s| s.trim().to_ascii_uppercase())
                .filter(|s| matches!(s.as_str(), "A" | "B" | "C" | "D"));
            let qid = item.question_id;
            let flagged = item.is_flagged;

            db::query!(
                tx,
                "INSERT INTO user_answers (attempt_id, question_id, selected_option, is_correct, is_flagged, created_at, updated_at)
                 VALUES ({attempt_id}, {qid}, {normalized_opt}, false, {flagged}, {now_ts}, {now_ts})
                 ON DUPLICATE KEY UPDATE
                    selected_option = VALUES(selected_option),
                    is_flagged = VALUES(is_flagged),
                    updated_at = VALUES(updated_at)"
            )
            .insert()
            .await?;
        }

        let answered_count = UserAnswer::query()
            .filter(UserAnswer::attempt_id.eq(attempt_id) & UserAnswer::selected_option.is_not_null())
            .count()
            .await? as u16;

        let new_audio_ms = audio_position_ms.unwrap_or(attempt.audio_position_ms);

        update!(attempt {
            audio_position_ms: new_audio_ms,
            answered_count,
            last_saved_at: Some(now_ts),
        })
        .await?;

        Ok(())
    })
    .await?;

    Ok(attempt)
}

pub async fn submit_attempt(
    attempt_id: u64,
    final_answers: Vec<AnswerInput>,
    audio_position_ms: Option<u32>,
) -> laravel::Result<UserAttempt> {
    let current = UserAttempt::find_or_fail(attempt_id).await?;
    if current.status == AttemptStatus::Completed {
        return Ok(current);
    }

    if !final_answers.is_empty() && current.status == AttemptStatus::InProgress {
        let _ = save_progress(current.clone(), final_answers, audio_position_ms).await;
    }

    let completed = db::transaction(async |tx| {
        let mut locked = UserAttempt::find_or_fail(attempt_id).await?;
        if locked.status == AttemptStatus::Completed {
            return Ok(locked);
        }

        // Lock row for idempotent submission under MySQL InnoDB...
        let _ = db::query!(tx, "SELECT id FROM user_attempts WHERE id = {attempt_id} FOR UPDATE")
            .select_one()
            .await?;

        let parts = locked.selected_parts.0.clone();
        let questions = Question::query()
            .filter(Question::test_id.eq(locked.test_id) & Question::part.is_in(parts))
            .order_by(Question::question_number.asc())
            .get()
            .await?;

        let existing_answers = UserAnswer::query()
            .filter(UserAnswer::attempt_id.eq(attempt_id))
            .get()
            .await?;

        let mut answers_map: BTreeMap<u64, UserAnswer> = BTreeMap::new();
        for ans in existing_answers {
            answers_map.insert(ans.question_id, ans);
        }

        for q in &questions {
            if let Some(ans) = answers_map.get_mut(&q.id) {
                let is_correct = ans
                    .selected_option
                    .as_deref()
                    .is_some_and(|s| s.eq_ignore_ascii_case(&q.correct_option));
                if ans.is_correct != is_correct {
                    let ans_id = ans.id;
                    db::query!(
                        tx,
                        "UPDATE user_answers SET is_correct = {is_correct} WHERE id = {ans_id}"
                    )
                    .update()
                    .await?;
                    ans.is_correct = is_correct;
                }
            }
        }

        let is_full = locked.mode == AttemptMode::Full && questions.len() == 200;
        let graded = scoring::grade_attempt(is_full, &questions, &answers_map);

        let now = laravel::now().timestamp();
        let elapsed_secs = (now.as_second() - locked.started_at.as_second()).max(0) as u32;
        let capped_spent = locked
            .time_limit_seconds
            .map(|limit| elapsed_secs.min(limit))
            .unwrap_or(elapsed_secs);

        let acc_decimal: Decimal = format!("{:.2}", graded.accuracy_percent)
            .parse()
            .unwrap_or_default();

        update!(locked {
            status: AttemptStatus::Completed,
            submitted_at: Some(now),
            time_spent_seconds: capped_spent,
            answered_count: graded.answered_count,
            listening_correct: Some(graded.listening_correct),
            reading_correct: Some(graded.reading_correct),
            listening_score: graded.listening_score,
            reading_score: graded.reading_score,
            total_score: graded.total_score,
            accuracy_percent: Some(acc_decimal),
            part_breakdown: Some(Json(graded.part_breakdown)),
        })
        .await?;

        let test_id = locked.test_id;
        db::query!(
            tx,
            "UPDATE tests SET attempt_count = attempt_count + 1 WHERE id = {test_id}"
        )
        .update()
        .await?;

        Ok(locked)
    })
    .await?;

    Ok(completed)
}

pub async fn claim_guest_attempts(user_id: u64, guest_hash: &str) -> laravel::Result<u64> {
    let affected = db::query!(
        "UPDATE user_attempts SET user_id = {user_id}, guest_token = NULL
         WHERE guest_token = {guest_hash} AND user_id IS NULL"
    )
    .update()
    .await?;

    Ok(affected)
}

pub async fn latest_active_attempt(
    user: Option<&User>,
    guest_hash: Option<&str>,
) -> laravel::Result<Option<UserAttempt>> {
    let attempt = if let Some(u) = user {
        UserAttempt::query()
            .filter(
                UserAttempt::user_id.eq(u.id) & UserAttempt::status.eq(AttemptStatus::InProgress),
            )
            .with(UserAttempt::test)
            .order_by(UserAttempt::started_at.desc())
            .first()
            .await?
    } else if let Some(gh) = guest_hash {
        UserAttempt::query()
            .filter(
                UserAttempt::guest_token.eq(gh) & UserAttempt::status.eq(AttemptStatus::InProgress),
            )
            .with(UserAttempt::test)
            .order_by(UserAttempt::started_at.desc())
            .first()
            .await?
    } else {
        None
    };

    let now = laravel::now().timestamp();
    Ok(attempt.filter(|a| a.expires_at.is_none_or(|exp| exp > now)))
}
