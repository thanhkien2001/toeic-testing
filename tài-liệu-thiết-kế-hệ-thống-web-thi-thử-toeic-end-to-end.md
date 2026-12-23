# TÀI LIỆU THIẾT KẾ HỆ THỐNG WEB THI THỬ TOEIC (LISTENING & READING)

Tài liệu này cung cấp bản thiết kế kỹ thuật hoàn chỉnh từ đầu đến cuối (End-to-End) cho một nền tảng thi thử TOEIC trực tuyến, bao gồm: Kiến trúc hệ thống, Cơ sở dữ liệu, Chuẩn JSON, Hệ thống API, Thuật toán chấm điểm 10–990, Thiết kế UI/UX và Quy trình tạo đề bằng AI.

---

## 1. TỔNG QUAN & KIẾN TRÚC HỆ THỐNG

### 1.1. Các chế độ thi cốt lõi

1. **Full Test (Thi thử chuẩn 120 phút):**
   * 200 câu (100 Nghe - 45 phút, 100 Đọc - 75 phút).
   * Audio chạy liên tục (không cho phép tua lại/tạm dừng) để mô phỏng phòng thi thật.
   * Tự động nộp bài khi hết giờ và quy đổi ra điểm TOEIC thang 10–990.
2. **Practice Mode (Luyện tập từng Part):**
   * Người dùng tự chọn Part (VD: chỉ luyện Part 5 & 6) và tùy chọn giới hạn thời gian.
   * Cho phép tua audio, xem đáp án/transcript ngay sau khi nộp bài.

### 1.2. Tech Stack gợi ý (Tối ưu chi phí & tốc độ phát triển)

* **Frontend:** Next.js (React) + Tailwind CSS (hỗ trợ SEO tốt cho các trang đề thi, dễ làm giao diện chia đôi màn hình).
* **Backend:** Node.js (NestJS / Express) hoặc Python (FastAPI).
* **Database:** PostgreSQL hoặc MySQL 8+ (hỗ trợ tốt kiểu dữ liệu `JSON`/`JSONB`).
* **Lưu trữ Media (Audio/Ảnh):** Cloudflare R2 hoặc AWS S3 + CloudFront (Cloudflare R2 miễn phí băng thông tải ra - cực kỳ tiết kiệm cho file MP3).

---

## 2. THIẾT KẾ CƠ SỞ DỮ LIỆU (SQL SCHEMA)

Cấu trúc gồm **6 bảng cốt lõi**, giải quyết triệt để cả câu đơn (Part 1, 2, 5) lẫn câu nhóm nhiều đoạn văn/biểu đồ (Part 3, 4, 6, 7) và lưu trữ lịch sử làm bài.

