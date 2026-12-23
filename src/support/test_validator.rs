use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::models::{Question, QuestionGroup, Test};

#[derive(Debug, Clone, Serialize)]
pub struct ValidationReport {
    pub is_valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

pub fn validate_for_publish(
    test: &Test,
    groups: &[QuestionGroup],
    questions: &[Question],
    strict_200_mode: bool,
) -> ValidationReport {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    if test.title.trim().is_empty() {
        errors.push("Thiếu tiêu đề đề thi (title).".into());
    }
    if test.slug.trim().is_empty() {
        errors.push("Thiếu đường dẫn SEO (slug).".into());
    }
    if test.meta_title.as_deref().unwrap_or("").trim().is_empty() {
        warnings.push("Nên bổ sung meta_title riêng cho SEO.".into());
    }
    if test.meta_description.as_deref().unwrap_or("").trim().is_empty() {
        warnings.push("Nên bổ sung meta_description (140–155 ký tự) cho SEO.".into());
    }
    if test.summary.as_deref().unwrap_or("").trim().is_empty() {
        warnings.push("Nên có đoạn summary mô tả chủ đề đặc trưng để tránh thin content.".into());
    }

    if strict_200_mode && questions.len() != 200 {
        errors.push(format!(
            "Full Test chuẩn phải có đủ 200 câu hỏi (hiện có {}).",
            questions.len()
        ));
    }

    let groups_by_id: BTreeMap<u64, &QuestionGroup> = groups.iter().map(|g| (g.id, g)).collect();
    let mut seen_numbers = BTreeSet::new();
    let mut part_counts: BTreeMap<u8, usize> = BTreeMap::new();

    for q in questions {
        if !seen_numbers.insert(q.question_number) {
            errors.push(format!("Trùng số thứ tự câu hỏi #{}.", q.question_number));
        }

        *part_counts.entry(q.part).or_insert(0) += 1;

        let expected_keys: &[&str] = if q.part == 2 {
            &["A", "B", "C"]
        } else {
            &["A", "B", "C", "D"]
        };

        for key in expected_keys {
            if !q.options.0.contains_key(*key) {
                errors.push(format!(
                    "Câu #{} (Part {}) thiếu phương án {}.",
                    q.question_number, q.part, key
                ));
            }
        }

        if q.part == 2 && q.options.0.contains_key("D") {
            errors.push(format!(
                "Câu #{} (Part 2) chỉ được phép có 3 phương án A, B, C.",
                q.question_number
            ));
        }

        if !q.options.0.contains_key(&q.correct_option) {
            errors.push(format!(
                "Câu #{}: correct_option '{}' không nằm trong danh sách options.",
                q.question_number, q.correct_option
            ));
        }

        if q.explanation.as_deref().unwrap_or("").trim().is_empty() {
            warnings.push(format!("Câu #{} chưa có giải thích tiếng Việt.", q.question_number));
        }

        if matches!(q.part, 3 | 4 | 6 | 7) {
            match q.group_id {
                None => errors.push(format!(
                    "Câu #{} (Part {}) bắt buộc thuộc một question_group.",
                    q.question_number, q.part
                )),
                Some(gid) => match groups_by_id.get(&gid) {
                    None => errors.push(format!(
                        "Câu #{} trỏ tới group_id={} không tồn tại.",
                        q.question_number, gid
                    )),
                    Some(g) if g.part == 6 => {
                        let marker = format!("[[{}]]", q.question_number);
                        let has_marker = g
                            .passages
                            .as_ref()
                            .is_some_and(|p| p.0.iter().any(|item| item.content.contains(&marker)));
                        if !has_marker {
                            errors.push(format!(
                                "Part 6 nhóm #{}: đoạn văn thiếu placeholder '{}'.",
                                g.order_index, marker
                            ));
                        }
                    }
                    _ => {}
                },
            }
        }

        if let (Some(start), Some(end)) = (q.audio_start_ms, q.audio_end_ms)
            && start >= end
        {
            errors.push(format!(
                "Câu #{}: audio_start_ms ({start}) phải nhỏ hơn audio_end_ms ({end}).",
                q.question_number
            ));
        }
    }

    if strict_200_mode {
        let expected_parts = [
            (1u8, 6usize),
            (2, 25),
            (3, 39),
            (4, 30),
            (5, 30),
            (6, 16),
            (7, 54),
        ];
        for (part, expected) in expected_parts {
            let actual = part_counts.get(&part).copied().unwrap_or(0);
            if actual != expected {
                errors.push(format!(
                    "Part {part} cần đúng {expected} câu (hiện có {actual})."
                ));
            }
        }
    }

    ValidationReport {
        is_valid: errors.is_empty(),
        errors,
        warnings,
    }
}
