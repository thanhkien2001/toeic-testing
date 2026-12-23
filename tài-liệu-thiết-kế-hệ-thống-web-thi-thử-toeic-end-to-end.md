# TÀI LIỆU THIẾT KẾ HỆ THỐNG WEB THI THỬ TOEIC (END-TO-END)

> **Phiên bản:** 2.0 (Chốt kiến trúc triển khai thực tế)  
> **Stack chính thức:** Laravel Rust (Axum + Tokio) · Inertia.js + Vue 3 + Tailwind CSS (Vite + SSR) · MySQL 8.0+ (`utf8mb4`) · Cloudflare R2 + CDN · AI Generation Pipeline (100% AI-rendered tests + Human Review)

Tài liệu này là bản thiết kế tổng thể (Master Spec) cho nền tảng thi thử TOEIC Listening & Reading trực tuyến. Các đặc tả kỹ thuật chuyên sâu được tách thành 4 tài liệu con trong thư mục `docs/`:

1. [01-ai-generation-pipeline.md](docs/01-ai-generation-pipeline.md) — Đặc tả Pipeline AI sinh 100% đề thi, hình ảnh, Audio TTS, FFmpeg cue-points & Durable Workflows.
2. [02-frontend-inertia-vue3-spec.md](docs/02-frontend-inertia-vue3-spec.md) — Đặc tả Frontend Inertia.js + Vue 3 + SSR, kiến trúc Phòng thi, Audio Controller & Auto-save.
3. [03-technical-seo-spec.md](docs/03-technical-seo-spec.md) — Đặc tả Technical SEO cho Inertia SSR, URL taxonomy, Schema JSON-LD, Sitemap & chống lỗi Thin Content AI.
4. [04-security-validation-ops-spec.md](docs/04-security-validation-ops-spec.md) — Đặc tả Bảo mật (Sanitize HTML/XSS, chống IDOR/gian lận), Validation cứng 200 câu, MySQL 8 & Deployment.

---

## 1. TỔNG QUAN & KIẾN TRÚC HỆ THỐNG

### 1.1. Các chế độ thi cốt lõi

1. **Full Test (Thi thử chuẩn 120 phút):**
   - Đủ **200 câu** (100 câu Listening ~45 phút, 100 câu Reading 75 phút) theo đúng ma trận TOEIC New Format.
   - Audio phát liên tục từ `full_audio_url` (khóa thanh tua và nút tạm dừng) để mô phỏng phòng thi thật; lưu vị trí phát để khôi phục nếu người dùng F5/rớt mạng.
   - Đồng hồ đếm ngược đồng bộ theo `expires_at` của server, tự động nộp bài khi hết giờ và quy đổi ra điểm TOEIC thang **10–990**.
2. **Practice Mode (Luyện tập từng Part):**
   - Người dùng chọn 1 hoặc nhiều Part (VD: chỉ luyện Part 5 & 6) và tùy chọn giới hạn thời gian (`time_limit_seconds` hoặc không giới hạn `NULL`).
   - Cho phép tua audio, chỉnh tốc độ (`0.75x`, `1.0x`, `1.25x`, `1.5x`), nghe lại từng câu/nhóm theo `audio_start_ms`–`audio_end_ms`.
   - Sau khi nộp bài: hiển thị **tỷ lệ đúng (%)** theo từng Part và nhóm kỹ năng (`skill_tags`) thay vì gán điểm thang 10–990 gây lệch thực tế.
3. **Chế độ Khách vãng lai (Guest Attempt — tối ưu chuyển đổi SEO):**
   - Cho phép người dùng từ Google vào làm thử ngay bằng `guest_token` (cookie `HttpOnly` ký số) mà không ép đăng nhập trước.
   - Khi người dùng đăng ký/đăng nhập sau khi làm bài, hệ thống tự động gán (`claim`) các lượt thi của `guest_token` vào `user_id`.

### 1.2. Kiến trúc Tech Stack chính thức

| Thành phần | Công nghệ chọn | Vai trò & Lý do |
| --- | --- | --- |
| **Backend Framework** | **Laravel Rust** (`laravel` crate trên Axum + Tokio) | Biên dịch ra native binary, TTFB cực thấp, tốn ít RAM; tích hợp sẵn Routing, Auth/Session, Migrations, Inertia, Queues, Durable Workflows & File Storage. |
| **Frontend + SSR** | **Inertia.js + Vue 3 (Composition API, TypeScript) + Tailwind CSS + Vite** | Trải nghiệm phòng thi SPA cực mượt (chuyển Part không ngắt Audio), giữ routing & bảo mật tập trung trên Rust backend. Bật **Inertia SSR (`INERTIA_SSR=true`)** qua **Bun/Node** cho các trang public để đạt SEO tối đa. |
| **Database** | **MySQL 8.0+ / 8.4 LTS** (`InnoDB`, `utf8mb4_0900_ai_ci`) | Hỗ trợ chính chủ trong Laravel Rust (`database-mysql`), hỗ trợ `JSON`, `CHECK` constraints, `FOR UPDATE SKIP LOCKED` cho Queue Worker và `ON DUPLICATE KEY UPDATE` cho auto-save đáp án. |
| **Media Storage & CDN** | **Cloudflare R2 + Cloudflare CDN** | Miễn phí băng thông egress (tối ưu tuyệt đối cho hàng chục ngàn lượt stream file MP3 20–30MB và ảnh Part 1). |
| **Background Jobs & AI** | **Laravel Rust Queues + Durable Workflows** | Chạy pipeline AI sinh đề 200 câu + Vision check + TTS + FFmpeg bất đồng bộ, có checkpoint từng bước và retry độc lập. |
| **Reverse Proxy / SSL** | **Cloudflare Proxy + Caddy (hoặc Nginx)** | TLS tự động, nén Brotli/Gzip, rate-limiting tầng biên. |

