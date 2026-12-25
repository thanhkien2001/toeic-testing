use laravel::foundation::ApplicationBuilder;
use laravel::head::{Head, OgImage, OgType, Robots, TwitterCard};
use laravel::http::middleware::TokenMismatch;
use laravel::prelude::*;
use laravel::{Application, inertia, model};

use crate::config::services::SeoAnalytics;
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
            let og_default = format!(
                "{}/brand/og-default.png",
                config.app.url.trim_end_matches('/')
            );

            let mut defaults = Head::new()
                .title_template("%s | Lexis TOEIC")
                .description("Nền tảng thi thử TOEIC Listening & Reading 200 câu chuẩn định dạng mới, chấm điểm 10–990 và giải thích chi tiết tiếng Việt.")
                .canonical()
                .og_type(OgType::Website)
                .og_site_name(&config.app.name)
                .og_image(
                    OgImage::new(&og_default)
                        .alt("Lexis TOEIC — Thi thử TOEIC 200 câu chuẩn ETS mới nhất")
                        .size(1200, 630),
                )
                .twitter_card(TwitterCard::SummaryLargeImage)
                .theme_color("#F7F4EE");

            let analytics = config.section::<SeoAnalytics>();
            if let Some(google_token) = analytics.google_verification() {
                defaults = defaults.meta("google-site-verification", google_token);
            }
            if let Some(bing_token) = analytics.bing_verification() {
                defaults = defaults.meta("msvalidate.01", bing_token);
            }

            head.defaults(defaults);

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
