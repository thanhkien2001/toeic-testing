use laravel::head::{Head, OgImage, OgType};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PostStatus {
    Draft,
    Published,
    Archived,
}

#[model(route_key = "slug")]
pub struct Post {
    pub id: u64,
    pub user_id: Option<u64>,
    pub title: String,
    pub slug: String,
    #[default]
    pub category: String,
    pub excerpt: Option<String>,
    pub body: String,
    pub cover_image_url: Option<String>,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    pub cta_label: Option<String>,
    pub cta_url: Option<String>,
    #[default]
    pub reading_minutes: u16,
    #[default]
    pub view_count: u32,
    #[default]
    pub status: PostStatus,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "user_id")]
    pub author: BelongsTo<Option<User>>,
}

impl From<&Post> for Head {
    fn from(post: &Post) -> Self {
        let title = post
            .meta_title
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&post.title);
        let description = post
            .meta_description
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .or(post.excerpt.as_deref())
            .unwrap_or("Cẩm nang luyện thi TOEIC thực chiến: mẹo làm từng Part, lộ trình tự học và phân tích thang điểm chuẩn ETS tại Lexis TOEIC.");

        let mut head = if title.chars().count() > 55 {
            Head::new().exact_title(title)
        } else {
            Head::new().title(title)
        }
        .description(description)
        .canonical()
        .og_type(OgType::Article);

        if let Some(cover) = post
            .cover_image_url
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            head = head.og_image(OgImage::new(cover).alt(&post.title).size(1200, 630));
        }

        if post.status != PostStatus::Published {
            head = head.hidden_from_robots();
        }

        head
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        let title = format!("Mẹo luyện thi TOEIC {}", fake.words(3));
        let slug = format!("cam-nang-toeic-{}", laravel::str::random(8).to_lowercase());

        create!(Post {
            title: &title,
            slug: &slug,
            category: "meo-thi",
            excerpt: Some("Hướng dẫn ngắn gọn giúp cải thiện điểm TOEIC nhanh chóng.".to_owned()),
            body: "## Tổng quan\n\nNội dung hướng dẫn chi tiết từng bước.".to_owned(),
            reading_minutes: 5u16,
            status: PostStatus::Published,
            published_at: Some(laravel::now()),
        })
    }
}