```sql
-- 1. Bảng Người dùng
CREATE TABLE users (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    full_name VARCHAR(150) NOT NULL,
    role ENUM('user', 'admin') DEFAULT 'user',
    target_score INT DEFAULT 650,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 2. Bảng Đề thi
CREATE TABLE tests (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    title VARCHAR(255) NOT NULL,               -- VD: "TOEIC Practice Test 01"
    slug VARCHAR(255) UNIQUE NOT NULL,
    full_audio_url VARCHAR(500) NULL,          -- File audio gộp 45 phút cho Full Test
    duration_minutes INT DEFAULT 120,
    total_questions INT DEFAULT 200,
    is_published BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
);

-- 3. Bảng Nhóm câu hỏi (Dùng cho Part 3, 4, 6, 7)
CREATE TABLE question_groups (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    test_id BIGINT UNSIGNED NOT NULL,
    part TINYINT UNSIGNED NOT NULL,            -- 3, 4, 6, 7
    order_index INT NOT NULL,
    audio_url VARCHAR(500) NULL,               -- Audio riêng của đoạn hội thoại/bài nói (Part 3, 4)
    transcript TEXT NULL,                      -- Lời thoại tiếng Anh
    -- Mảng JSON chứa 1-3 đoạn văn hoặc biểu đồ:
    -- [{"type": "html|image", "title": "Email", "content": "..."}]
    passages JSON NULL,
    FOREIGN KEY (test_id) REFERENCES tests(id) ON DELETE CASCADE,
    INDEX idx_test_part (test_id, part)
);

-- 4. Bảng Câu hỏi (Dùng cho tất cả 7 Part - 200 câu/đề)
CREATE TABLE questions (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    test_id BIGINT UNSIGNED NOT NULL,
    group_id BIGINT UNSIGNED NULL,             -- NULL với Part 1, 2, 5; Có ID với Part 3, 4, 6, 7
    part TINYINT UNSIGNED NOT NULL,            -- 1 đến 7
    question_number INT NOT NULL,              -- 1 đến 200
    content TEXT NULL,                         -- Nội dung câu hỏi (Part 1, 2 có thể NULL)
    options JSON NOT NULL,                     -- {"A": "...", "B": "...", "C": "...", "D": "..."}
    correct_option CHAR(1) NOT NULL,           -- 'A', 'B', 'C', 'D'
    audio_url VARCHAR(500) NULL,               -- Audio riêng cho câu đơn (Part 1, 2)
    image_url VARCHAR(500) NULL,               -- Hình ảnh cho Part 1
    transcript TEXT NULL,                      -- Transcript riêng cho Part 1, 2
    explanation TEXT NULL,                     -- Giải thích chi tiết đáp án
    FOREIGN KEY (test_id) REFERENCES tests(id) ON DELETE CASCADE,
    FOREIGN KEY (group_id) REFERENCES question_groups(id) ON DELETE CASCADE,
    UNIQUE KEY uk_test_qnum (test_id, question_number),
    INDEX idx_group (group_id)
);

-- 5. Bảng Lượt làm bài (Lịch sử thi)
CREATE TABLE user_attempts (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    user_id BIGINT UNSIGNED NOT NULL,
    test_id BIGINT UNSIGNED NOT NULL,
    mode ENUM('full', 'practice') DEFAULT 'full',
    selected_parts JSON NULL,                  -- VD: [5, 6] nếu là practice mode
    status ENUM('in_progress', 'completed') DEFAULT 'in_progress',
    
    -- Kết quả chấm điểm
    listening_correct INT DEFAULT 0,
    reading_correct INT DEFAULT 0,
    listening_score INT DEFAULT 0,             -- Thang 5 - 495
    reading_score INT DEFAULT 0,               -- Thang 5 - 495
    total_score INT DEFAULT 0,                 -- Thang 10 - 990
    
    time_spent_seconds INT DEFAULT 0,
    started_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    submitted_at TIMESTAMP NULL,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (test_id) REFERENCES tests(id) ON DELETE CASCADE,
    INDEX idx_user_attempts (user_id, created_at)
);

-- 6. Bảng Chi tiết đáp án người dùng chọn
CREATE TABLE user_answers (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    attempt_id BIGINT UNSIGNED NOT NULL,
    question_id BIGINT UNSIGNED NOT NULL,
    selected_option CHAR(1) NULL,              -- 'A', 'B', 'C', 'D' hoặc NULL nếu bỏ trống
    is_correct BOOLEAN DEFAULT FALSE,
    is_flagged BOOLEAN DEFAULT FALSE,          -- Đánh dấu cắm cờ xem lại
    FOREIGN KEY (attempt_id) REFERENCES user_attempts(id) ON DELETE CASCADE,
    FOREIGN KEY (question_id) REFERENCES questions(id) ON DELETE CASCADE,
    UNIQUE KEY uk_attempt_question (attempt_id, question_id)
);
```

---

## 3. ĐỊNH DẠNG JSON CHUẨN (IMPORT ĐỀ THI)

Dùng cấu trúc này để nạp đề hàng loạt vào Database thông qua Admin Dashboard hoặc Script.