### 1.3. Luồng kiến trúc tổng thể

```mermaid
flowchart LR
    User["Người dùng / Googlebot"] --> CF["Cloudflare CDN & Proxy"]
    CF -->|Audio & Ảnh tĩnh| R2["Cloudflare R2 Bucket"]
    CF -->|HTTP Requests| Web["Laravel Rust Binary (Axum)"]
    Web -->|SSR Public Pages| SSR["Inertia SSR Server (Bun/Node)"]
    Web -->|Read/Write + Queue| DB[("MySQL 8.0+")]
    Worker["Laravel Rust Queue & Workflow Worker"] -->|Poll SKIP LOCKED| DB
    Worker -->|LLM / Vision / Image / TTS| AI["AI Providers"]
    Worker -->|FFmpeg Stitch & Upload| R2
```

---

## 2. THIẾT KẾ CƠ SỞ DỮ LIỆU (MYSQL 8.0+ SCHEMA)

> **Quy ước chuẩn MySQL 8.0+:**
> - Toàn bộ bảng dùng `ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci`.
> - **Không dùng `ENUM(...)` của MySQL** mà dùng `VARCHAR(30)` kèm `CHECK` constraint + validate bằng Rust `enum`, tránh lock bảng khi bổ sung trạng thái mới.
> - Lưu mốc thời gian chuẩn UTC (`TIMESTAMP` / `DATETIME(3)`).
> - Trong Laravel Rust, schema này được quản lý bằng các file migration Rust trong `database/migrations/`.

Cấu trúc gồm **8 bảng** (6 bảng nghiệp vụ cốt lõi + 2 bảng vận hành AI Pipeline):

