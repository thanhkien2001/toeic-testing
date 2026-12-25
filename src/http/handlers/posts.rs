use laravel::auth::Auth;
use laravel::head::schema::{Article, Breadcrumbs, Organization, Person, Thing};
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Post, PostStatus, Test, TestStatus, User};
use crate::support::article_renderer::render_article;

#[laravel::query]
pub struct PostFilterQuery {
    pub category: Option<String>,
    pub q: Option<String>,
}

pub fn category_label(key: &str) -> &'static str {
    match key {
        "meo-thi" => "Mẹo làm từng Part",
        "lo-trinh" => "Lộ trình tự học",
        "thang-diem" => "Thang điểm & Cấu trúc",
        "tu-vung-ngu-phap" => "Từ vựng & Ngữ pháp",
        _ => "Cẩm nang TOEIC",
    }
}

pub async fn index(Query(filter): Query<PostFilterQuery>) -> laravel::Result<Page> {
    let app_url = laravel::config().app.url.trim_end_matches('/').to_owned();
    let blog_url = format!("{app_url}/cam-nang");

    head::merge(
        Head::new()
            .title("Cẩm Nang Tự Học TOEIC 2026 — Mẹo Thi & Lộ Trình Đạt 650–900+")
            .description("Tổng hợp chiến thuật làm từng Part TOEIC, bảng quy đổi thang điểm ETS, lộ trình tự học từ mất gốc đến 850+ và kinh nghiệm phòng thi thực tế.")
            .canonical()
            .schema(
                Breadcrumbs::new()
                    .item("Trang chủ", &app_url)
                    .item("Cẩm nang TOEIC", &blog_url),
            )
            .schema(
                Thing::new("CollectionPage")
                    .set("name", "Cẩm Nang Tự Học TOEIC — Lexis TOEIC")
                    .set("url", &blog_url),
            ),
    );

    let all_posts = Post::query()
        .filter(Post::status.eq(PostStatus::Published))
        .with(Post::author)
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .get()
        .await?;

    let active_category = filter
        .category
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "all")
        .unwrap_or("all")
        .to_owned();
    let search_query = filter.q.as_deref().unwrap_or("").trim().to_owned();
    let search_lower = search_query.to_lowercase();

    let mut category_counts: std::collections::BTreeMap<String, usize> =
        std::collections::BTreeMap::new();
    for p in &all_posts {
        *category_counts.entry(p.category.clone()).or_insert(0) += 1;
    }

    let posts: Vec<serde_json::Value> = all_posts
        .iter()
        .filter(|p| {
            let cat_ok = active_category == "all" || p.category == active_category;
            let q_ok = search_lower.is_empty()
                || p.title.to_lowercase().contains(&search_lower)
                || p.excerpt
                    .as_deref()
                    .unwrap_or("")
                    .to_lowercase()
                    .contains(&search_lower);
            cat_ok && q_ok
        })
        .map(|p| {
            let author_name = p
                .author
                .try_loaded()
                .and_then(|opt| opt.as_ref())
                .map(|u| u.name.clone())
                .unwrap_or_else(|| "Đội ngũ Lexis TOEIC".to_owned());
            let published_date = p
                .published_at
                .unwrap_or(p.created_at)
                .format("%d/%m/%Y");

            json!({
                "id": p.id,
                "title": p.title,
                "slug": p.slug,
                "category": p.category,
                "category_label": category_label(&p.category),
                "excerpt": p.excerpt,
                "cover_image_url": p.cover_image_url,
                "reading_minutes": p.reading_minutes,
                "view_count": p.view_count,
                "author_name": author_name,
                "published_date": published_date,
            })
        })
        .collect();

    Ok(inertia::render(
        "Blog/Index",
        props! {
            posts,
            filters => json!({
                "category": active_category,
                "q": search_query,
            }),
            counts => json!({
                "total": all_posts.len(),
                "categories": category_counts,
            }),
        },
    ))
}