```json
{
  "title": "TOEIC Practice Test 01",
  "slug": "toeic-practice-test-01",
  "duration_minutes": 120,
  "full_audio_url": "https://cdn.example.com/tests/01/full.mp3",
  "parts": [
    {
      "part": 1,
      "type": "single",
      "questions": [
        {
          "question_number": 1,
          "image_url": "https://cdn.example.com/tests/01/p1_q1.jpg",
          "audio_url": "https://cdn.example.com/tests/01/p1_q1.mp3",
          "content": null,
          "options": { "A": "", "B": "", "C": "", "D": "" },
          "correct_option": "B",
          "transcript": "(A) He is typing on a laptop.\n(B) He is adjusting his glasses.\n(C) He is closing a folder.\n(D) He is wiping a desk.",
          "explanation": "Trong hình, người đàn ông đang đưa tay chỉnh kính (adjusting his glasses)."
        }
      ]
    },
    {
      "part": 2,
      "type": "single",
      "questions": [
        {
          "question_number": 7,
          "audio_url": "https://cdn.example.com/tests/01/p2_q7.mp3",
          "content": null,
          "options": { "A": "", "B": "", "C": "" },
          "correct_option": "A",
          "transcript": "Q: Where is the new printer located?\n(A) Across from the break room.\n(B) Yes, I printed ten copies.\n(C) Around 3:00 P.M.",
          "explanation": "Câu hỏi 'Where' hỏi về địa điểm -> Chọn (A)."
        }
      ]
    },
    {
      "part": 3,
      "type": "group",
      "groups": [
        {
          "order_index": 1,
          "audio_url": "https://cdn.example.com/tests/01/p3_g1.mp3",
          "transcript": "W: Hi Mark, did you check the updated schedule?\nM: Yes, the marketing meeting was moved to Room 204...",
          "passages": [
            {
              "type": "image",
              "title": "Conference Room Schedule",
              "content": "https://cdn.example.com/tests/01/p3_g1_chart.png"
            }
          ],
          "questions": [
            {
              "question_number": 32,
              "content": "Where will the marketing meeting take place?",
              "options": {
                "A": "Room 101",
                "B": "Room 204",
                "C": "The main auditorium",
                "D": "The lobby"
              },
              "correct_option": "B",
              "explanation": "Người đàn ông nói: 'the marketing meeting was moved to Room 204'."
            }
          ]
        }
      ]
    },
    {
      "part": 5,
      "type": "single",
      "questions": [
        {
          "question_number": 101,
          "content": "All employees must submit their expense reports _______ Friday afternoon.",
          "options": { "A": "by", "B": "until", "C": "since", "D": "at" },
          "correct_option": "A",
          "explanation": "'by + mốc thời gian' mang nghĩa trước/muộn nhất là (deadline)."
        }
      ]
    },
    {
      "part": 7,
      "type": "group",
      "groups": [
        {
          "order_index": 1,
          "passages": [
            {
              "type": "html",
              "title": "Email",
              "content": "<p><strong>To:</strong> All Staff<br><strong>Subject:</strong> Office Renovation</p><p>Please be advised that the 3rd floor will be closed next Monday...</p>"
            },
            {
              "type": "html",
              "title": "Notice",
              "content": "<p>Temporary workstations are available on the 5th floor...</p>"
            }
          ],
          "questions": [
            {
              "question_number": 176,
              "content": "What is the main purpose of the email?",
              "options": {
                "A": "To announce a promotion",
                "B": "To inform staff about a renovation",
                "C": "To request budget approval",
                "D": "To cancel a holiday"
              },
              "correct_option": "B",
              "explanation": "Tiêu đề email ghi rõ 'Office Renovation'."
            }
          ]
        }
      ]
    }
  ]
}
```

---

## 4. THIẾT KẾ REST API

### 4.1. Luồng Thi thử (User)

* `GET /api/tests` — Lấy danh sách đề thi (có phân trang, lọc theo trạng thái đã làm/chưa làm).
* `POST /api/tests/:id/start` — Khởi tạo 1 `user_attempt` mới.
  * *Body:* `{ "mode": "full" | "practice", "selected_parts": [1,2,3,4,5,6,7] }`
  * *Response:* Trả về `attempt_id` và toàn bộ dữ liệu câu hỏi. **LƯU Ý BẢO MẬT:** Tuyệt đối strip (xóa) các trường `correct_option`, `transcript`, `explanation` trước khi trả về.
