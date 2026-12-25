use std::collections::BTreeMap;

use laravel::head::{self, Head, Robots};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{User, UserAttempt, UserRole};

#[laravel::query]
pub struct UserFilters {
    pub q: Option<String>,
    pub role: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUserRoleInput {
    #[validate(required)]
    pub role: String,
}

fn ensure_admin(user: &User) -> laravel::Result<()> {
    if !user.is_admin() {
        return Err(laravel::abort(403));
    }
    Ok(())
}

pub async fn index(
    Authenticated(current_user): Authenticated<User>,
    Query(filters): Query<UserFilters>,
) -> laravel::Result<Page> {
    ensure_admin(&current_user)?;

    head::merge(
        Head::new()
            .title("Quản lý người dùng")
            .robots([Robots::NoIndex, Robots::NoFollow]),
    );

    let all_users = User::query()
        .order_by(User::created_at.desc())
        .get()
        .await?;

    let all_attempts = UserAttempt::query().get().await?;
    let mut attempt_stats: BTreeMap<u64, (u32, Option<u16>)> = BTreeMap::new();
    for att in &all_attempts {
        if let Some(uid) = att.user_id {
            let entry = attempt_stats.entry(uid).or_insert((0, None));
            entry.0 += 1;
            if let Some(score) = att.total_score {
                entry.1 = Some(entry.1.map_or(score, |prev| prev.max(score)));
            }
        }
    }

    let role_filter = filters.role.as_deref().unwrap_or("").trim();
    let needle = filters
        .q
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_lowercase();

    let rows: Vec<serde_json::Value> = all_users
        .into_iter()
        .filter(|u| {
            if !role_filter.is_empty() {
                let expected = match role_filter {
                    "admin" => Some(UserRole::Admin),
                    "reviewer" => Some(UserRole::Reviewer),
                    "user" => Some(UserRole::User),
                    _ => None,
                };
                if let Some(r) = expected
                    && u.role != r
                {
                    return false;
                }
            }
            if !needle.is_empty() {
                return u.name.to_lowercase().contains(&needle)
                    || u.email.to_lowercase().contains(&needle);
            }
            true
        })
        .map(|u| {
            let (attempts_count, best_score) = attempt_stats.get(&u.id).copied().unwrap_or((0, None));
            json!({
                "id": u.id,
                "name": u.name,
                "email": u.email,
                "role": u.role,
                "target_score": u.target_score,
                "attempts_count": attempts_count,
                "best_score": best_score,
                "created_at": u.created_at.format("%d/%m/%Y"),
                "is_self": u.id == current_user.id,
            })
        })
        .collect();

    Ok(inertia::render(
        "Admin/Users/Index",
        props! {
            users => rows,
            filters => json!({
                "q": filters.q,
                "role": filters.role,
            }),
        },
    ))
}

pub async fn update_role(
    Authenticated(current_user): Authenticated<User>,
    mut target: User,
    Valid(input): Valid<UpdateUserRoleInput>,
) -> laravel::Result<Redirect> {
    ensure_admin(&current_user)?;

    let new_role = match input.role.as_str() {
        "admin" => UserRole::Admin,
        "reviewer" => UserRole::Reviewer,
        "user" => UserRole::User,
        _ => {
            inertia::flash("error", "Vai trò không hợp lệ.")?;
            return Ok(Redirect::to("/admin/users").status(303));
        }
    };

    if target.id == current_user.id && new_role != UserRole::Admin {
        inertia::flash("error", "Không thể tự hạ quyền Admin của chính bạn.")?;
        return Ok(Redirect::to("/admin/users").status(303));
    }

    if target.role == UserRole::Admin && new_role != UserRole::Admin {
        let admin_count = User::query()
            .filter(User::role.eq(UserRole::Admin))
            .count()
            .await?;
        if admin_count <= 1 {
            inertia::flash("error", "Hệ thống phải giữ lại ít nhất 1 tài khoản Admin.")?;
            return Ok(Redirect::to("/admin/users").status(303));
        }
    }

    let label = target.email.clone();
    update!(target { role: new_role }).await?;
    inertia::flash("toast", format!("Đã cập nhật quyền cho {label}."))?;

    Ok(Redirect::to("/admin/users").status(303))
}

pub async fn destroy(
    Authenticated(current_user): Authenticated<User>,
    target: User,
) -> laravel::Result<Redirect> {
    ensure_admin(&current_user)?;

    if target.id == current_user.id {
        inertia::flash("error", "Không thể tự xóa tài khoản đang đăng nhập.")?;
        return Ok(Redirect::to("/admin/users").status(303));
    }

    if target.role == UserRole::Admin {
        inertia::flash("error", "Hãy hạ quyền tài khoản Admin này trước khi xóa.")?;
        return Ok(Redirect::to("/admin/users").status(303));
    }

    let label = target.email.clone();
    target.delete().await?;
    inertia::flash("toast", format!("Đã xóa tài khoản {label}."))?;

    Ok(Redirect::to("/admin/users").status(303))
}
