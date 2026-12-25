use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_0900_ai_ci");

            table.id();
            table
                .foreign_id("user_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table.string("title").length(255);
            table.string("slug").length(255).unique();
            table.string("category").length(80).default("meo-thi");
            table.text("excerpt").nullable();
            table.long_text("body");
            table.string("cover_image_url").length(500).nullable();
            table.string("meta_title").length(255).nullable();
            table.string("meta_description").length(500).nullable();
            table.string("cta_label").length(120).nullable();
            table.string("cta_url").length(255).nullable();
            table.small_integer("reading_minutes").unsigned().default(5);
            table.integer("view_count").unsigned().default(0);
            table.string("status").length(20).default("draft");
            table.timestamp("published_at").nullable();
            table.timestamps();

            table.index(["status", "published_at"]);
            table.index(["category", "status"]);
        })
        .await
}
