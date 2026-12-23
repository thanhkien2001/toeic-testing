use laravel::foundation::ApplicationBuilder;
use laravel::head::{Head, OgType, Robots, TwitterCard};
use laravel::http::middleware::TokenMismatch;
use laravel::prelude::*;
use laravel::{Application, inertia, model};

use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_head(|head, config| {
            head.defaults(
                Head::new()
                    .title_template("%s | Lexis TOEIC")
                    .description("Nền tảng thi thử TOEIC Listening & Reading 200 câu chuẩn định dạng 2026, chấm điểm 10–990 và giải thích chi tiết tiếng Việt.")
                    .canonical()
                    .og_type(OgType::Website)
                    .og_site_name(&config.app.name)
                    .twitter_card(TwitterCard::SummaryLargeImage)
                    .theme_color("#F7F4EE"),
            );

            head.errors(Head::new().robots([Robots::NoIndex, Robots::Follow]));
            head.error(
                404,
                Head::new().description("Trang bạn tìm kiếm không tồn tại hoặc đề thi chưa được xuất bản."),
            );
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_errors(|errors, _| {
            errors.render(|_: &TokenMismatch, request, _| {
                if request.header("X-Inertia").is_some() {
                    return Some(
                        Redirect::back()
                            .status(303)
                            .with("status", "Phiên làm việc đã hết hạn. Vui lòng thử lại."),
                    );
                }

                None
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
