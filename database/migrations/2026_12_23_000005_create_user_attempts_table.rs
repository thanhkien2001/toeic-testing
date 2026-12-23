use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_attempts", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_0900_ai_ci");

            table.id();
            table.foreign_id("user_id").nullable().constrained().cascade_on_delete();
            table.char("guest_token").length(64).nullable();
            table.foreign_id("test_id").constrained().cascade_on_delete();
            table.string("mode").length(20).default("full");
            table.json("selected_parts");
            table.string("status").length(20).default("in_progress");

            table.integer("time_limit_seconds").unsigned().nullable();
            table.timestamp("started_at").use_current();
            table.timestamp("expires_at").nullable();
            table.integer("audio_position_ms").unsigned().default(0);
            table.timestamp("last_saved_at").nullable();
            table.timestamp("submitted_at").nullable();
            table.integer("time_spent_seconds").unsigned().default(0);

            table.small_integer("total_questions_assigned").unsigned().default(200);
            table.small_integer("answered_count").unsigned().default(0);
            table.small_integer("listening_correct").unsigned().nullable();
            table.small_integer("reading_correct").unsigned().nullable();
            table.small_integer("listening_score").unsigned().nullable();
            table.small_integer("reading_score").unsigned().nullable();
            table.small_integer("total_score").unsigned().nullable();
            table.decimal("accuracy_percent", 5, 2).nullable();
            table.json("part_breakdown").nullable();
            table.timestamps();

            table.index(["user_id", "started_at"]);
            table.index(["guest_token", "started_at"]);
            table.index(["test_id", "status"]);
        })
        .await
}
