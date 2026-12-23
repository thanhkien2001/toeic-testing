use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::head::{self, Head, Robots};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::validation::ValidRequest;

use crate::actions::attempts::claim_guest_attempts;
use crate::models::{Test, User, UserAttempt, UserRole};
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
        .limit(30)
        .get()
        .await?;

    let recommended_tests = Test::query()
        .order_by(Test::published_at.desc())
        .limit(4)
        .get()
        .await?;

    Ok(inertia::render(
        "Account/History",
        props! {
            attempts,
            recommendedTests => recommended_tests,
            targetScore => user.target_score,
        },
    ))
}
