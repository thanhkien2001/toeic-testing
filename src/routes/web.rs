use laravel::auth::Authenticate;
use laravel::head::{Head, Robots};
use laravel::prelude::*;

use crate::http::handlers::{
    admin_dashboard, admin_posts, admin_reports, admin_tests, admin_users, attempts, auth, home,
    posts, practice, results, seo, tests,
};

pub fn routes(route: &mut Router) {
    // Public SEO routes
    route.get("/", home::show);
    route.get("/de-thi-toeic", tests::index);
    route.get("/de-thi-toeic/{test}", tests::show);
    route.get("/luyen-tap/part-{part}", practice::show_part);
    route.get("/huong-dan/cach-tinh-diem-toeic", practice::score_calculator);
    route.get("/cam-nang", posts::index);
    route.get("/cam-nang/{post}", posts::show);

    // Technical SEO endpoints
    route.get("/robots.txt", seo::robots);
    route.get("/sitemap.xml", seo::sitemap);

    // Auth routes
    route.get("/login", auth::show_login);
    route.post("/login", auth::login);
    route.get("/register", auth::show_register);
    route.post("/register", auth::register);
    route.post("/logout", auth::logout);

    // Exam & Attempt flows (supports both authenticated users & signed guest cookies)
    route.post("/de-thi-toeic/{test}/start", attempts::store);
    route.get("/attempts/{user_attempt}", attempts::show);
    route.patch("/attempts/{user_attempt}/progress", attempts::update_progress);
    route.post("/attempts/{user_attempt}/submit", attempts::submit);
    route.get("/ket-qua/{user_attempt}", results::show);
    route.post("/questions/{question}/report", admin_reports::store);

    // Authenticated user area
    route
        .middleware(Authenticate)
        .with_head(Head::new().robots([Robots::NoIndex, Robots::NoFollow]))
        .group(|route| {
            route.get("/tai-khoan/lich-su", auth::history);
            route.patch("/tai-khoan/muc-tieu", auth::update_target_score);
        });

    // Admin Control Center & AI Review Studio
    route
        .middleware(Authenticate)
        .with_head(Head::new().robots([Robots::NoIndex, Robots::NoFollow]))
        .prefix("/admin")
        .group(|route| {
            route.get("/", admin_dashboard::index);

            route.get("/users", admin_users::index);
            route.patch("/users/{user}/role", admin_users::update_role);
            route.delete("/users/{user}", admin_users::destroy);

            route.get("/tests", admin_tests::index);
            route.post("/tests/generate", admin_tests::generate);
            route.post("/tests/import", admin_tests::import);
            route.get("/tests/{test}/review", admin_tests::review);
            route.patch("/tests/{test}", admin_tests::update_test);
            route.delete("/tests/{test}", admin_tests::destroy);
            route.post("/tests/{test}/publish", admin_tests::publish_test);
            route.patch("/questions/{question}", admin_tests::update_question);
            route.get("/ai-runs/{ai_generation_run}/status", admin_tests::run_status);

            route.get("/posts", admin_posts::index);
            route.get("/posts/create", admin_posts::create);
            route.post("/posts", admin_posts::store);
            route.get("/posts/{post}/edit", admin_posts::edit);
            route.patch("/posts/{post}", admin_posts::update);
            route.delete("/posts/{post}", admin_posts::destroy);

            route.get("/reports", admin_reports::index);
            route.patch("/reports/{question_report}", admin_reports::update_status);
        });

    route.fallback(async || laravel::abort(404));
}
