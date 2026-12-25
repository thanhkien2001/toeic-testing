use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("question_reports", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_0900_ai_ci");

            table.id();
            table.foreign_id("test_id").constrained().cascade_on_delete();
            table.foreign_id("question_id").constrained().cascade_on_delete();
            table
                .foreign_id("user_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table.string("reason").length(50);
            table.text("message").nullable();
            table.string("status").length(20).default("open");
            table.text("admin_note").nullable();
            table.timestamps();

            table.index(["status", "created_at"]);
            table.index(["question_id"]);
        })
        .await
}