```sql
-- 1. Bảng Người dùng
CREATE TABLE users (
    id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
    email VARCHAR(255) NOT NULL,
    password_hash VARCHAR(255) NOT NULL,                -- Argon2id
    full_name VARCHAR(150) NOT NULL,
    role VARCHAR(20) NOT NULL DEFAULT 'user',           -- 'user' | 'admin' | 'reviewer'
    target_score SMALLINT UNSIGNED NOT NULL DEFAULT 650,
    email_verified_at DATETIME NULL,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    UNIQUE KEY uk_users_email (email),
    CONSTRAINT chk_users_role CHECK (role IN ('user', 'admin', 'reviewer')),
    CONSTRAINT chk_users_target_score CHECK (target_score BETWEEN 10 AND 990)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- 2. Bảng Đề thi (Bổ sung đầy đủ SEO metadata & AI workflow status)
CREATE TABLE tests (
    id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
    title VARCHAR(255) NOT NULL,                        -- VD: "Đề Thi Thử TOEIC 2026 - Test 01"
    slug VARCHAR(255) NOT NULL,                         -- VD: "de-thi-thu-toeic-2026-test-01"
    status VARCHAR(20) NOT NULL DEFAULT 'draft',        -- 'draft' | 'generating' | 'reviewing' | 'published' | 'archived'
    source VARCHAR(20) NOT NULL DEFAULT 'ai_generated', -- 'ai_generated' | 'manual'
    category VARCHAR(80) NOT NULL DEFAULT 'full-test',  -- VD: 'ets-style-2026', 'business', 'office'
    difficulty VARCHAR(20) NOT NULL DEFAULT 'standard', -- 'easy' | 'standard' | 'hard'
    tags JSON NULL,                                     -- ["2026", "new-format", "office"]
    
    -- SEO & Landing Page metadata
    meta_title VARCHAR(255) NULL,
    meta_description VARCHAR(500) NULL,
    summary TEXT NULL,                                  -- Tóm tắt chủ đề & từ vựng nổi bật (chống thin content)
    thumbnail_url VARCHAR(500) NULL,
    
    -- Cấu hình thi & Media
    full_audio_url VARCHAR(500) NULL,                   -- Audio gộp 45 phút trên Cloudflare R2
    full_audio_duration_ms INT UNSIGNED NULL,           -- Tổng thời lượng audio (ms)
    duration_minutes SMALLINT UNSIGNED NOT NULL DEFAULT 120,
    total_questions SMALLINT UNSIGNED NOT NULL DEFAULT 200,
    attempt_count INT UNSIGNED NOT NULL DEFAULT 0,      -- Social proof hiển thị trên trang SEO
    
    published_at DATETIME NULL,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    
    UNIQUE KEY uk_tests_slug (slug),
    INDEX idx_tests_status_published (status, published_at DESC),
    INDEX idx_tests_category (category, status),
    CONSTRAINT chk_tests_status CHECK (status IN ('draft', 'generating', 'reviewing', 'published', 'archived')),
    CONSTRAINT chk_tests_difficulty CHECK (difficulty IN ('easy', 'standard', 'hard'))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- 3. Bảng Nhóm câu hỏi (Dùng cho Part 3, 4, 6, 7)
CREATE TABLE question_groups (
    id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
    test_id BIGINT UNSIGNED NOT NULL,
    part TINYINT UNSIGNED NOT NULL,                     -- 3, 4, 6, 7
    order_index SMALLINT UNSIGNED NOT NULL,
    
    -- Audio & Timestamp (Part 3, 4)
    audio_url VARCHAR(500) NULL,                        -- Audio riêng của đoạn (dùng khi nghe lẻ / regen)
    audio_start_ms INT UNSIGNED NULL,                   -- Điểm bắt đầu trong full_audio_url
    audio_end_ms INT UNSIGNED NULL,                     -- Điểm kết thúc trong full_audio_url
    speaker_count TINYINT UNSIGNED NULL,                -- Part 3: 2 hoặc 3 người nói; Part 4: 1
    has_graphic BOOLEAN NOT NULL DEFAULT FALSE,         -- Có kèm bảng/biểu đồ hay không
    transcript TEXT NULL,                               -- Lời thoại tiếng Anh (ẩn khi đang thi)
    
    -- Mảng JSON chứa 1-3 đoạn văn / email / bảng biểu đã được sanitize HTML (ammonia):
    -- [{"type": "html|table|image", "doc_type": "email|notice|chat|chart", "title": "...", "content": "..."}]
    passages JSON NULL,
    
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (test_id) REFERENCES tests(id) ON DELETE CASCADE,
    UNIQUE KEY uk_group_test_part_order (test_id, part, order_index),
    INDEX idx_group_test_part (test_id, part),
    CONSTRAINT chk_group_part CHECK (part IN (3, 4, 6, 7))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- 4. Bảng Câu hỏi (Dùng cho tất cả 7 Part - 200 câu/đề)
CREATE TABLE questions (
    id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
    test_id BIGINT UNSIGNED NOT NULL,
    group_id BIGINT UNSIGNED NULL,                      -- NULL với Part 1, 2, 5; NOT NULL với Part 3, 4, 6, 7
    part TINYINT UNSIGNED NOT NULL,                     -- 1 đến 7
    question_number SMALLINT UNSIGNED NOT NULL,         -- 1 đến 200
    content TEXT NULL,                                  -- NULL với Part 1, 2
    options JSON NOT NULL,                              -- Part 2: {"A":"","B":"","C":""}; Khác: {"A":..,"B":..,"C":..,"D":..}
    correct_option CHAR(1) NOT NULL,                    -- 'A', 'B', 'C', 'D'
    
    -- Media & Cue-points
    audio_url VARCHAR(500) NULL,                        -- Audio riêng cho câu đơn (Part 1, 2)
    audio_start_ms INT UNSIGNED NULL,                   -- Mốc bắt đầu trong full_audio_url
    audio_end_ms INT UNSIGNED NULL,                     -- Mốc kết thúc trong full_audio_url
    image_url VARCHAR(500) NULL,                        -- Ảnh Part 1 (WebP trên R2)
    
    -- Học thuật & Giải thích (chỉ trả về sau khi nộp bài)
    transcript TEXT NULL,                               -- Transcript riêng cho Part 1, 2
    explanation TEXT NULL,                              -- Giải thích chi tiết bằng tiếng Việt
    skill_tags JSON NULL,                               -- VD: ["part5_preposition", "deadline"]
    
    FOREIGN KEY (test_id) REFERENCES tests(id) ON DELETE CASCADE,
    FOREIGN KEY (group_id) REFERENCES question_groups(id) ON DELETE CASCADE,
    UNIQUE KEY uk_questions_test_qnum (test_id, question_number),
    INDEX idx_questions_test_part (test_id, part),
    INDEX idx_questions_group (group_id),
    CONSTRAINT chk_questions_part CHECK (part BETWEEN 1 AND 7),
    CONSTRAINT chk_questions_qnum CHECK (question_number BETWEEN 1 AND 200),
    CONSTRAINT chk_questions_correct CHECK (correct_option IN ('A', 'B', 'C', 'D'))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- 5. Bảng Lượt làm bài (Hỗ trợ Guest, Server Timer, Audio Resume, Practice Mode)
CREATE TABLE user_attempts (
    id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
    user_id BIGINT UNSIGNED NULL,                       -- NULL nếu làm bài ở chế độ khách vãng lai
    guest_token CHAR(64) NULL,                          -- SHA-256 của guest cookie (claim về user_id sau khi login)
    test_id BIGINT UNSIGNED NOT NULL,
    mode VARCHAR(20) NOT NULL DEFAULT 'full',           -- 'full' | 'practice'
    selected_parts JSON NOT NULL,                       -- VD: [1,2,3,4,5,6,7] hoặc [5,6]
    status VARCHAR(20) NOT NULL DEFAULT 'in_progress',  -- 'in_progress' | 'completed' | 'expired'
    
    -- Kiểm soát thời gian & khôi phục phiên thi phía server
    time_limit_seconds INT UNSIGNED NULL,               -- 7200 cho Full Test; tùy chọn hoặc NULL cho Practice
    started_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    expires_at DATETIME NULL,                           -- started_at + time_limit_seconds (chống gian lận đồng hồ client)
    audio_position_ms INT UNSIGNED NOT NULL DEFAULT 0,  -- Mốc audio gần nhất để resume khi F5 ở Full Test
    last_saved_at DATETIME NULL,
    submitted_at DATETIME NULL,
    time_spent_seconds INT UNSIGNED NOT NULL DEFAULT 0,
    
    -- Kết quả chấm điểm (NULL ở Practice Mode nếu không thi trọn bộ)
    total_questions_assigned SMALLINT UNSIGNED NOT NULL DEFAULT 200,
    answered_count SMALLINT UNSIGNED NOT NULL DEFAULT 0,
    listening_correct SMALLINT UNSIGNED NULL,
    reading_correct SMALLINT UNSIGNED NULL,
    listening_score SMALLINT UNSIGNED NULL,             -- Thang 5 - 495 (chỉ tính cho Full Test)
    reading_score SMALLINT UNSIGNED NULL,               -- Thang 5 - 495 (chỉ tính cho Full Test)
    total_score SMALLINT UNSIGNED NULL,                 -- Thang 10 - 990 (chỉ tính cho Full Test)
    accuracy_percent DECIMAL(5,2) NULL,                 -- Dùng chung cho cả Full Test & Practice Mode
    part_breakdown JSON NULL,                           -- Cache thống kê đúng/tổng theo từng Part khi nộp bài
    
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (test_id) REFERENCES tests(id) ON DELETE CASCADE,
    INDEX idx_attempts_user_started (user_id, started_at DESC),
    INDEX idx_attempts_guest (guest_token, started_at DESC),
    INDEX idx_attempts_test_status (test_id, status),
    CONSTRAINT chk_attempts_mode CHECK (mode IN ('full', 'practice')),
    CONSTRAINT chk_attempts_status CHECK (status IN ('in_progress', 'completed', 'expired')),
    CONSTRAINT chk_attempts_owner CHECK (user_id IS NOT NULL OR guest_token IS NOT NULL)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- 6. Bảng Chi tiết đáp án người dùng chọn
CREATE TABLE user_answers (
    id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
    attempt_id BIGINT UNSIGNED NOT NULL,
    question_id BIGINT UNSIGNED NOT NULL,
    selected_option CHAR(1) NULL,                       -- 'A', 'B', 'C', 'D' hoặc NULL nếu bỏ trống/chỉ cắm cờ
    is_correct BOOLEAN NOT NULL DEFAULT FALSE,
    is_flagged BOOLEAN NOT NULL DEFAULT FALSE,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (attempt_id) REFERENCES user_attempts(id) ON DELETE CASCADE,
    FOREIGN KEY (question_id) REFERENCES questions(id) ON DELETE CASCADE,
    UNIQUE KEY uk_answers_attempt_question (attempt_id, question_id),
    CONSTRAINT chk_answers_option CHECK (selected_option IS NULL OR selected_option IN ('A', 'B', 'C', 'D'))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- 7. Bảng Phiên sinh đề AI (Theo dõi tiến trình & chi phí)
CREATE TABLE ai_generation_runs (
    id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
    test_id BIGINT UNSIGNED NOT NULL,
    workflow_id VARCHAR(100) NULL,                      -- ID của Laravel Rust Workflow
    status VARCHAR(20) NOT NULL DEFAULT 'queued',       -- 'queued' | 'running' | 'needs_review' | 'completed' | 'failed'
    config JSON NOT NULL,                               -- Models, voice pool, theme, difficulty, prompt_version
    total_cost_usd DECIMAL(10,4) NOT NULL DEFAULT 0.0000,
    error_message TEXT NULL,
    started_at DATETIME NULL,
    finished_at DATETIME NULL,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (test_id) REFERENCES tests(id) ON DELETE CASCADE,
    INDEX idx_ai_runs_test (test_id, created_at DESC),
    CONSTRAINT chk_ai_runs_status CHECK (status IN ('queued', 'running', 'needs_review', 'completed', 'failed'))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- 8. Bảng Checkpoint từng bước sinh đề AI (Chống mất tiến độ khi lỗi API giữa chừng)
CREATE TABLE ai_generation_steps (
    id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
    run_id BIGINT UNSIGNED NOT NULL,
    step_key VARCHAR(80) NOT NULL,                      -- VD: 'part1_images', 'part3_g01_text', 'tts_stitch', 'ai_critic'
    status VARCHAR(20) NOT NULL DEFAULT 'pending',      -- 'pending' | 'running' | 'succeeded' | 'failed'
    attempt_count TINYINT UNSIGNED NOT NULL DEFAULT 0,
    provider VARCHAR(50) NULL,                          -- VD: 'gemini', 'openai_tts', 'elevenlabs', 'imagen'
    input_tokens INT UNSIGNED DEFAULT 0,
    output_tokens INT UNSIGNED DEFAULT 0,
    tts_characters INT UNSIGNED DEFAULT 0,
    cost_usd DECIMAL(10,4) NOT NULL DEFAULT 0.0000,
    output_payload JSON NULL,                           -- Lưu kết quả trung gian để resume không phải gọi lại API
    error_message TEXT NULL,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (run_id) REFERENCES ai_generation_runs(id) ON DELETE CASCADE,
    UNIQUE KEY uk_ai_steps_run_key (run_id, step_key),
    CONSTRAINT chk_ai_steps_status CHECK (status IN ('pending', 'running', 'succeeded', 'failed'))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
```