* `PATCH /api/attempts/:attempt_id/save-progress` — Tự động lưu nháp đáp án sau mỗi 30 giây hoặc khi người dùng chọn đáp án (tránh mất bài khi rớt mạng/F5).
* `POST /api/attempts/:attempt_id/submit` — Nộp bài, hệ thống tự động đối chiếu đáp án, tính điểm thang 10–990, cập nhật `status = 'completed'`.
* `GET /api/attempts/:attempt_id/result` — Xem kết quả chi tiết: điểm số, phân tích tỷ lệ đúng từng Part, kèm đầy đủ `correct_option`, `transcript`, `explanation`.

### 4.2. Luồng Quản trị (Admin)

* `POST /api/admin/tests/import` — Nhận file JSON chuẩn ở Mục 3 và insert vào 3 bảng `tests`, `question_groups`, `questions` trong 1 Database Transaction.
* `POST /api/admin/media/upload` — Upload hình ảnh/MP3 lên Cloudflare R2 / S3 và trả về URL.

---

## 5. THUẬT TOÁN QUY ĐỔI ĐIỂM TOEIC (THANG 10–990)

Điểm TOEIC thực tế không nhân tuyến tính (mỗi câu 5 điểm) mà quy đổi theo đường cong chuẩn (Listening thường dễ đạt điểm tối đa 495 hơn Reading). Dưới đây là hàm quy đổi chuẩn sát với đề ETS để tích hợp vào Backend:

```javascript
// Bảng quy đổi chuẩn tham khảo theo ETS (Index = số câu đúng từ 0 đến 100)
const LISTENING_SCORE_TABLE = [
  5, 5, 5, 5, 5, 5, 5, 10, 15, 20,       // 0 - 9
  25, 30, 35, 40, 45, 50, 55, 60, 65, 70, // 10 - 19
  75, 80, 85, 90, 95, 100, 105, 110, 115, 120, // 20 - 29
  125, 130, 135, 140, 145, 150, 155, 160, 165, 170, // 30 - 39
  175, 180, 185, 190, 195, 200, 205, 210, 215, 220, // 40 - 49
  225, 230, 235, 240, 245, 250, 255, 260, 265, 270, // 50 - 59
  275, 280, 285, 290, 295, 300, 305, 310, 315, 320, // 60 - 69
  325, 330, 335, 340, 345, 350, 355, 360, 365, 370, // 70 - 79
  375, 380, 385, 390, 395, 400, 405, 415, 425, 435, // 80 - 89
  445, 455, 465, 475, 485, 490, 495, 495, 495, 495, 495 // 90 - 100
];

const READING_SCORE_TABLE = [
  5, 5, 5, 5, 5, 5, 5, 5, 5, 5,           // 0 - 9
  10, 15, 20, 25, 30, 35, 40, 45, 50, 55, // 10 - 19
  60, 65, 70, 75, 80, 85, 90, 95, 100, 105, // 20 - 29
  110, 115, 120, 125, 130, 135, 140, 145, 150, 155, // 30 - 39
  160, 165, 170, 175, 180, 185, 190, 195, 200, 205, // 40 - 49
  210, 215, 220, 225, 230, 235, 240, 245, 250, 255, // 50 - 59
  260, 265, 270, 275, 280, 285, 290, 295, 300, 305, // 60 - 69
  310, 315, 320, 325, 330, 335, 340, 345, 350, 355, // 70 - 79
  360, 365, 370, 375, 380, 385, 390, 395, 405, 415, // 80 - 89
  425, 435, 445, 455, 465, 475, 480, 485, 490, 495, 495 // 90 - 100
];

function calculateToeicScore(listeningCorrect, readingCorrect) {
  const lScore = LISTENING_SCORE_TABLE[Math.min(100, Math.max(0, listeningCorrect))];
  const rScore = READING_SCORE_TABLE[Math.min(100, Math.max(0, readingCorrect))];
  return {
    listening_score: lScore,
    reading_score: rScore,
    total_score: lScore + rScore
  };
}
```

---

## 6. THIẾT KẾ GIAO DIỆN (UI/UX) PHÒNG THI

Để mang lại trải nghiệm làm bài tốt nhất (tương tự Study4, Testglider), giao diện phòng thi cần có 3 khu vực chính:

1. **Top Bar (Cố định phía trên):**
   * Tên đề thi + Tab chuyển nhanh giữa các Part (Part 1 -> Part 7).
   * Đồng hồ đếm ngược (chuyển màu đỏ khi còn dưới 5 phút, tự động gọi API nộp bài khi về `00:00`).
   * Nút **Nộp bài** (có popup xác nhận số câu chưa làm).
