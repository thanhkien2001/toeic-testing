use laravel::ai::{self, Schema};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Schema)]
pub struct TestBlueprint {
    /// Catchy SEO Vietnamese title for the TOEIC mock test.
    pub title: String,
    /// SEO meta title under 60 characters.
    pub meta_title: String,
    /// SEO meta description between 140 and 155 characters in Vietnamese.
    pub meta_description: String,
    /// Unique Vietnamese editorial summary of business themes and key traps in this test.
    pub summary: String,
    /// 6 distinct photorealistic scene descriptions for Part 1 images.
    pub part1_scenes: Vec<String>,
    /// 13 distinct office/travel/service scenarios for Part 3 dialogues.
    pub part3_topics: Vec<String>,
    /// 10 distinct talk types (voicemail, broadcast, tour, announcement) for Part 4.
    pub part4_topics: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Schema)]
pub struct GeneratedSingleQuestion {
    pub question_number: u16,
    pub content: Option<String>,
    pub option_a: String,
    pub option_b: String,
    pub option_c: String,
    pub option_d: Option<String>,
    pub correct_option: String,
    pub transcript: Option<String>,
    /// Detailed explanation in Vietnamese explaining why the answer is right and traps are wrong.
    pub explanation: String,
    pub skill_tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Schema)]
pub struct PartQuestionBatch {
    pub questions: Vec<GeneratedSingleQuestion>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Schema)]
pub struct CriticVerdict {
    pub question_number: u16,
    /// The option selected blindly by the critic without seeing the original key.
    pub chosen_option: String,
    pub confidence: f32,
    pub is_ambiguous: bool,
    pub critique_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Schema)]
pub struct CriticBatchReport {
    pub verdicts: Vec<CriticVerdict>,
}

#[ai::agent(
    instructions = "You are a senior ETS TOEIC assessment designer creating authentic New Format TOEIC Listening & Reading test blueprints with Vietnamese editorial metadata. Never duplicate company names or scenarios within the same test."
)]
pub struct ToeicBlueprintAgent;

impl ToeicBlueprintAgent {
    pub async fn plan(theme: &str, difficulty: &str) -> laravel::Result<TestBlueprint> {
        let prompt = format!(
            "Design a complete TOEIC New Format test blueprint.\nTheme focus: {theme}\nDifficulty: {difficulty}\nReturn exact Vietnamese SEO metadata, 6 Part 1 scenes, 13 Part 3 dialogue topics, and 10 Part 4 talk topics."
        );

        let response = ai::agent(
            "You are a senior ETS TOEIC assessment designer. Output strictly valid JSON matching the schema.",
        )
        .output::<TestBlueprint>()
        .prompt(prompt)
        .await?;

        Ok(response.output)
    }
}

#[ai::agent(
    instructions = "You are an independent TOEIC exam quality auditor. Solve each question blindly from the prompt alone and flag any ambiguity, multiple defensible answers, or unnatural phrasing."
)]
pub struct ToeicCriticAgent;

impl ToeicCriticAgent {
    pub async fn audit(questions_json: &str) -> laravel::Result<CriticBatchReport> {
        let prompt = format!(
            "Audit these TOEIC questions blindly (without seeing the answer key). Choose the single best answer and flag any ambiguous items:\n{questions_json}"
        );

        let response = ai::agent(
            "You are an independent TOEIC quality auditor. Solve blindly and flag ambiguity strictly.",
        )
        .output::<CriticBatchReport>()
        .prompt(prompt)
        .await?;

        Ok(response.output)
    }
}