### Ví dụ Migration chuẩn trong Laravel Rust (`database/migrations/`)

```rust
// database/migrations/2026_12_23_000002_create_tests_table.rs
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tests", |table| {
            table.id();
            table.string("title");
            table.string("slug").unique();
            table.string("status").default("draft");
            table.string("source").default("ai_generated");
            table.string("category").default("full-test");
            table.string("difficulty").default("standard");
            table.json("tags").nullable();
            table.string("meta_title").nullable();
            table.string("meta_description").nullable();
            table.text("summary").nullable();
            table.string("thumbnail_url").nullable();
            table.string("full_audio_url").nullable();
            table.integer("full_audio_duration_ms").nullable();
            table.integer("duration_minutes").default(120);
            table.integer("total_questions").default(200);
            table.integer("attempt_count").default(0);
            table.timestamp("published_at").nullable();
            table.timestamps();
        })
        .await
}
```

---

## 3. ĐỊNH DẠNG JSON CHUẨN V2 (IMPORT / XUẤT TỪ AI PIPELINE)

Định dạng này được dùng làm cầu nối chuẩn giữa **AI Generation Workflow**, **Admin Importer**, và **Validator Rust**:

```json
{
  "schema_version": 2,
  "title": "Đề Thi Thử TOEIC 2026 - Test 01",
  "slug": "de-thi-thu-toeic-2026-test-01",
  "category": "ets-style-2026",
  "difficulty": "standard",
  "tags": ["2026", "new-format", "office"],
  "meta_title": "Thi Thử TOEIC Online 2026 - Test 01 Có Đáp Án & Giải Thích",
  "meta_description": "Làm đề thi thử TOEIC 200 câu chuẩn format mới 120 phút kèm file nghe đa giọng, chấm điểm tự động 10-990 và giải thích chi tiết tiếng Việt.",
  "summary": "Đề tập trung vào bối cảnh thương mại văn phòng, lịch trình sự kiện, thông báo nhân sự và các bẫy đồng âm ở Part 2.",
  "duration_minutes": 120,
  "full_audio_url": "https://cdn.example.com/tests/1/audio/full.mp3",
  "full_audio_duration_ms": 2715400,
  "parts": [
    {
      "part": 1,
      "type": "single",
      "questions": [
        {
          "question_number": 1,
          "image_url": "https://cdn.example.com/tests/1/images/p1_q01.webp",
          "audio_url": "https://cdn.example.com/tests/1/audio/p1_q01.mp3",
          "audio_start_ms": 48000,
          "audio_end_ms": 69500,
          "content": null,
          "options": { "A": "", "B": "", "C": "", "D": "" },
          "correct_option": "B",
          "transcript": "(A) He is typing on a laptop.\n(B) He is adjusting his glasses.\n(C) He is closing a folder.\n(D) He is wiping a desk.",
          "explanation": "Trong ảnh, người đàn ông đang đưa tay chỉnh kính ('adjusting his glasses'). Các đáp án khác mô tả hành động không xuất hiện.",
          "skill_tags": ["part1_person_action"]
        }
      ]
    },
    {
      "part": 2,
      "type": "single",
      "questions": [
        {
          "question_number": 7,
          "audio_url": "https://cdn.example.com/tests/1/audio/p2_q07.mp3",
          "audio_start_ms": 245000,
          "audio_end_ms": 261000,
          "content": null,
          "options": { "A": "", "B": "", "C": "" },
          "correct_option": "A",
          "transcript": "Q: Where is the new printer located?\n(A) Across from the break room.\n(B) Yes, I printed ten copies.\n(C) Around 3:00 P.M.",
          "explanation": "Câu hỏi 'Where' hỏi địa điểm → chọn (A). (B) là bẫy lặp từ 'printed', (C) trả lời thời gian.",
          "skill_tags": ["part2_wh_where", "trap_similar_sound"]
        }
      ]
    },
    {
      "part": 3,
      "type": "group",
      "groups": [
        {
          "order_index": 1,
          "audio_url": "https://cdn.example.com/tests/1/audio/p3_g01.mp3",
          "audio_start_ms": 720000,
          "audio_end_ms": 798000,
          "speaker_count": 2,
          "has_graphic": true,
          "transcript": "W (US): Hi Mark, did you check the updated room schedule?\nM (UK): Yes, the marketing meeting was moved to the third floor...",
          "passages": [
            {
              "type": "table",
              "doc_type": "schedule",
              "title": "Conference Room Schedule",
              "content": "<table><thead><tr><th>Floor</th><th>Room</th><th>Department</th></tr></thead><tbody><tr><td>2nd</td><td>204</td><td>Finance</td></tr><tr><td>3rd</td><td>302</td><td>Marketing</td></tr></tbody></table>"
            }
          ],
          "questions": [
            {
              "question_number": 32,
              "content": "Look at the graphic. Which room will the marketing meeting take place in?",
              "options": {
                "A": "Room 101",
                "B": "Room 204",
                "C": "Room 302",
                "D": "Room 405"
              },
              "correct_option": "C",
              "explanation": "Người đàn ông nói cuộc họp chuyển lên tầng 3 ('third floor'); đối chiếu bảng tầng 3 là Room 302.",
              "skill_tags": ["part3_graphic_lookup"]
            }
          ]
        }
      ]
    },
    {
      "part": 6,
      "type": "group",
      "groups": [
        {
          "order_index": 1,
          "passages": [
            {
              "type": "html",
              "doc_type": "memo",
              "title": "Internal Memo",
              "content": "<p>To all staff,</p><p>Starting next month, our office will implement a new recycling program [[131]] reduce paper waste. [[132]]</p>"
            }
          ],
          "questions": [
            {
              "question_number": 131,
              "content": "Select the best option for blank [131].",
              "options": { "A": "in order to", "B": "because of", "C": "although", "D": "despite" },
              "correct_option": "A",
              "explanation": "Sau chỗ trống là động từ nguyên mẫu 'reduce' chỉ mục đích → chọn 'in order to'.",
              "skill_tags": ["part6_conjunction_purpose"]
            }
          ]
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
              "doc_type": "email",
              "title": "Email",
              "content": "<p><strong>To:</strong> All Staff<br><strong>Subject:</strong> Office Renovation</p><p>Please be advised that the 3rd floor will be closed next Monday. [1] All teams must relocate temporarily. [2]</p>"
            },
            {
              "type": "html",
              "doc_type": "notice",
              "title": "Notice",
              "content": "<p>Temporary workstations are available on the 5th floor starting Monday at 8:00 A.M.</p>"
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
              "explanation": "Tiêu đề email ghi rõ 'Office Renovation' và nội dung thông báo đóng tầng 3.",
              "skill_tags": ["part7_main_purpose"]
            }
          ]
        }
      ]
    }
  ]
}
```

