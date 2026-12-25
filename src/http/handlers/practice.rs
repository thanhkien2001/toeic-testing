use laravel::head::schema::{Breadcrumbs, Faq};
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Test, TestStatus};
use crate::support::scoring::{LISTENING_SCORE_TABLE, READING_SCORE_TABLE};

pub async fn show_part(Params(part): Params<u8>) -> laravel::Result<Page> {
    if !(1..=7).contains(&part) {
        return Err(laravel::abort(404));
    }

    let (title, subtitle, skill_group, question_range, tips) = match part {
        1 => (
            "Luyện Nghe TOEIC Part 1 — Mô Tả Tranh",
            "6 câu hỏi mô tả hành động & trạng thái vật thể. Nhận diện bẫy đồng âm và thì hiện tại tiếp diễn.",
            "Listening",
            "Câu 1 – 6",
            vec![
                "Quan sát nhanh chủ thể chính, tư thế tay và bối cảnh nền trước khi băng đọc.",
                "Cẩn thận bẫy thì hiện tại tiếp diễn bị động (is being + V3) với tranh chỉ có vật.",
                "Loại ngay phương án chứa từ phát âm gần giống vật thể trong ảnh nhưng sai nghĩa.",
            ],
        ),
        2 => (
            "Luyện Nghe TOEIC Part 2 — Hỏi & Đáp (3 Phương Án)",
            "25 câu hỏi-đáp nhanh chỉ gồm 3 lựa chọn A, B, C. Tập trung bắt từ để hỏi đầu câu và bẫy trả lời gián tiếp.",
            "Listening",
            "Câu 7 – 31",
            vec![
                "Lắng nghe 2–3 từ đầu tiên (Who, Where, When, Why, How, trợ động từ).",
                "Khoảng 30% đáp án đúng là câu trả lời gián tiếp (VD: 'I haven't checked yet').",
                "Cảnh giác phương án lặp lại nguyên từ hoặc từ đồng âm xuất hiện trong câu hỏi.",
            ],
        ),
        3 => (
            "Luyện Nghe TOEIC Part 3 — Hội Thoại Ngắn (2–3 Người)",
            "39 câu (13 hội thoại × 3 câu), bao gồm hội thoại 3 người và câu hỏi đối chiếu bảng/biểu đồ.",
            "Listening",
            "Câu 32 – 70",
            vec![
                "Đọc trước 3 câu hỏi trong 8 giây nghỉ để biết cần bắt thông tin của người nam hay nữ.",
                "Với câu có biểu đồ (Look at the graphic), thông tin nghe được thường là cột còn lại không hỏi trực tiếp.",
                "Chú ý các câu hỏi ý định người nói (What does the speaker mean when he says...).",
            ],
        ),
        4 => (
            "Luyện Nghe TOEIC Part 4 — Bài Nói Ngắn",
            "30 câu (10 bài nói × 3 câu) gồm tin nhắn thoại, thông báo sân bay, hướng dẫn tham quan và phát thanh.",
            "Listening",
            "Câu 71 – 100",
            vec![
                "Câu 1 thường hỏi mục đích/người nói là ai — đáp án xuất hiện trong 2 câu đầu tiên.",
                "Câu 3 thường hỏi hành động tiếp theo (What will listeners do next) — tập trung đoạn cuối.",
                "Tận dụng thời gian đọc Directions để lướt trước 3 câu đầu tiên (71–73).",
            ],
        ),
        5 => (
            "Luyện Đọc TOEIC Part 5 — Hoàn Thành Câu",
            "30 câu trắc nghiệm từ loại, ngữ pháp và từ vựng thương mại. Mục tiêu hoàn thành trong 10–12 phút.",
            "Reading",
            "Câu 101 – 130",
            vec![
                "Nhìn 4 đáp án trước: nếu cùng gốc từ (từ loại), chỉ cần xét 2–3 từ quanh chỗ trống.",
                "Dành thời gian dịch nghĩa sâu chỉ cho các câu từ vựng và liên từ/giới từ.",
                "Phân biệt kỹ giới từ (despite, because of) với liên từ (although, because).",
            ],
        ),
        6 => (
            "Luyện Đọc TOEIC Part 6 — Hoàn Thành Đoạn Văn",
            "16 câu (4 đoạn × 4 chỗ trống), kết hợp ngữ pháp, từ vựng theo ngữ cảnh và điền cả câu hoàn chỉnh.",
            "Reading",
            "Câu 131 – 146",
            vec![
                "Đọc liền mạch câu trước và câu sau chỗ trống, đặc biệt với câu điền cả câu hoàn chỉnh.",
                "Để ý đại từ thay thế (this, these, they, such) và thì động từ xuyên suốt đoạn văn.",
                "Không nên tốn quá 8 phút cho toàn bộ Part 6 để giữ quỹ thời gian cho Part 7.",
            ],
        ),
        _ => (
            "Luyện Đọc TOEIC Part 7 — Đọc Hiểu Đơn, Đôi & Ba",
            "54 câu đọc hiểu email, chuỗi tin nhắn, thông báo, hóa đơn và bài báo với bài đơn, đôi và ba văn bản.",
            "Reading",
            "Câu 147 – 200",
            vec![
                "Đọc câu hỏi để xác định từ khóa, scan theo đúng thứ tự văn bản (trừ câu NOT/inference).",
                "Ở bài đôi và bài ba, luôn có 1–2 câu yêu cầu nối dữ kiện giữa 2 văn bản (VD: ngày giờ, mã đơn, mức giá).",
                "Quản lý nhịp ~1 phút/câu, làm chắc nhóm bài đơn đầu tiên trước khi tăng tốc nhóm bài ba.",
            ],
        ),
    };

    let app_url = laravel::config().app.url.clone();

    head::merge(
        Head::new()
            .title(title)
            .description(subtitle)
            .canonical()
            .schema(
                Breadcrumbs::new()
                    .item("Trang chủ", &app_url)
                    .item(
                        format!("Luyện tập Part {part}"),
                        format!("{}/luyen-tap/part-{part}", app_url.trim_end_matches('/')),
                    ),
            ),
    );

    let tests = Test::query()
        .filter(Test::status.eq(TestStatus::Published))
        .order_by(Test::published_at.desc())
        .limit(12)
        .get()
        .await?;

    Ok(inertia::render(
        "Practice/PartLanding",
        props! {
            part,
            partInfo => json!({
                "part": part,
                "title": title,
                "subtitle": subtitle,
                "skill_group": skill_group,
                "question_range": question_range,
                "tips": tips,
            }),
            tests,
        },
    ))
}

