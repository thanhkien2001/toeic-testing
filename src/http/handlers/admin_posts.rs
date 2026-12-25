use laravel::cache;
use laravel::head::{self, Head, Robots};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::posts::category_label;
use crate::models::{Post, PostStatus, User};
use crate::support::article_renderer::{estimate_reading_minutes, slugify_vi};

#[laravel::query]
pub struct AdminPostsQuery {
    pub status: Option<String>,
    pub q: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SavePostInput {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(255))]
    pub slug: Option<String>,
    #[validate(required, max_length(80))]
    pub category: String,
    #[validate(max_length(1000))]
    pub excerpt: Option<String>,
    #[validate(required)]
    pub body: String,
    #[validate(max_length(500))]
    pub cover_image_url: Option<String>,
    #[validate(max_length(255))]
    pub meta_title: Option<String>,
    #[validate(max_length(500))]
    pub meta_description: Option<String>,
    #[validate(max_length(120))]
    pub cta_label: Option<String>,
    #[validate(max_length(255))]
    pub cta_url: Option<String>,
    #[validate(required, max_length(20))]
    pub status: String,
}

fn ensure_editor(user: &User) -> laravel::Result<()> {
    if !user.can_manage_tests() {
        return Err(laravel::abort(403));
    }
    Ok(())
}

fn parse_status(raw: &str) -> PostStatus {
    match raw.trim() {
        "published" => PostStatus::Published,
        "archived" => PostStatus::Archived,
        _ => PostStatus::Draft,
    }
}

fn clean_opt(value: Option<String>) -> Option<String> {
    value
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
}