---

## 4. THIẾT KẾ ROUTES (INERTIA PAGES & JSON ENDPOINTS)

Vì dùng **Laravel Rust + Inertia.js (Vue 3)** với **Session Auth + CSRF**, hệ thống chia rõ 2 nhóm route:

### 4.1. Inertia Web Routes (Trả về SSR HTML lần đầu + Inertia Props khi điều hướng)

| Method & Path | Vue Component | SSR | Index SEO | Mô tả |
| --- | --- | --- | --- | --- |
| `GET /` | `Pages/Home.vue` | Có | `index` | Trang chủ, bộ đề mới nhất, CTA thi thử |
| `GET /de-thi-toeic` | `Pages/Tests/Index.vue` | Có | `index` | Danh sách bộ đề (phân trang, lọc category/difficulty) |
| `GET /de-thi-toeic/{slug}` | `Pages/Tests/Show.vue` | Có | `index` | Trang giới thiệu đề thi, chọn Full Test / Practice Mode |
| `GET /luyen-tap/part-{part}` | `Pages/Practice/PartLanding.vue` | Có | `index` | Trang SEO luyện riêng từng Part 1–7 |
| `POST /de-thi-toeic/{slug}/start` | Redirect → `/attempts/{id}` | — | — | Khởi tạo `user_attempt` (hỗ trợ cả Guest lẫn User) |
| `GET /attempts/{id}` | `Pages/Exam/Take.vue` | Client-heavy | `noindex` | **Phòng thi** — trả DTO đã loại bỏ tuyệt đối đáp án/transcript |
| `GET /ket-qua/{id}` | `Pages/Exam/Result.vue` | Không cần | `noindex` | Kết quả chấm điểm 10–990, biểu đồ Part, transcript & giải thích |
| `GET /tai-khoan/lich-su` | `Pages/Account/History.vue` | Không cần | `noindex` | Lịch sử thi & tiến độ điểm số theo thời gian |
| `GET /admin/tests` | `Pages/Admin/Tests/Index.vue` | Không cần | `noindex` | Quản lý đề thi, theo dõi job AI sinh đề |
| `GET /admin/tests/{id}/review` | `Pages/Admin/Tests/Review.vue` | Không cần | `noindex` | Duyệt/chỉnh sửa câu hỏi, nghe thử audio & bấm Publish |
| `GET /sitemap.xml`, `/robots.txt` | Raw XML / Plain Text | — | — | Route hệ thống sinh tự động từ Rust handler (có cache) |

