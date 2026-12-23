use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tests", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_0900_ai_ci");

            table.id();
            table.string("title");
            table.string("slug").unique();
            table.string("status").length(20).default("draft");
            table.string("source").length(20).default("ai_generated");
            table.string("category").length(80).default("ets-style-2026");
            table.string("difficulty").length(20).default("standard");
            table.json("tags").nullable();

            table.string("meta_title").nullable();
            table.string("meta_description").length(500).nullable();
            table.text("summary").nullable();
            table.string("thumbnail_url").length(500).nullable();

            table.string("full_audio_url").length(500).nullable();
            table.integer("full_audio_duration_ms").unsigned().nullable();
            table.small_integer("duration_minutes").unsigned().default(120);
            table.small_integer("total_questions").unsigned().default(200);
            table.integer("attempt_count").unsigned().default(0);

            table.timestamp("published_at").nullable();
            table.timestamps();

            table.index(["status", "published_at"]);
            table.index(["category", "status"]);
        })
        .await
}
