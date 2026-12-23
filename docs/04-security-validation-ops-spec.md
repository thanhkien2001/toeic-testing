# 04. ĐẶC TẢ BẢO MẬT, VALIDATION & VẬN HÀNH (LARAVEL RUST + MYSQL 8 + R2)

Tài liệu này quy định các chốt chặn bảo mật, quy tắc validate dữ liệu đầu vào/xuất bản đề, cấu hình MySQL 8.0+ tối ưu và mô hình triển khai Production cho hệ thống.

---

## 1. BẢO MẬT ỨNG DỤNG (SECURITY SPECIFICATION)

### 1.1. Chống XSS cho nội dung HTML do AI sinh (BẮT BUỘC)
Các đoạn văn Part 6, Part 7 và bảng biểu Part 3, 4 chứa HTML và sẽ được hiển thị qua `v-html` trên Vue 3. **Tuyệt đối không tin tưởng raw HTML từ LLM.**
- **Giải pháp:** Dùng crate Rust **`ammonia`** để sanitize toàn bộ chuỗi `content` trong `question_groups.passages` **ngay tại thời điểm AI Workflow lưu DB và tại API Import JSON**.
- **Whitelist thẻ an toàn:**
  - Thẻ văn bản: `p`, `br`, `strong`, `b`, `em`, `i`, `u`, `span`, `div`, `hr`, `blockquote`, `h3`, `h4`.
  - Danh sách & Bảng: `ul`, `ol`, `li`, `table`, `thead`, `tbody`, `tfoot`, `tr`, `th`, `td`, `caption`.
  - Ảnh (nếu có): `img` (chỉ cho phép thuộc tính `src`, `alt`, `width`, `height` với URL scheme `https://` thuộc domain CDN R2 của bạn).
  - Thuộc tính được phép tối giản: `colspan`, `rowspan`, `class` (chỉ whitelist một tập class chuẩn như `doc-header`, `chat-msg`, `text-right` nếu cần).
  - **Cấm tuyệt đối:** `<script>`, `<iframe>`, `<object>`, `<form>`, `<style>`, mọi thuộc tính sự kiện `on*` (`onclick`, `onerror`...), `javascript:` URL.

### 1.2. Bảo mật dữ liệu đề thi (Compile-time DTO Projection)
- Tách hoàn toàn 2 struct Rust khi trả Inertia Props:
  - `ExamQuestionDto` (dùng cho `GET /attempts/{id}`): **chỉ có** `id`, `part`, `question_number`, `group_id`, `content`, `options`, `audio_url`, `audio_start_ms`, `audio_end_ms`, `image_url`. Tuyệt đối không chứa `correct_option`, `transcript`, `explanation`.
  - `ReviewQuestionDto` (chỉ dùng cho `GET /ket-qua/{id}` khi `attempt.status == 'completed'`): mới bổ sung `correct_option`, `transcript`, `explanation`, `skill_tags`.
- Nhờ kiểu tĩnh của Rust, lập trình viên không thể vô tình truyền nhầm đáp án ra phòng thi khi biên dịch.

### 1.3. Chống IDOR, Chống gian lận thời gian & Race Condition
1. **Kiểm tra quyền sở hữu (Anti-IDOR):**
   - Mọi route `/attempts/{id}`, `PATCH /attempts/{id}/progress`, `POST /attempts/{id}/submit`, `GET /ket-qua/{id}` đều phải qua middleware/policy xác nhận:
     `(attempt.user_id == Some(current_user.id)) || (attempt.guest_token == Some(hashed_guest_cookie))`.
   - Nếu không khớp → trả `403 Forbidden` (hoặc `404 Not Found` để tránh dò ID).
2. **Kiểm soát thời hạn phía Server:**
   - Khi `PATCH /attempts/{id}/progress` hoặc `POST /attempts/{id}/submit`:
     - Nếu `attempt.status != "in_progress"` → từ chối cập nhật (`409 Conflict`).
     - Nếu `expires_at` khác `NULL` và `server_now > expires_at + 15 giây` (grace period cho độ trễ mạng khi auto-submit): server vẫn chốt bài với các đáp án đã lưu trước đó, không nhận đáp án gửi muộn bất thường.
   - `time_spent_seconds` luôn được tính ở server = `min(submitted_at - started_at, time_limit_seconds)`.
3. **Chống Double-Submit (Race Condition):**
   - Trong `POST /attempts/{id}/submit`, mở MySQL Transaction và khóa dòng bằng `SELECT * FROM user_attempts WHERE id = ? FOR UPDATE`.
   - Nếu đã `completed` rồi thì commit và trả về kết quả đã tính (idempotent), không cộng đúp `tests.attempt_count`.

