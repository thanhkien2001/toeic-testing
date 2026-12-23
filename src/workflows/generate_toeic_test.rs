use laravel::model::{create, update};
use laravel::queue::Queueable;
use laravel::workflow::{Run, workflow};
use serde_json::json;

use crate::ai::agents::toeic_generator::{TestBlueprint, ToeicBlueprintAgent};
use crate::models::{AiGenerationRun, AiGenerationStep, AiRunStatus, AiStepStatus, Test, TestStatus};

#[derive(Queueable)]
pub struct GenerateToeicTest {
    pub run_id: u64,
    pub test_id: u64,
    pub theme: String,
    pub difficulty: String,
}

#[workflow(name = "toeic.generate_test")]
impl GenerateToeicTest {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.step("mark_running", self.mark_run_started()).await?;

        let blueprint = run
            .step("generate_blueprint", self.step_generate_blueprint())
            .await?;

        run.step("apply_blueprint_metadata", self.apply_blueprint(&blueprint))
            .await?;

        run.step("mark_needs_review", self.mark_needs_review()).await?;

        Ok(())
    }

    async fn mark_run_started(&self) -> laravel::Result<()> {
        let mut ai_run = AiGenerationRun::find_or_fail(self.run_id).await?;
        update!(ai_run {
            status: AiRunStatus::Running,
            started_at: Some(laravel::now().timestamp()),
        })
        .await?;
        Ok(())
    }

    async fn step_generate_blueprint(&self) -> laravel::Result<TestBlueprint> {
        let mut step = create!(AiGenerationStep {
            run_id: self.run_id,
            step_key: "blueprint",
            status: AiStepStatus::Running,
            attempt_count: 1u8,
            provider: Some("laravel_ai".to_owned()),
        })
        .await?;

        match ToeicBlueprintAgent::plan(&self.theme, &self.difficulty).await {
            Ok(blueprint) => {
                update!(step {
                    status: AiStepStatus::Succeeded,
                    output_payload: Some(serde_json::to_value(&blueprint)?),
                })
                .await?;
                Ok(blueprint)
            }
            Err(err) => {
                update!(step {
                    status: AiStepStatus::Failed,
                    error_message: Some(err.to_string()),
                })
                .await?;
                Err(err)
            }
        }
    }

    async fn apply_blueprint(&self, blueprint: &TestBlueprint) -> laravel::Result<()> {
        let mut test = Test::find_or_fail(self.test_id).await?;
        update!(test {
            title: &blueprint.title,
            meta_title: Some(blueprint.meta_title.clone()),
            meta_description: Some(blueprint.meta_description.clone()),
            summary: Some(blueprint.summary.clone()),
            status: TestStatus::Reviewing,
        })
        .await?;

        let _ = create!(AiGenerationStep {
            run_id: self.run_id,
            step_key: "blueprint_applied",
            status: AiStepStatus::Succeeded,
            attempt_count: 1u8,
            output_payload: Some(json!({ "part1_scenes": blueprint.part1_scenes.len() })),
        })
        .await?;

        Ok(())
    }

    async fn mark_needs_review(&self) -> laravel::Result<()> {
        let mut ai_run = AiGenerationRun::find_or_fail(self.run_id).await?;
        update!(ai_run {
            status: AiRunStatus::NeedsReview,
            finished_at: Some(laravel::now().timestamp()),
        })
        .await?;
        Ok(())
    }
}
