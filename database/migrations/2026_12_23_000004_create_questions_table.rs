use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("questions", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_0900_ai_ci");

            table.id();
            table.foreign_id("test_id").constrained().cascade_on_delete();
            table
                .foreign_id("group_id")
                .nullable()
                .references("question_groups")
                .cascade_on_delete();
            table.tiny_integer("part").unsigned();
            table.small_integer("question_number").unsigned();
            table.text("content").nullable();
            table.json("options");
            table.char("correct_option").length(1);

            table.string("audio_url").length(500).nullable();
            table.integer("audio_start_ms").unsigned().nullable();
            table.integer("audio_end_ms").unsigned().nullable();
            table.string("image_url").length(500).nullable();

            table.text("transcript").nullable();
            table.text("explanation").nullable();
            table.json("skill_tags").nullable();
            table.timestamps();

            table.unique(["test_id", "question_number"]);
            table.index(["test_id", "part"]);
            table.index("group_id");
        })
        .await
}
