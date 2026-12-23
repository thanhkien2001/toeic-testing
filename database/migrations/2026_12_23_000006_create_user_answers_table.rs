use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_answers", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_0900_ai_ci");

            table.id();
            table
                .foreign_id("attempt_id")
                .references("user_attempts")
                .cascade_on_delete();
            table.foreign_id("question_id").constrained().cascade_on_delete();
            table.char("selected_option").length(1).nullable();
            table.boolean("is_correct").default(false);
            table.boolean("is_flagged").default(false);
            table.timestamps();

            table.unique(["attempt_id", "question_id"]);
        })
        .await
}
