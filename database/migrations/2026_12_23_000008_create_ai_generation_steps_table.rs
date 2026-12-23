use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ai_generation_steps", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_0900_ai_ci");

            table.id();
            table
                .foreign_id("run_id")
                .references("ai_generation_runs")
                .cascade_on_delete();
            table.string("step_key").length(80);
            table.string("status").length(20).default("pending");
            table.tiny_integer("attempt_count").unsigned().default(0);
            table.string("provider").length(50).nullable();
            table.integer("input_tokens").unsigned().default(0);
            table.integer("output_tokens").unsigned().default(0);
            table.integer("tts_characters").unsigned().default(0);
            table.decimal("cost_usd", 10, 4).default(0);
            table.json("output_payload").nullable();
            table.text("error_message").nullable();
            table.timestamps();

            table.unique(["run_id", "step_key"]);
        })
        .await
}