pub async fn score_calculator() -> Page {
    let app_url = laravel::config().app.url.clone();
    let calc_url = format!(
        "{}/huong-dan/cach-tinh-diem-toeic",
        app_url.trim_end_matches('/')
    );

    head::merge(
        Head::new()
            .exact_title("Bảng Quy Đổi Điểm TOEIC 2026 (10–990) & Cách Tính Điểm | Lexis TOEIC")
            .description("Tra cứu bảng quy đổi điểm TOEIC Listening & Reading chuẩn ETS và tính ngay tổng điểm dự kiến cùng trình độ CEFR theo số câu đúng.")
            .canonical()
            .schema(
                Breadcrumbs::new()
                    .item("Trang chủ", &app_url)
                    .item("Bảng quy đổi điểm TOEIC", &calc_url),
            )
            .schema(
                Faq::new()
                    .question(
                        "Điểm TOEIC Listening & Reading được tính như thế nào?",
                        "Bài thi gồm 100 câu Listening và 100 câu Reading. Mỗi kỹ năng được quy đổi theo đường cong độ khó chuẩn hóa từ 5 đến 495 điểm, tổng điểm tối đa là 990 điểm (không nhân đều 5 điểm mỗi câu).",
                    )
                    .question(
                        "Đúng 100 câu TOEIC tổng cộng được bao nhiêu điểm?",
                        "Tùy phân bổ giữa Listening và Reading. Ví dụ nếu bạn đúng 50 câu Listening (245 điểm) và 50 câu Reading (225 điểm), tổng điểm tương đương khoảng 470/990 điểm.",
                    )
                    .question(
                        "Mức điểm TOEIC 650, 750, 850 tương đương trình độ CEFR nào?",
                        "Theo chuẩn quy đổi ETS: từ 550 điểm tương đương B1 (Trung cấp), từ 785 điểm tương đương B2 (Trung cao cấp), và từ 945 điểm tương đương C1 (Cao cấp).",
                    ),
            ),
    );

    inertia::render(
        "Guide/ScoreCalculator",
        props! {
            listeningTable => LISTENING_SCORE_TABLE.to_vec(),
            readingTable => READING_SCORE_TABLE.to_vec(),
        },
    )
}
