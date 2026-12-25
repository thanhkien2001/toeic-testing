use std::collections::{BTreeMap, BTreeSet};

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::head::{self, Head, Robots};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::actions::attempts::{claim_guest_attempts, latest_active_attempt};
use crate::models::{AttemptMode, AttemptStatus, Test, TestStatus, User, UserAttempt, UserRole};
use crate::support::guest::{GUEST_COOKIE_NAME, guest_hash_from_request};

#[laravel::input]
#[validate(anyone)]
pub struct LoginInput {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

fn default_target_score() -> u16 {
    750
}

#[laravel::input]
#[validate(anyone)]
pub struct RegisterInput {
    #[validate(required, max_length(150))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, password)]
    pub password: Password,
    #[serde(default = "default_target_score")]
    #[validate(min_value(10), max_value(990))]
    pub target_score: u16,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateTargetScoreInput {
    #[validate(min_value(10), max_value(990))]
    pub target_score: u16,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    head::merge(
        Head::new()
            .title("Đăng nhập")
            .robots([Robots::NoIndex, Robots::NoFollow]),
    );
    inertia::render("Auth/Login", ())
}

pub async fn login(
    auth: Auth<User>,
    valid_req: ValidRequest<LoginInput>,
) -> laravel::Result<Response> {
    let (form, request) = valid_req.into_parts();
    let user = auth
        .attempt(&form.email, &form.password)
        .remember(form.remember)
        .throttle(Limit::per_minute(5))
        .await?;

    let mut response = Redirect::to("/tai-khoan/lich-su").status(303).into_response();

    if let Some(guest_hash) = guest_hash_from_request(&request) {
        let _ = claim_guest_attempts(user.id, &guest_hash).await;
        response = response.without_cookie(GUEST_COOKIE_NAME);
    }

    Ok(response)
}

pub async fn show_register() -> Page {
    head::merge(
        Head::new()
            .title("Đăng ký tài khoản")
            .robots([Robots::NoIndex, Robots::NoFollow]),
    );
    inertia::render("Auth/Register", ())
}

pub async fn register(
    auth: Auth<User>,
    valid_req: ValidRequest<RegisterInput>,
) -> laravel::Result<Response> {
    let (form, request) = valid_req.into_parts();
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
        role: UserRole::User,
        target_score: form.target_score,
    })
    .await?;

    auth.login(&user).await?;

    let mut response = Redirect::to("/tai-khoan/lich-su").status(303).into_response();
    if let Some(guest_hash) = guest_hash_from_request(&request) {
        let _ = claim_guest_attempts(user.id, &guest_hash).await;
        response = response.without_cookie(GUEST_COOKIE_NAME);
    }

    Ok(response)
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    let _ = inertia::clear_history();

    Ok(Redirect::to("/").status(303))
}

pub async fn update_target_score(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<UpdateTargetScoreInput>,
) -> laravel::Result<Redirect> {
    let rounded = ((input.target_score + 2) / 5 * 5).clamp(10, 990);
    update!(user {
        target_score: rounded,
    })
    .await?;

    inertia::flash(
        "toast",
        format!("Đã cập nhật mục tiêu điểm cá nhân thành {rounded} / 990."),
    )?;

    Ok(Redirect::to("/tai-khoan/lich-su").status(303))
}

#[laravel::auth::page(home)]
pub async fn history(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    head::merge(
        Head::new()
            .title("Lịch sử luyện thi & Tiến độ điểm số")
            .robots([Robots::NoIndex, Robots::NoFollow]),
    );

    let attempts = UserAttempt::query()
        .filter(UserAttempt::user_id.eq(user.id))
        .with(UserAttempt::test)
        .order_by(UserAttempt::started_at.desc())
        .limit(50)
        .get()
        .await?;

    let active_attempt = latest_active_attempt(Some(&user), None).await?;

    // Aggregate per-Part accuracy and Full Test score timeline across completed attempts
    let mut part_totals: BTreeMap<u8, (u16, u16)> = BTreeMap::new();
    let mut completed_test_ids: BTreeSet<u64> = BTreeSet::new();
    let mut study_days: BTreeSet<String> = BTreeSet::new();
    let mut score_points: Vec<serde_json::Value> = Vec::new();

    for att in attempts.iter().rev() {
        study_days.insert(att.started_at.format("%Y-%m-%d"));
        if att.status == AttemptStatus::Completed {
            completed_test_ids.insert(att.test_id);
            if let Some(breakdown) = &att.part_breakdown {
                for pb in &breakdown.0 {
                    let entry = part_totals.entry(pb.part).or_insert((0, 0));
                    entry.0 += pb.correct;
                    entry.1 += pb.total;
                }
            }
            if att.mode == AttemptMode::Full
                && let Some(total) = att.total_score
            {
                score_points.push(json!({
                    "id": att.id,
                    "total_score": total,
                    "listening_score": att.listening_score.unwrap_or(0),
                    "reading_score": att.reading_score.unwrap_or(0),
                    "date": att.started_at.format("%d/%m"),
                }));
            }
        }
    }

    if score_points.len() > 12 {
        score_points = score_points.split_off(score_points.len() - 12);
    }

    let part_stats: Vec<serde_json::Value> = part_totals
        .into_iter()
        .map(|(part, (correct, total))| {
            let acc = if total > 0 {
                ((f32::from(correct) / f32::from(total)) * 100.0).round() as u16
            } else {
                0
            };
            json!({
                "part": part,
                "correct": correct,
                "total": total,
                "accuracy_percent": acc,
            })
        })
        .collect();

    let published_tests = Test::query()
        .filter(Test::status.eq(TestStatus::Published))
        .order_by(Test::published_at.desc())
        .order_by(Test::id.desc())
        .get()
        .await?;

    let mut recommended_tests: Vec<Test> = published_tests
        .iter()
        .filter(|t| !completed_test_ids.contains(&t.id))
        .take(3)
        .cloned()
        .collect();

    if recommended_tests.is_empty() {
        recommended_tests = published_tests.into_iter().take(3).collect();
    }

    Ok(inertia::render(
        "Account/History",
        props! {
            attempts,
            activeAttempt => active_attempt,
            recommendedTests => recommended_tests,
            scoreHistory => score_points,
            partStats => part_stats,
            studyDaysCount => study_days.len() as u32,
            targetScore => user.target_score,
        },
    ))
}
