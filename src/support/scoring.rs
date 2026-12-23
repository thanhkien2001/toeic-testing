use std::collections::BTreeMap;

use serde::Serialize;

use crate::models::{PartBreakdownItem, Question, UserAnswer};

pub const LISTENING_SCORE_TABLE: [u16; 101] = [
    5, 5, 5, 5, 5, 5, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60, 65, 70, 75, 80, 85, 90, 95,
    100, 105, 110, 115, 120, 125, 130, 135, 140, 145, 150, 155, 160, 165, 170, 175, 180, 185, 190,
    195, 200, 205, 210, 215, 220, 225, 230, 235, 240, 245, 250, 255, 260, 265, 270, 275, 280, 285,
    290, 295, 300, 305, 310, 315, 320, 325, 330, 335, 340, 345, 350, 355, 360, 365, 370, 375, 380,
    385, 390, 395, 400, 405, 415, 425, 435, 445, 455, 465, 475, 485, 490, 495, 495, 495, 495, 495,
];

pub const READING_SCORE_TABLE: [u16; 101] = [
    5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60, 65, 70, 75, 80, 85,
    90, 95, 100, 105, 110, 115, 120, 125, 130, 135, 140, 145, 150, 155, 160, 165, 170, 175, 180,
    185, 190, 195, 200, 205, 210, 215, 220, 225, 230, 235, 240, 245, 250, 255, 260, 265, 270, 275,
    280, 285, 290, 295, 300, 305, 310, 315, 320, 325, 330, 335, 340, 345, 350, 355, 360, 365, 370,
    375, 380, 385, 390, 395, 405, 415, 425, 435, 445, 455, 465, 475, 480, 485, 490, 495, 495,
];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScoreResult {
    pub listening_correct: u16,
    pub reading_correct: u16,
    pub listening_score: Option<u16>,
    pub reading_score: Option<u16>,
    pub total_score: Option<u16>,
    pub accuracy_percent: f64,
    pub answered_count: u16,
    pub part_breakdown: Vec<PartBreakdownItem>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SkillWeakness {
    pub tag: String,
    pub correct: u16,
    pub total: u16,
    pub accuracy_percent: f64,
}

pub fn calculate_toeic_scores(
    is_full_test: bool,
    listening_correct: u16,
    reading_correct: u16,
    total_assigned: u16,
) -> (Option<u16>, Option<u16>, Option<u16>, f64) {
    let total_correct = listening_correct + reading_correct;
    let accuracy_percent = if total_assigned == 0 {
        0.0
    } else {
        ((total_correct as f64 / total_assigned as f64) * 10_000.0).round() / 100.0
    };

    if !is_full_test {
        return (None, None, None, accuracy_percent);
    }

    let l_score = LISTENING_SCORE_TABLE[listening_correct.min(100) as usize];
    let r_score = READING_SCORE_TABLE[reading_correct.min(100) as usize];

    (
        Some(l_score),
        Some(r_score),
        Some(l_score + r_score),
        accuracy_percent,
    )
}

pub fn grade_attempt(
    is_full_test: bool,
    questions: &[Question],
    answers_by_question: &BTreeMap<u64, UserAnswer>,
) -> ScoreResult {
    let mut listening_correct: u16 = 0;
    let mut reading_correct: u16 = 0;
    let mut answered_count: u16 = 0;
    let mut part_stats: BTreeMap<u8, (u16, u16, u16)> = BTreeMap::new();

    for q in questions {
        let entry = part_stats.entry(q.part).or_insert((0, 0, 0));
        entry.1 += 1;

        if let Some(ans) = answers_by_question.get(&q.id)
            && let Some(sel) = ans.selected_option.as_deref()
        {
            answered_count += 1;
            entry.2 += 1;

            if sel.eq_ignore_ascii_case(&q.correct_option) {
                entry.0 += 1;
                if q.part <= 4 {
                    listening_correct += 1;
                } else {
                    reading_correct += 1;
                }
            }
        }
    }

    let part_breakdown = part_stats
        .into_iter()
        .map(|(part, (correct, total, answered))| {
            let acc = if total == 0 {
                0.0
            } else {
                ((correct as f64 / total as f64) * 10_000.0).round() / 100.0
            };
            PartBreakdownItem {
                part,
                correct,
                total,
                answered,
                accuracy_percent: acc,
            }
        })
        .collect();

    let (listening_score, reading_score, total_score, accuracy_percent) = calculate_toeic_scores(
        is_full_test,
        listening_correct,
        reading_correct,
        questions.len() as u16,
    );

    ScoreResult {
        listening_correct,
        reading_correct,
        listening_score,
        reading_score,
        total_score,
        accuracy_percent,
        answered_count,
        part_breakdown,
    }
}

pub fn compute_skill_weaknesses(
    questions: &[Question],
    answers_by_question: &BTreeMap<u64, UserAnswer>,
) -> Vec<SkillWeakness> {
    let mut tag_stats: BTreeMap<String, (u16, u16)> = BTreeMap::new();

    for q in questions {
        let Some(tags) = q.skill_tags.as_ref() else {
            continue;
        };

        let is_correct = answers_by_question
            .get(&q.id)
            .and_then(|a| a.selected_option.as_deref())
            .is_some_and(|sel| sel.eq_ignore_ascii_case(&q.correct_option));

        for tag in &tags.0 {
            let entry = tag_stats.entry(tag.clone()).or_insert((0, 0));
            entry.1 += 1;
            if is_correct {
                entry.0 += 1;
            }
        }
    }

    let mut list: Vec<SkillWeakness> = tag_stats
        .into_iter()
        .map(|(tag, (correct, total))| SkillWeakness {
            tag,
            correct,
            total,
            accuracy_percent: ((correct as f64 / total as f64) * 10_000.0).round() / 100.0,
        })
        .collect();

    list.sort_by(|a, b| {
        a.accuracy_percent
            .total_cmp(&b.accuracy_percent)
            .then_with(|| b.total.cmp(&a.total))
    });
    list.truncate(8);
    list
}