async fn resolve_unique_slug(
    title: &str,
    requested_slug: Option<&str>,
    exclude_id: Option<u64>,
) -> laravel::Result<String> {
    let raw_base = requested_slug
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(slugify_vi)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| slugify_vi(title));

    let base = if raw_base.is_empty() {
        format!("bai-viet-{}", laravel::str::random(6).to_lowercase())
    } else {
        raw_base
    };

    let mut candidate = base.clone();
    let mut suffix = 2u32;
    loop {
        let existing = Post::query()
            .filter(Post::slug.eq(candidate.as_str()))
            .first()
            .await?;

        match existing {
            Some(found) if Some(found.id) != exclude_id => {
                candidate = format!("{base}-{suffix}");
                suffix += 1;
            }
            _ => return Ok(candidate),
        }
    }
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filter): Query<AdminPostsQuery>,
) -> laravel::Result<Page> {
    ensure_editor(&user)?;

    head::merge(
        Head::new()
            .title("Quản lý Bài viết SEO")
            .robots([Robots::NoIndex, Robots::NoFollow]),
    );

    let all_posts = Post::query()
        .with(Post::author)
        .order_by(Post::updated_at.desc())
        .get()
        .await?;

    let status_filter = filter
        .status
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("all")
        .to_owned();
    let search = filter.q.as_deref().unwrap_or("").trim().to_owned();
    let search_lower = search.to_lowercase();

    let published_count = all_posts
        .iter()
        .filter(|p| p.status == PostStatus::Published)
        .count();
    let draft_count = all_posts
        .iter()
        .filter(|p| p.status == PostStatus::Draft)
        .count();
    let total_views: u64 = all_posts.iter().map(|p| u64::from(p.view_count)).sum();

    let rows: Vec<serde_json::Value> = all_posts
        .iter()
        .filter(|p| {
            let status_ok = match status_filter.as_str() {
                "published" => p.status == PostStatus::Published,
                "draft" => p.status == PostStatus::Draft,
                "archived" => p.status == PostStatus::Archived,
                _ => true,
            };
            let q_ok = search_lower.is_empty()
                || p.title.to_lowercase().contains(&search_lower)
                || p.slug.to_lowercase().contains(&search_lower);
            status_ok && q_ok
        })
        .map(|p| {
            let author_name = p
                .author
                .try_loaded()
                .and_then(|opt| opt.as_ref())
                .map(|u| u.name.clone())
                .unwrap_or_else(|| "Lexis TOEIC".to_owned());

            json!({
                "id": p.id,
                "title": p.title,
                "slug": p.slug,
                "category": p.category,
                "category_label": category_label(&p.category),
                "status": p.status,
                "reading_minutes": p.reading_minutes,
                "view_count": p.view_count,
                "author_name": author_name,
                "updated_at": p.updated_at.format("%d/%m/%Y %H:%M"),
                "published_at": p.published_at.map(|ts| ts.format("%d/%m/%Y")),
            })
        })
        .collect();

    Ok(inertia::render(
        "Admin/Posts/Index",
        props! {
            posts => rows,
            filters => json!({
                "status": status_filter,
                "q": search,
            }),
            summary => json!({
                "total": all_posts.len(),
                "published": published_count,
                "draft": draft_count,
                "total_views": total_views,
            }),
        },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_editor(&user)?;

    head::merge(
        Head::new()
            .title("Viết bài Cẩm nang SEO mới")
            .robots([Robots::NoIndex, Robots::NoFollow]),
    );

    Ok(inertia::render(
        "Admin/Posts/Form",
        props! {
            mode => "create",
            post => serde_json::Value::Null,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<SavePostInput>,
) -> laravel::Result<Redirect> {
    ensure_editor(&user)?;

    let status = parse_status(&input.status);
    let slug = resolve_unique_slug(&input.title, input.slug.as_deref(), None).await?;
    let reading_minutes = estimate_reading_minutes(&input.body);
    let published_at = if status == PostStatus::Published {
        Some(laravel::now())
    } else {
        None
    };

    let post = create!(Post {
        user_id: Some(user.id),
        title: input.title.trim(),
        slug: &slug,
        category: input.category.trim(),
        excerpt: clean_opt(input.excerpt),
        body: input.body.trim(),
        cover_image_url: clean_opt(input.cover_image_url),
        meta_title: clean_opt(input.meta_title),
        meta_description: clean_opt(input.meta_description),
        cta_label: clean_opt(input.cta_label),
        cta_url: clean_opt(input.cta_url),
        reading_minutes,
        status,
        published_at,
    })
    .await?;

    let _ = cache::forget("seo:sitemap_xml").await;
    inertia::flash(
        "toast",
        format!("Đã tạo bài viết \"{}\" và cập nhật sitemap.", post.title),
    )?;

    Ok(Redirect::to(format!("/admin/posts/{}/edit", post.slug)).status(303))
}

pub async fn edit(
    Authenticated(user): Authenticated<User>,
    post: Post,
) -> laravel::Result<Page> {
    ensure_editor(&user)?;

    head::merge(
        Head::new()
            .title(format!("Sửa bài viết — {}", post.title))
            .robots([Robots::NoIndex, Robots::NoFollow]),
    );

    Ok(inertia::render(
        "Admin/Posts/Form",
        props! {
            mode => "edit",
            post,
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut post: Post,
    Valid(input): Valid<SavePostInput>,
) -> laravel::Result<Redirect> {
    ensure_editor(&user)?;

    let status = parse_status(&input.status);
    let slug = resolve_unique_slug(&input.title, input.slug.as_deref(), Some(post.id)).await?;
    let reading_minutes = estimate_reading_minutes(&input.body);
    let published_at = if status == PostStatus::Published {
        post.published_at.or_else(|| Some(laravel::now().timestamp()))
    } else {
        post.published_at
    };

    update!(post {
        title: input.title.trim(),
        slug: &slug,
        category: input.category.trim(),
        excerpt: clean_opt(input.excerpt),
        body: input.body.trim(),
        cover_image_url: clean_opt(input.cover_image_url),
        meta_title: clean_opt(input.meta_title),
        meta_description: clean_opt(input.meta_description),
        cta_label: clean_opt(input.cta_label),
        cta_url: clean_opt(input.cta_url),
        reading_minutes,
        status,
        published_at,
    })
    .await?;

    let _ = cache::forget("seo:sitemap_xml").await;
    inertia::flash("toast", "Đã lưu bài viết SEO và làm mới sitemap.xml.")?;

    Ok(Redirect::to(format!("/admin/posts/{slug}/edit")).status(303))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    post: Post,
) -> laravel::Result<Redirect> {
    if !user.is_admin() {
        return Err(laravel::abort(403));
    }

    let title = post.title.clone();
    post.delete().await?;
    let _ = cache::forget("seo:sitemap_xml").await;

    inertia::flash("toast", format!("Đã xóa bài viết \"{title}\"."))?;
    Ok(Redirect::to("/admin/posts").status(303))
}