2. **Main Content (Khu vực làm bài):**
   * **Part 1, 2, 5:** Hiển thị 1 cột ở giữa.
   * **Part 3, 4 (có biểu đồ) & Part 6, 7:** **Chia đôi màn hình (Split-screen)** với 2 thanh cuộn độc lập:
     * *Cột trái (55%):* Hiển thị đoạn văn / Email / Biểu đồ (hỗ trợ bôi đen highlight từ khóa).
     * *Cột phải (45%):* Hiển thị 3–5 câu hỏi tương ứng.
   * **Trình phát Audio:** Ở chế độ Full Test, khóa thanh tua (seek bar) và nút tạm dừng; ở chế độ Practice, cho phép tua lại 5s/10s và chỉnh tốc độ (0.75x, 1.0x, 1.25x).
3. **Right Sidebar (Bảng điều hướng 200 câu):**
   * Lưới các ô số từ 1 đến 200.
   * Màu sắc trạng thái: Trắng (chưa làm), Xanh dương (đã chọn đáp án), Vàng/Cắm cờ (cần xem lại). Bấm vào số nào sẽ cuộn mượt đến câu đó.

---

## 7. QUY TRÌNH TẠO ĐỀ THI & FILE NGHE BẰNG AI (AN TOÀN BẢN QUYỀN)

Nếu chưa có ngân sách thuê giáo viên viết đề, bạn có thể áp dụng pipeline tự động hóa sau:

1. **Sinh đề bằng LLM (Gemini / GPT / Claude):**
   * Chia nhỏ prompt theo từng Part để đảm bảo độ chính xác và không bị giới hạn độ dài.
   * Yêu cầu AI trả về đúng định dạng JSON ở Mục 3, kèm theo trường `explanation` bằng tiếng Việt.
2. **Sinh Audio bằng Text-to-Speech (TTS):**
   * Dùng OpenAI TTS, Google Cloud TTS hoặc ElevenLabs.
   * Với **Part 3 (Hội thoại 2–3 người)**: Dùng script Python tách từng dòng thoại (`M:`, `W:`), gọi API TTS với các giọng đọc khác nhau (Anh, Mỹ, Úc, Canada), sau đó dùng thư viện `pydub` hoặc `FFmpeg` ghép nối lại kèm khoảng nghỉ 0.5s giữa các lượt nói.
3. **Sinh ảnh Part 1:**
   * Dùng AI tạo ảnh (Imagen / Midjourney / Flux) theo mô tả bối cảnh công sở, đường phố, nhà hàng... sau đó mới viết 4 câu mô tả (1 đúng, 3 bẫy) khớp với ảnh đã tạo.
4. **Kiểm duyệt (Human-in-the-loop):**
   * Bắt buộc kiểm tra lại đáp án đúng/sai và độ tự nhiên của câu hỏi trước khi đặt `is_published = TRUE`.

---

## 8. LỘ TRÌNH TRIỂN KHAI (ROADMAP)

* **Giai đoạn 1 (Tuần 1–2) - Core Backend & Database:** Khởi tạo DB theo Schema ở Mục 2, viết API Import JSON, API lấy đề (ẩn đáp án) và API chấm điểm.
* **Giai đoạn 2 (Tuần 3–4) - Phòng thi Frontend:** Xây dựng giao diện làm bài (Split-screen cho Part 6–7, Audio Player, Bảng điều hướng 200 câu, Đồng hồ đếm ngược, Auto-save).
* **Giai đoạn 3 (Tuần 5) - Nội dung & Trang Kết quả:** Dùng AI + TTS tạo 2–3 bộ Full Test hoàn chỉnh nạp vào hệ thống. Hoàn thiện trang xem kết quả, transcript và giải thích chi tiết.
* **Giai đoạn 4 (Tuần 6+) - Nâng cấp:** Thêm thống kê tiến độ học tập theo từng Part, lưu từ vựng/câu sai (Flashcard), tối ưu SEO và triển khai thanh toán gói Premium (nếu kinh doanh).