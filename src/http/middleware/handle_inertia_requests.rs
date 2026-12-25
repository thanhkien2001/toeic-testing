use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{QuestionReport, ReportStatus, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let status = request
            .session()
            .ok()
            .and_then(|session| session.get::<String>("status"));

        let open_reports_count = if user.as_ref().is_some_and(User::can_manage_tests) {
            QuestionReport::query()
                .filter(QuestionReport::status.eq(ReportStatus::Open))
                .count()
                .await
                .unwrap_or(0)
        } else {
            0
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            appUrl => laravel::config().app.url.clone(),
            status,
            adminMeta => json!({
                "open_reports_count": open_reports_count,
            }),
            auth => json!({
                "user": user,
                "is_guest": user.is_none(),
            }),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
