use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("question_groups", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_0900_ai_ci");

            table.id();
            table.foreign_id("test_id").constrained().cascade_on_delete();
            table.tiny_integer("part").unsigned();
            table.small_integer("order_index").unsigned();

            table.string("audio_url").length(500).nullable();
            table.integer("audio_start_ms").unsigned().nullable();
            table.integer("audio_end_ms").unsigned().nullable();
            table.tiny_integer("speaker_count").unsigned().nullable();
            table.boolean("has_graphic").default(false);
            table.text("transcript").nullable();
            table.json("passages").nullable();
            table.timestamps();

            table.unique(["test_id", "part", "order_index"]);
            table.index(["test_id", "part"]);
        })
        .await
}