### 1.4. Xác thực, Session, CSRF & Rate Limiting
- **Mật khẩu:** Hash bằng **Argon2id** (mặc định mạnh trong hệ sinh thái Rust).
- **Session & Guest Cookie:** `HttpOnly`, `Secure` (HTTPS), `SameSite=Lax`. `guest_token` sinh ngẫu nhiên 32 bytes (CSPRNG), chỉ lưu bản hash `SHA-256` trong DB.
- **CSRF:** Bật CSRF middleware của Laravel Rust cho toàn bộ `POST`, `PATCH`, `PUT`, `DELETE`.
- **Rate Limiting (Axum/Laravel Rust Middleware + Cloudflare):**
  - `POST /login`, `POST /register`: tối đa 5–10 req/phút/IP.
  - `POST /de-thi-toeic/{slug}/start`: tối đa 10 req/phút/IP (tránh bot tạo rác `user_attempts`).
  - `PATCH /attempts/{id}/progress`: tối đa 60 req/phút/attempt.
  - `/admin/*`: yêu cầu `role IN ('admin', 'reviewer')` + khuyến nghị bảo vệ thêm bằng Cloudflare Access hoặc IP allowlist.

---

## 2. BỘ VALIDATOR CỨNG CHO ĐỀ THI 200 CÂU (RUST VALIDATOR)

Cả **AI Generation Workflow** lẫn **Admin JSON Import** và **Nút Publish** đều dùng chung 1 module `src/domain/test_validator.rs`. Đề thi chỉ được chuyển `status = 'published'` khi vượt qua **100% quy tắc sau**:

1. **Đủ số lượng & số thứ tự liên tục:** Đúng 200 câu, `question_number` chạy liên tục `1..=200`, không thiếu, không trùng.
2. **Đúng phân bổ 7 Part:**
   - Part 1: `1..=6` (6 câu, `group_id IS NULL`, bắt buộc có `image_url`, `options` có đúng 4 key `A,B,C,D`).
   - Part 2: `7..=31` (25 câu, `group_id IS NULL`, `options` có đúng 3 key `A,B,C`, `correct_option` thuộc `A,B,C`).
   - Part 3: `32..=70` (39 câu = 13 nhóm × 3 câu, `group_id IS NOT NULL`, mỗi nhóm có `transcript`).
   - Part 4: `71..=100` (30 câu = 10 nhóm × 3 câu, `group_id IS NOT NULL`, mỗi nhóm có `transcript`).
   - Part 5: `101..=130` (30 câu, `group_id IS NULL`, `content` không rỗng, 4 key `A,B,C,D`).
   - Part 6: `131..=146` (16 câu = 4 nhóm × 4 câu; `passages` HTML chứa đủ 4 placeholder `[[q_num]]` khớp đúng 4 số câu trong nhóm).
   - Part 7: `147..=200` (54 câu, `passages` có 1–3 văn bản không rỗng; mọi câu đều có `content` và 4 options `A,B,C,D`).
3. **Tính hợp lệ của đáp án & giải thích:**
   - `correct_option` phải tồn tại trong tập key của `options`.
   - Mọi câu đều có `explanation` không rỗng.
4. **Tính hợp lệ của Audio & Cue-points:**
   - `tests.full_audio_url` không rỗng, `full_audio_duration_ms > 0`.
   - Mọi câu Part 1–2 và nhóm Part 3–4 đều có `audio_start_ms < audio_end_ms <= full_audio_duration_ms`.
5. **SEO Metadata bắt buộc trước khi Publish:**
   - `title`, `slug`, `meta_title`, `meta_description`, `summary` không rỗng.

---

## 3. CẤU HÌNH MYSQL 8.0+ & CLOUDFLARE R2