### 4.2. JSON Action Endpoints (Dùng nội bộ bởi Vue 3 trong Phòng thi & Admin)

*Tất cả `POST`/`PATCH`/`DELETE` dùng chung Session Cookie + kiểm tra CSRF Token của Laravel Rust:*

- `PATCH /attempts/{id}/progress` — Auto-save hàng loạt đáp án (`answers: [{question_id, selected_option, is_flagged}]`) và `audio_position_ms`. Dùng `INSERT ... ON DUPLICATE KEY UPDATE`.
- `POST /attempts/{id}/submit` — Chốt bài thi (bọc trong MySQL Transaction với `SELECT ... FOR UPDATE` trên `user_attempts` để chống bấm nộp 2 lần), tính điểm, trả về redirect/JSON sang `/ket-qua/{id}`.
- `POST /admin/tests/generate` — Khởi tạo `tests` (`status='generating'`) và dispatch **Laravel Rust Workflow** sinh đề 100% bằng AI.
- `GET /admin/ai-runs/{run_id}/status` — Polling tiến độ các bước trong `ai_generation_steps` (Part 1..7, TTS, FFmpeg, AI Critic, chi phí tạm tính).
- `POST /admin/tests/import` — Import thủ công từ JSON chuẩn V2 (chạy Validator cứng + sanitize HTML bằng `ammonia` trong 1 Transaction).
- `POST /admin/tests/{id}/publish` — Chạy Validator 200 câu lần cuối; đạt chuẩn mới chuyển `status = 'published'`, set `published_at` và xóa cache `sitemap.xml`.
- `POST /admin/media/upload` — Upload ảnh/MP3 lên Cloudflare R2 và trả về CDN URL.