pub async fn show(mut post: Post, auth: Auth<User>) -> laravel::Result<Page> {
    let viewer = auth.user().await?;
    let can_preview = viewer.as_ref().is_some_and(User::can_manage_tests);

    if post.status != PostStatus::Published && !can_preview {
        return Err(laravel::abort(404));
    }

    if post.status == PostStatus::Published {
        let next_views = post.view_count.saturating_add(1);
        let _ = update!(post {
            view_count: next_views,
        })
        .await;
    }

    let author_name = if let Some(uid) = post.user_id {
        User::find(uid)
            .await?
            .map(|u| u.name)
            .unwrap_or_else(|| "Đội ngũ Lexis TOEIC".to_owned())
    } else {
        "Đội ngũ Lexis TOEIC".to_owned()
    };

    let app_url = laravel::config().app.url.trim_end_matches('/').to_owned();
    let article_url = format!("{app_url}/cam-nang/{}", post.slug);
    let image_url = post
        .cover_image_url
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|u| {
            if u.starts_with("http://") || u.starts_with("https://") {
                u.to_owned()
            } else {
                format!("{app_url}/{}", u.trim_start_matches('/'))
            }
        })
        .unwrap_or_else(|| format!("{app_url}/brand/og-default.png"));

    let description = post
        .meta_description
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .or(post.excerpt.as_deref())
        .unwrap_or("Cẩm nang luyện thi TOEIC thực chiến tại Lexis TOEIC.");

    let mut page_head = Head::from(&post)
        .schema(
            Breadcrumbs::new()
                .item("Trang chủ", &app_url)
                .item("Cẩm nang TOEIC", format!("{app_url}/cam-nang"))
                .item(&post.title, &article_url),
        )
        .schema(
            Article::new()
                .headline(&post.title)
                .description(description)
                .image(&image_url)
                .url(&article_url)
                .author(Person::new().name(&author_name))
                .publisher(Organization::new().name("Lexis TOEIC").url(&app_url))
                .date_published(post.published_at.unwrap_or(post.created_at))
                .date_modified(post.updated_at),
        );

    if post.status != PostStatus::Published {
        page_head = page_head.hidden_from_robots();
    }
    head::merge(page_head);

    let rendered = render_article(&post.body);

    let related_posts: Vec<serde_json::Value> = Post::query()
        .filter(Post::status.eq(PostStatus::Published) & Post::id.ne(post.id))
        .order_by(Post::published_at.desc())
        .limit(4)
        .get()
        .await?
        .into_iter()
        .map(|p| {
            json!({
                "id": p.id,
                "title": p.title,
                "slug": p.slug,
                "category": p.category,
                "category_label": category_label(&p.category),
                "reading_minutes": p.reading_minutes,
                "published_date": p.published_at.unwrap_or(p.created_at).format("%d/%m/%Y"),
            })
        })
        .collect();

    let recommended_tests = Test::query()
        .filter(Test::status.eq(TestStatus::Published))
        .order_by(Test::attempt_count.desc())
        .order_by(Test::id.asc())
        .limit(3)
        .get()
        .await?;

    let published_date = post
        .published_at
        .unwrap_or(post.created_at)
        .format("%d/%m/%Y");
    let updated_date = post.updated_at.format("%d/%m/%Y");

    Ok(inertia::render(
        "Blog/Show",
        props! {
            article => json!({
                "id": post.id,
                "title": post.title,
                "slug": post.slug,
                "category": post.category,
                "category_label": category_label(&post.category),
                "excerpt": post.excerpt,
                "cover_image_url": post.cover_image_url,
                "cta_label": post.cta_label,
                "cta_url": post.cta_url,
                "reading_minutes": rendered.reading_minutes,
                "view_count": post.view_count,
                "status": post.status,
                "author_name": author_name,
                "published_date": published_date,
                "updated_date": updated_date,
                "html": rendered.html,
                "toc": rendered.toc,
            }),
            relatedPosts => related_posts,
            recommendedTests => recommended_tests,
        },
    ))
}