### 3.1. Tinh chỉnh MySQL 8.0+ / 8.4 LTS cho Production
- `character-set-server = utf8mb4`
- `collation-server = utf8mb4_0900_ai_ci`
- `sql_mode = STRICT_TRANS_TABLES,NO_ZERO_IN_DATE,NO_ZERO_DATE,ERROR_FOR_DIVISION_BY_ZERO,NO_ENGINE_SUBSTITUTION`
- `innodb_buffer_pool_size`: cấp 50–65% RAM server (nếu chạy DB chung VPS) hoặc 70–75% RAM (nếu DB tách riêng).
- **Queue Worker trên MySQL:** Tận dụng `FOR UPDATE SKIP LOCKED` của MySQL 8+ để nhiều worker chạy song song không tranh chấp lock.
- **Dọn dẹp dữ liệu rác (Scheduled Task):** Chạy cron hàng đêm bằng Laravel Rust Scheduler để đánh dấu `status = 'expired'` cho các `user_attempts` quá hạn `expires_at` và xóa các `guest` attempt bỏ dở chưa trả lời câu nào sau 30 ngày.
- **Backup tự động:** Cron hàng ngày chạy `mysqldump --single-transaction --routines --triggers` nén `.sql.zst` và upload thẳng lên một **Private R2 Backup Bucket** (lưu giữ 30 ngày).

### 3.2. Quy chuẩn lưu trữ Cloudflare R2
Tách 2 bucket độc lập:
1. **`toeic-media-public`** (gắn custom domain `cdn.your-domain.com` qua Cloudflare):
   - Cấu trúc path bất biến (immutable):
     - `tests/{test_id}/v{ver}/audio/full.mp3`
     - `tests/{test_id}/v{ver}/audio/p1_q01.mp3` … `p4_g10.mp3`
     - `tests/{test_id}/v{ver}/images/p1_q01.webp` … `thumb.webp`
     - `static/audio/directions/part1.mp3` … `part4.mp3`
   - Header khi upload: `Cache-Control: public, max-age=31536000, immutable`.
   - Cấu hình CORS cho phép `GET`, `HEAD` từ domain chính (hỗ trợ Byte-Range Requests `206 Partial Content` để tua audio mượt mà).
2. **`toeic-backups-private`** (không public): Lưu bản sao lưu MySQL hằng ngày.

---

## 4. MÔ HÌNH TRIỂN KHAI PRODUCTION & GIÁM SÁT

### 4.1. Tiến trình chạy trên Server (1 VPS 2–4 vCPU, 4GB RAM đã chịu tải cực tốt nhờ Rust)
Quản lý toàn bộ bằng `systemd` (hoặc Docker Compose / Laravel Cloud):

| Service | Lệnh / Binary | Tài nguyên ước tính | Vai trò |
| --- | --- | --- | --- |
| `toeic-web` | Binary Laravel Rust (Release build) | ~30–100 MB RAM | Phục vụ Web, Inertia, API, Sitemap |
| `toeic-worker` | Binary Laravel Rust (`queue:work`) | ~50–150 MB RAM (+ FFmpeg peak) | Chạy AI Workflows, TTS, FFmpeg, Email |
| `toeic-scheduler` | Binary Laravel Rust (`schedule:work`) | ~20 MB RAM | Hết hạn attempt, dọn guest cũ, backup |
| `toeic-ssr` | `bun bootstrap/ssr/ssr.js` | ~80–150 MB RAM | Pre-render SSR cho trang SEO Vue 3 |
| `mysql` | MySQL 8.4 LTS | ~1–2 GB RAM | Cơ sở dữ liệu & Queue storage |
| `caddy` | Caddy 2 | ~30 MB RAM | Reverse Proxy + HTTPS tự động |

> **Cơ chế Fallback an toàn cho Inertia SSR:** Nếu tiến trình `toeic-ssr` tạm thời bị lỗi hoặc quá tải, Laravel Rust phải cấu hình timeout ngắn (VD: `500ms–1000ms`) và tự động fallback về client-side render thay vì trả lỗi `500` cho người dùng, đồng thời bắn cảnh báo (Telegram/Slack/Discord webhook) để systemd tự khởi động lại `toeic-ssr`.

### 4.2. Healthcheck & Observability
- `GET /healthz`: Kiểm tra tiến trình Web đang sống (`200 OK`).
- `GET /readyz`: Kiểm tra kết nối MySQL (`SELECT 1`), khả năng kết nối SSR server và ổ đĩa trống cho FFmpeg.
- **Structured Logging (`tracing`):** Log JSON kèm `request_id`, `attempt_id`, `run_id` để dễ truy vết khi debug lỗi API AI hoặc lỗi nộp bài.
- **Cảnh báo tự động:** Bắn thông báo về Telegram/Slack khi:
  - Một `ai_generation_runs` chuyển `status = 'needs_review'` (nhắc Admin vào duyệt) hoặc `failed`.
  - Chi phí AI trong tháng vượt ngưỡng ngân sách định trước.
  - Tiến trình `toeic-ssr` hoặc `toeic-worker` bị restart.
