use laravel::cache;
use laravel::prelude::*;

use crate::models::{Post, PostStatus, Test, TestStatus};

pub async fn robots() -> Response {
    let base = laravel::config().app.url.trim_end_matches('/').to_owned();
    let body = format!(
        "User-agent: *\nAllow: /\nDisallow: /attempts/\nDisallow: /ket-qua/\nDisallow: /tai-khoan/\nDisallow: /admin/\nDisallow: /api/\n\nSitemap: {base}/sitemap.xml\n"
    );

    body.with_headers([
        ("content-type", "text/plain; charset=utf-8"),
        ("cache-control", "public, max-age=86400"),
    ])
}

pub async fn sitemap() -> laravel::Result<Response> {
    let xml = cache::remember("seo:sitemap_xml", 1.hour(), async || {
        let base = laravel::config().app.url.trim_end_matches('/').to_owned();
        let tests = Test::query()
            .filter(Test::status.eq(TestStatus::Published))
            .order_by(Test::updated_at.desc())
            .get()
            .await?;

        let posts = Post::query()
            .filter(Post::status.eq(PostStatus::Published))
            .order_by(Post::updated_at.desc())
            .get()
            .await?;

        let mut out = String::from(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
"#,
        );

        let static_urls = [
            ("/", "1.0", "daily"),
            ("/de-thi-toeic", "0.9", "daily"),
            ("/cam-nang", "0.85", "daily"),
            ("/huong-dan/cach-tinh-diem-toeic", "0.7", "monthly"),
        ];

        for (path, prio, freq) in static_urls {
            out.push_str(&format!(
                "  <url><loc>{base}{path}</loc><changefreq>{freq}</changefreq><priority>{prio}</priority></url>\n"
            ));
        }

        for part in 1..=7 {
            out.push_str(&format!(
                "  <url><loc>{base}/luyen-tap/part-{part}</loc><changefreq>weekly</changefreq><priority>0.8</priority></url>\n"
            ));
        }

        for t in tests {
            let lastmod = t.updated_at.format("%Y-%m-%d");
            out.push_str(&format!(
                "  <url><loc>{base}/de-thi-toeic/{}</loc><lastmod>{lastmod}</lastmod><changefreq>weekly</changefreq><priority>0.8</priority></url>\n",
                t.slug
            ));
        }

        for p in posts {
            let lastmod = p.updated_at.format("%Y-%m-%d");
            out.push_str(&format!(
                "  <url><loc>{base}/cam-nang/{}</loc><lastmod>{lastmod}</lastmod><changefreq>weekly</changefreq><priority>0.8</priority></url>\n",
                p.slug
            ));
        }

        out.push_str("</urlset>\n");
        Ok::<String, laravel::Error>(out)
    })
    .await?;

    Ok(xml.with_headers([
        ("content-type", "application/xml; charset=utf-8"),
        ("cache-control", "public, max-age=3600"),
    ]))
}
