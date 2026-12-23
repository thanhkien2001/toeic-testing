use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ai_generation_runs", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_0900_ai_ci");

            table.id();
            table.foreign_id("test_id").constrained().cascade_on_delete();
            table.string("workflow_id").length(100).nullable();
            table.string("status").length(20).default("queued");
            table.json("config");
            table.decimal("total_cost_usd", 10, 4).default(0);
            table.text("error_message").nullable();
            table.timestamp("started_at").nullable();
            table.timestamp("finished_at").nullable();
            table.timestamps();

            table.index(["test_id", "created_at"]);
        })
        .await
}