---

## 5. THUẬT TOÁN QUY ĐỔI ĐIỂM TOEIC (RUST IMPLEMENTATION)

Hàm chấm điểm cài đặt trực tiếp trong Rust (`src/domain/scoring.rs`), tách bạch **Full Test** (quy đổi đường cong chuẩn ETS 10–990) và **Practice Mode** (chỉ tính phần trăm chính xác, không gán điểm ảo):

```rust
// src/domain/scoring.rs

/// Bảng quy đổi Listening chuẩn tham khảo ETS (index = số câu đúng 0..=100)
pub const LISTENING_SCORE_TABLE: [u16; 101] = [
    5, 5, 5, 5, 5, 5, 5, 10, 15, 20,              // 0 - 9
    25, 30, 35, 40, 45, 50, 55, 60, 65, 70,       // 10 - 19
    75, 80, 85, 90, 95, 100, 105, 110, 115, 120,  // 20 - 29
    125, 130, 135, 140, 145, 150, 155, 160, 165, 170, // 30 - 39
    175, 180, 185, 190, 195, 200, 205, 210, 215, 220, // 40 - 49
    225, 230, 235, 240, 245, 250, 255, 260, 265, 270, // 50 - 59
    275, 280, 285, 290, 295, 300, 305, 310, 315, 320, // 60 - 69
    325, 330, 335, 340, 345, 350, 355, 360, 365, 370, // 70 - 79
    375, 380, 385, 390, 395, 400, 405, 415, 425, 435, // 80 - 89
    445, 455, 465, 475, 485, 490, 495, 495, 495, 495, 495, // 90 - 100
];

/// Bảng quy đổi Reading chuẩn tham khảo ETS (index = số câu đúng 0..=100)
pub const READING_SCORE_TABLE: [u16; 101] = [
    5, 5, 5, 5, 5, 5, 5, 5, 5, 5,                 // 0 - 9
    10, 15, 20, 25, 30, 35, 40, 45, 50, 55,       // 10 - 19
    60, 65, 70, 75, 80, 85, 90, 95, 100, 105,     // 20 - 29
    110, 115, 120, 125, 130, 135, 140, 145, 150, 155, // 30 - 39
    160, 165, 170, 175, 180, 185, 190, 195, 200, 205, // 40 - 49
    210, 215, 220, 225, 230, 235, 240, 245, 250, 255, // 50 - 59
    260, 265, 270, 275, 280, 285, 290, 295, 300, 305, // 60 - 69
    310, 315, 320, 325, 330, 335, 340, 345, 350, 355, // 70 - 79
    360, 365, 370, 375, 380, 385, 390, 395, 405, 415, // 80 - 89
    425, 435, 445, 455, 465, 475, 480, 485, 490, 495, 495, // 90 - 100
];

#[derive(Debug, Clone, PartialEq)]
pub struct ScoreResult {
    pub listening_score: Option<u16>,
    pub reading_score: Option<u16>,
    pub total_score: Option<u16>,
    pub accuracy_percent: f64,
}

pub fn calculate_score(
    is_full_test: bool,
    listening_correct: u16,
    reading_correct: u16,
    total_assigned: u16,
) -> ScoreResult {
    let total_correct = listening_correct + reading_correct;
    let accuracy_percent = if total_assigned == 0 {
        0.0
    } else {
        ((total_correct as f64 / total_assigned as f64) * 10_000.0).round() / 100.0
    };

    if !is_full_test {
        return ScoreResult {
            listening_score: None,
            reading_score: None,
            total_score: None,
            accuracy_percent,
        };
    }

    let l_score = LISTENING_SCORE_TABLE[listening_correct.min(100) as usize];
    let r_score = READING_SCORE_TABLE[reading_correct.min(100) as usize];

    ScoreResult {
        listening_score: Some(l_score),
        reading_score: Some(r_score),
        total_score: Some(l_score + r_score),
        accuracy_percent,
    }
}
```

