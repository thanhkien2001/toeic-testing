use std::collections::BTreeMap;

use laravel::head::{self, Head, Robots};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{
    AttemptMode, AttemptStatus, Question, QuestionReport, ReportStatus, Test, TestStatus, User,
    UserAttempt,
};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    if !user.can_manage_tests() {
        return Err(laravel::abort(403));
    }

    head::merge(
        Head::new()
            .title("Tổng quan quản trị")
            .robots([Robots::NoIndex, Robots::NoFollow]),
    );

    let users = User::query().get().await?;
    let tests = Test::query()
        .order_by(Test::attempt_count.desc())
        .order_by(Test::id.asc())
        .get()
        .await?;
    let total_questions = Question::query().count().await?;
    let attempts = UserAttempt::query()
        .with(UserAttempt::test)
        .with(UserAttempt::user)
        .order_by(UserAttempt::started_at.desc())
        .get()
        .await?;
    let open_reports = QuestionReport::query()
        .filter(QuestionReport::status.eq(ReportStatus::Open))
        .with(QuestionReport::test)
        .with(QuestionReport::question)
        .with(QuestionReport::user)
        .order_by(QuestionReport::created_at.desc())
        .limit(8)
        .get()
        .await?;
    let open_reports_count = QuestionReport::query()
        .filter(QuestionReport::status.eq(ReportStatus::Open))
        .count()
        .await?;

    let now = laravel::now();
    let seven_days_ago = now.minus(7.days()).timestamp();

    let new_users_7d = users
        .iter()
        .filter(|u| u.created_at >= seven_days_ago)
        .count();

    let published_tests = tests
        .iter()
        .filter(|t| t.status == TestStatus::Published)
        .count();

    let total_attempts = attempts.len();
    let completed_attempts = attempts
        .iter()
        .filter(|a| a.status == AttemptStatus::Completed)
        .count();
    let completion_rate = if total_attempts > 0 {
        ((completed_attempts as f64 / total_attempts as f64) * 100.0).round() as u32
    } else {
        0
    };

    let full_scores: Vec<u32> = attempts
        .iter()
        .filter(|a| a.status == AttemptStatus::Completed && a.mode == AttemptMode::Full)
        .filter_map(|a| a.total_score.map(u32::from))
        .collect();
    let avg_full_score: Option<u32> = if full_scores.is_empty() {
        None
    } else {
        Some((full_scores.iter().sum::<u32>() as f64 / full_scores.len() as f64).round() as u32)
    };

    // Build 7-day activity series (oldest -> today)
    let mut day_buckets: BTreeMap<String, (String, u32, u32)> = BTreeMap::new();
    for offset in (0..7).rev() {
        let day_ts = now.minus(offset.days()).timestamp();
        day_buckets.insert(
            day_ts.format("%Y-%m-%d"),
            (day_ts.format("%d/%m"), 0, 0),
        );
    }

    for att in &attempts {
        let key = att.started_at.format("%Y-%m-%d");
        if let Some(bucket) = day_buckets.get_mut(&key) {
            bucket.1 += 1;
            if att.status == AttemptStatus::Completed {
                bucket.2 += 1;
            }
        }
    }

    let daily_activity: Vec<serde_json::Value> = day_buckets
        .into_iter()
        .map(|(date, (label, started, completed))| {
            json!({
                "date": date,
                "label": label,
                "started": started,
                "completed": completed,
            })
        })
        .collect();

    let top_tests: Vec<serde_json::Value> = tests
        .iter()
        .take(5)
        .map(|t| {
            json!({
                "id": t.id,
                "title": t.title,
                "slug": t.slug,
                "difficulty": t.difficulty,
                "status": t.status,
                "attempt_count": t.attempt_count,
                "total_questions": t.total_questions,
            })
        })
        .collect();

    let recent_attempts: Vec<serde_json::Value> = attempts
        .iter()
        .take(8)
        .map(|a| {
            let learner = a
                .user
                .try_loaded()
                .and_then(|opt| opt.as_ref())
                .map(|u| u.name.clone())
                .unwrap_or_else(|| "Khách".to_owned());
            let test_title = a
                .test
                .try_loaded()
                .map(|t| t.title.clone())
                .unwrap_or_else(|| format!("Đề #{}", a.test_id));
            json!({
                "id": a.id,
                "learner": learner,
                "test_title": test_title,
                "mode": a.mode,
                "status": a.status,
                "total_score": a.total_score,
                "accuracy_percent": a.accuracy_percent,
                "started_at": a.started_at.format("%d/%m %H:%M"),
            })
        })
        .collect();

    let recent_reports: Vec<serde_json::Value> = open_reports
        .iter()
        .map(|r| {
            let test_slug = r
                .test
                .try_loaded()
                .map(|t| t.slug.clone())
                .unwrap_or_default();
            let test_title = r
                .test
                .try_loaded()
                .map(|t| t.title.clone())
                .unwrap_or_else(|| format!("Đề #{}", r.test_id));
            let question_number = r.question.try_loaded().map(|q| q.question_number).unwrap_or(0);
            let part = r.question.try_loaded().map(|q| q.part).unwrap_or(0);
            json!({
                "id": r.id,
                "reason": r.reason,
                "message": r.message,
                "test_slug": test_slug,
                "test_title": test_title,
                "question_number": question_number,
                "part": part,
                "created_at": r.created_at.format("%d/%m %H:%M"),
            })
        })
        .collect();

    Ok(inertia::render(
        "Admin/Dashboard",
        props! {
            kpis => json!({
                "total_users": users.len(),
                "new_users_7d": new_users_7d,
                "total_tests": tests.len(),
                "published_tests": published_tests,
                "total_questions": total_questions,
                "total_attempts": total_attempts,
                "completed_attempts": completed_attempts,
                "completion_rate": completion_rate,
                "avg_full_score": avg_full_score,
                "open_reports_count": open_reports_count,
            }),
            dailyActivity => daily_activity,
            topTests => top_tests,
            recentAttempts => recent_attempts,
            recentReports => recent_reports,
        },
    ))
}