---

## 6. TÓM TẮT GIAO DIỆN PHÒNG THI & QUY TRÌNH AI

- **Phòng thi (`Pages/Exam/Take.vue`):** Toàn bộ 7 Part render trong 1 trang Inertia duy nhất với `<AudioPlayer>` cố định không unmount khi chuyển tab Part; chia đôi màn hình (Split-screen 55/45) cho Part 3, 4 (có biểu đồ) và Part 6, 7; bảng điều hướng 200 câu bên phải; auto-save 3 lớp (`localStorage` + debounced `PATCH` + `sendBeacon`). Chi tiết xem [02-frontend-inertia-vue3-spec.md](docs/02-frontend-inertia-vue3-spec.md).
- **Quy trình AI render 100% đề thi:** Dùng Laravel Rust Durable Workflows sinh tuần tự có kiểm soát (Ảnh Part 1 → Vision LLM viết câu hỏi; Bảng biểu Part 3/4/7 dạng HTML/JSON → viết hội thoại; TTS đa giọng + FFmpeg ghép kèm `audio_start_ms`/`audio_end_ms`; vòng AI Critic tự giải ẩn đáp án; Human Review trước khi Publish). Chi tiết xem [01-ai-generation-pipeline.md](docs/01-ai-generation-pipeline.md).

---

## 7. LỘ TRÌNH TRIỂN KHAI (ROADMAP)

- **Giai đoạn 1 (Tuần 1–2) — Nền tảng Laravel Rust + MySQL 8 + Inertia Vue 3:**
  - Khởi tạo project (`laravel new --rust`), cấu hình `database-mysql`, `inertia` (Vue 3 + Tailwind + SSR với Bun/Node), Cloudflare R2 storage.
  - Viết toàn bộ 8 migration Rust, Auth (Session + Guest token claim), DTO bảo mật, HTML sanitizer (`ammonia`), Validator 200 câu và hàm chấm điểm Rust.
- **Giai đoạn 2 (Tuần 3–4) — Phòng thi Vue 3 & Trang Kết quả:**
  - Hoàn thiện `Pages/Exam/Take.vue` (Split-screen, Audio Controller Full/Practice + Resume, Timer đồng bộ server, Auto-save 3 lớp, Bảng 200 câu, Highlight đoạn văn).
  - Hoàn thiện `Pages/Exam/Result.vue` (Điểm 10–990, phân tích Part & `skill_tags`, nghe lại audio theo cue-points, transcript & giải thích).
- **Giai đoạn 3 (Tuần 5–6) — AI Generation Workflow & Admin Review:**
  - Xây dựng Durable Workflow sinh đề 200 câu + Vision Part 1 + TTS đa giọng + FFmpeg + AI Critic.
  - Hoàn thiện giao diện Admin theo dõi tiến trình AI, nghe thử/sửa nhanh câu hỏi và duyệt xuất bản 3–5 bộ đề đầu tiên.
- **Giai đoạn 4 (Tuần 7+) — Tối ưu SEO SSR & Vận hành Production:**
  - Bật `INERTIA_SSR=true`, triển khai `sitemap.xml`, `robots.txt`, JSON-LD Schema, tối ưu Core Web Vitals (code-splitting riêng phòng thi khỏi trang public).
  - Triển khai production (Laravel Rust binary + Queue Worker + Inertia SSR daemon + MySQL 8 backup định kỳ).
