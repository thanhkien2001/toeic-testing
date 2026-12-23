# 01. ĐẶC TẢ PIPELINE AI SINH 100% ĐỀ THI & AUDIO TOEIC

Tài liệu này quy định kiến trúc kỹ thuật chi tiết cho pipeline tạo đề thi TOEIC Listening & Reading tự động 100% bằng AI, chạy bất đồng bộ bằng **Laravel Rust Durable Workflows & Queues**, xuất dữ liệu đạt chuẩn JSON V2 và tải media lên **Cloudflare R2**.

---

## 1. MA TRẬN CẤU TRÚC CHUẨN TOEIC NEW FORMAT (200 CÂU)

Mọi đề thi Full Test trước khi cho phép chuyển sang trạng thái `reviewing` hoặc `published` **bắt buộc** vượt qua Validator với thông số chính xác sau:

| Part | Dạng | Dải câu | Số câu | Số nhóm | Số đáp án/câu | Yêu cầu đặc thù |
| --- | --- | --- | --- | --- | --- | --- |
| **Part 1** | Mô tả tranh | 1 – 6 | 6 | — | 4 (`A–D`) | 1 ảnh/câu (WebP), 1 audio/câu; 4–5 ảnh có người, 1–2 ảnh chỉ vật/cảnh |
| **Part 2** | Hỏi – Đáp | 7 – 31 | 25 | — | **3 (`A–C`)** | Chỉ audio; đa dạng Wh-, Yes/No, lựa chọn, câu trần thuật, trả lời gián tiếp (~30%) |
| **Part 3** | Hội thoại ngắn | 32 – 70 | 39 | 13 (×3 câu) | 4 (`A–D`) | 2–3 nhóm có **3 người nói**; 2–3 nhóm có **bảng/biểu đồ** (`has_graphic=true`) |
| **Part 4** | Bài nói ngắn | 71 – 100 | 30 | 10 (×3 câu) | 4 (`A–D`) | 1 người nói (thông báo, tin nhắn thoại, quảng cáo...); 2–3 nhóm có **bảng/biểu đồ** |
| **Part 5** | Điền từ câu đơn | 101 – 130 | 30 | — | 4 (`A–D`) | Phân bổ cân bằng: Từ loại (8–10), Từ vựng (10–12), Ngữ pháp/Thì/Giới từ/Liên từ (10) |
| **Part 6** | Điền từ đoạn văn | 131 – 146 | 16 | 4 (×4 câu) | 4 (`A–D`) | Mỗi đoạn dùng placeholder `[[131]]..[[134]]`; bắt buộc **1 câu điền cả câu hoàn chỉnh** / đoạn |
| **Part 7** | Đọc hiểu | 147 – 200 | 54 | 15 | 4 (`A–D`) | **10 bài đơn** (Q147–175: 29 câu) + **2 bài đôi** (Q176–185: 10 câu) + **3 bài ba** (Q186–200: 15 câu); có câu chèn vị trí `[1]–[4]` và câu đối chiếu chéo văn bản |

---

## 2. QUY TRÌNH CHỐNG AI "ẢO GIÁC" (ANTI-HALLUCINATION ORDER)

Để tránh lỗi phổ biến nhất của đề TOEIC sinh bằng AI (ảnh không khớp lời mô tả, bảng biểu sai số, câu hỏi có 2 đáp án đúng), pipeline bắt buộc thực hiện theo đúng thứ tự sau:

### 2.1. Part 1 (Ảnh trước → Vision LLM viết đề sau)
1. **Bước 1 (Scene Planner):** LLM sinh 6 kịch bản bối cảnh TOEIC kinh điển (văn phòng, quán cà phê, công trường, sân bay, cửa hàng, phòng họp — không trùng lặp chủ đề).
2. **Bước 2 (Image Generation):** Gọi Image API (Imagen / Flux) tạo 6 ảnh phong cách ảnh chụp thực tế (photorealistic, ánh sáng tự nhiên, không chứa chữ lộn xộn), chuyển sang định dạng **WebP (max width 1024px, quality 82)** và upload lên R2.
3. **Bước 3 (Vision Question Writer):** Đưa **chính bức ảnh đã tạo** vào Vision LLM để viết:
   - 1 câu mô tả **đúng 100%** chi tiết nhìn thấy rõ trong ảnh.
   - 3 câu gây nhiễu (bẫy động từ gần nghĩa, bẫy trạng thái bị động/chủ động, bẫy vật thể có trong ảnh nhưng sai hành động).
   - Xáo trộn vị trí đáp án đúng (`A/B/C/D`) và viết giải thích tiếng Việt.

### 2.2. Part 3 & Part 4 có Biểu đồ/Bảng (Structured Data trước → Script sau)
> **Quy tắc cứng:** **TUYỆT ĐỐI KHÔNG** dùng mô hình vẽ ảnh AI để vẽ bảng giá, lịch trình, bản đồ có chữ (AI vẽ text dễ sai chính tả và sai số).
1. **Bước 1 (Graphic Spec):** LLM sinh dữ liệu cấu trúc (HTML `<table>` sạch hoặc SVG đơn giản cho sơ đồ tầng/biểu đồ cột) với 4–6 mục rõ ràng.
2. **Bước 2 (Dialogue/Talk Writer):** Truyền nguyên văn bảng HTML/SVG đó vào prompt để viết lời thoại Part 3/4 sao cho có đúng 1 câu hỏi dạng *"Look at the graphic..."* yêu cầu **kết hợp thông tin nghe được với dữ liệu trong bảng** (không đọc thẳng đáp án trong audio).

### 2.3. Part 5, 6, 7 (Structured Output + Blueprint Distribution)
- Dùng **Strict JSON Schema (Structured Outputs)** của LLM để ép kiểu output 100% đúng schema.
- Sinh **Test Blueprint** trước (chủ đề công ty, tên nhân vật, phân bổ `skill_tags`) để 200 câu trong cùng 1 đề không lặp tên công ty, không lặp cấu trúc ngữ pháp.
- Với **Part 6**: bắt buộc dùng đúng marker `[[131]]`, `[[132]]`, `[[133]]`, `[[134]]` trong chuỗi HTML.
- Với **Part 7**: đa dạng thể loại (`email`, `text_chain`, `memo`, `article`, `invoice`, `web_page`, `schedule`, `review`). Các bài đôi/ba bắt buộc có ít nhất 1–2 câu hỏi phải tổng hợp thông tin từ 2 văn bản trở lên.

### 2.4. Bước AI Critic (Tự giải mù — Blind Verification)
Sau khi sinh xong text 200 câu, pipeline chạy một bước **AI Critic** dùng model mạnh (hoặc model khác với model sinh đề):
- **Đầu vào:** Chỉ gửi đề bài, ảnh/bảng, transcript và 4 phương án — **ẩn `correct_option` và `explanation`**.
- **Nhiệm vụ của Critic:**
  1. Tự chọn đáp án đúng và chấm điểm tự tin (`confidence: 0.0–1.0`).
  2. Kiểm tra xem có **2 đáp án đều hợp lý** hay câu hỏi bị mơ hồ/sai ngữ pháp hay không.
  3. Kiểm tra phân bổ đáp án đúng toàn đề (tránh trường hợp đáp án `B` chiếm 50% đề).
- **Xử lý tự động:**
  - Nếu đáp án Critic **khác** `correct_option` gốc, hoặc Critic báo `ambiguous=true` → tự động **regenerate riêng câu/nhóm đó** (tối đa 2 lần). Nếu vẫn lệch, gắn cờ `needs_manual_check` nổi bật trên màn hình Admin Review.

---

## 3. ĐẶC TẢ AUDIO PIPELINE (TTS + FFMPEG + CUE-POINTS)

### 3.1. Bộ giọng đọc chuẩn TOEIC (4 Accent)
Cấu hình `voice_pool` trong `ai_generation_runs.config` gồm tối thiểu 8 giọng nam/nữ đại diện 4 chất giọng TOEIC thật:
- **US (Mỹ):** ~40% (1 nam, 1 nữ)
- **UK (Anh):** ~25% (1 nam, 1 nữ)
- **AU (Úc):** ~20% (1 nam, 1 nữ)
- **CA (Canada):** ~15% (1 nam, 1 nữ)
- Thêm 1 giọng **Narrator (US)** cố định để đọc Directions, số câu (*"Number 1. Look at the picture marked number 1..."*, *"Questions 32 through 34 refer to the following conversation..."*).

> **Tối ưu chi phí:** Các đoạn audio **Directions** (lời hướng dẫn mở đầu Part 1, 2, 3, 4) và **Number 1..100** chỉ cần sinh **1 lần duy nhất** và lưu sẵn làm static asset trên R2 để tái sử dụng cho mọi đề thi!

### 3.2. Kịch bản khoảng nghỉ (Silence Timing) chuẩn phòng thi
| Phần | Cấu trúc ghép mỗi mục | Khoảng nghỉ chuẩn |
| --- | --- | --- |
| **Part 1** | `[Number X]` → 1s → `[A]` → 0.8s → `[B]` → 0.8s → `[C]` → 0.8s → `[D]` → **5.0s** | 5s để chọn đáp án |
| **Part 2** | `[Number X]` → 0.8s → `[Question]` → 1.0s → `[A]` → 0.7s → `[B]` → 0.7s → `[C]` → **5.0s** | 5s để chọn đáp án |
| **Part 3** | `[Questions X–Z refer to...]` → 1.0s → `[Turn 1]` → 0.4s → `[Turn 2]` ... → 1.0s → `[Q1]` → **8.0s** → `[Q2]` → **8.0s** → `[Q3]` → **8.0s** | 8s sau mỗi câu hỏi |
| **Part 4** | `[Questions X–Z refer to...]` → 1.0s → `[Monologue]` → 1.0s → `[Q1]` → **8.0s** → `[Q2]` → **8.0s** → `[Q3]` → **8.0s** | 8s sau mỗi câu hỏi |

### 3.3. Quy trình FFmpeg Stitch & Tự động trích xuất `audio_start_ms` / `audio_end_ms`
1. Mỗi câu (Part 1, 2) và mỗi nhóm (Part 3, 4) được ghép thành 1 clip hoàn chỉnh, chuẩn hóa âm lượng `loudnorm=I=-16:TP=-1.5:LRA=11`, nén **MP3 mono 64kbps (hoặc 96kbps), sample rate 24kHz/44.1kHz**.
   - Với 64kbps mono, file Full Audio 45 phút chỉ nặng **~21.6 MB** (tải cực nhanh trên 4G, tiết kiệm dung lượng R2).
2. Khi chạy lệnh ghép toàn bộ 100 câu thành `full.mp3`, worker đo thời lượng chính xác từng clip bằng `ffprobe` (theo mili-giây) và cộng dồn `cursor_ms`:
   - Ghi chính xác `audio_start_ms` và `audio_end_ms` vào từng dòng `questions` (Part 1, 2) và `question_groups` (Part 3, 4).
   - Ghi tổng thời lượng vào `tests.full_audio_duration_ms`.
3. **Lợi ích kép:**
   - **Chế độ Full Test:** Đồng bộ thanh tiến trình & khôi phục chính xác vị trí câu đang nghe khi người dùng F5.
   - **Trang Kết quả & Practice Mode:** Có thể phát trực tiếp `audio_url` riêng lẻ hoặc seek đúng đoạn `[audio_start_ms, audio_end_ms]` trong `full.mp3`.

---

## 4. KIẾN TRÚC DURABLE WORKFLOW TRÊN LARAVEL RUST

Không sinh 200 câu trong 1 HTTP request hay 1 job đơn lẻ. Toàn bộ pipeline chạy qua **Laravel Rust Workflows** (`laravel::workflow`) kết hợp bảng `ai_generation_runs` & `ai_generation_steps`:

```mermaid
flowchart TD
    S0["Step 0: Generate Blueprint (Chủ đề, Skill matrix)"] --> S1["Step 1: Part 1 (6 Images -> Vision -> Text)"]
    S0 --> S2["Step 2: Part 2 (25 Qs, 3 options)"]
    S0 --> S3["Step 3: Part 3 (13 Groups: Graphic -> Script -> Qs)"]
    S0 --> S4["Step 4: Part 4 (10 Groups: Graphic -> Script -> Qs)"]
    S0 --> S5["Step 5: Part 5 (30 Qs)"]
    S0 --> S6["Step 6: Part 6 (4 Groups, [[blank]])"]
    S0 --> S7["Step 7: Part 7 (15 Groups: Single/Double/Triple)"]
    S1 & S2 & S3 & S4 & S5 & S6 & S7 --> S8["Step 8: AI Critic (Blind Solver + Auto-Fix)"]
    S8 --> S9["Step 9: HTML Sanitize (ammonia) & Schema Validator"]
    S9 --> S10["Step 10: TTS Generation (Part 1-4 Clips)"]
    S10 --> S11["Step 11: FFmpeg Stitch -> full.mp3 + Cue-points"]
    S11 --> S12["Step 12: Upload R2 + Commit DB Transaction"]
    S12 --> S13["Status = 'reviewing' (Admin Human Review)"]
```

### Quy tắc Idempotency & Retry
- Trước khi thực thi mỗi `step_key`, worker kiểm tra `ai_generation_steps`: nếu `status == 'succeeded'` thì đọc thẳng `output_payload` (bỏ qua gọi API).
- Lỗi mạng / HTTP `429` / `5xx` từ AI Provider: retry tự động tối đa 3 lần với exponential backoff (`10s`, `30s`, `90s`).
- Mỗi lần gọi AI đều ghi lại `input_tokens`, `output_tokens`, `tts_characters`, `cost_usd` và cộng dồn lên `ai_generation_runs.total_cost_usd`.

---

## 5. ƯỚC TÍNH CHI PHÍ & QUY TRÌNH HUMAN-IN-THE-LOOP

### 5.1. Ước tính tài nguyên cho 1 Full Test 200 câu
- **LLM Text + Vision + AI Critic:** ~120.000 – 180.000 tokens (đọc + sinh).
- **Image Generation (Part 1):** 6 ảnh.
- **TTS (Part 1–4):** ~55.000 – 70.000 ký tự (~10.000 – 12.000 từ tiếng Anh, chưa tính Directions tái sử dụng).
- Tổng chi phí ước tính thường chỉ dao động khoảng **\$1 – \$4 / Full Test** tùy bộ provider (Gemini / OpenAI / Google Cloud TTS / ElevenLabs).

### 5.2. Checklist duyệt đề trước khi Publish (Admin Review)
Trạng thái mặc định sau khi Workflow hoàn tất là `status = 'reviewing'`. Admin/Reviewer kiểm tra nhanh các mục ưu tiên:
1. Tất cả câu bị AI Critic gắn cờ `needs_manual_check`.
2. 6 ảnh Part 1 (kiểm tra khớp 100% đáp án đúng, không bị dị dạng bàn tay/vật thể gây hiểu nhầm).
3. Các bảng biểu Part 3, 4, 7 hiển thị đẹp trên cả Desktop lẫn Mobile.
4. Nghe lướt 2–3 đoạn chuyển tiếp trong `full.mp3` (đảm bảo âm lượng đều, khoảng nghỉ đúng nhịp).
5. Kiểm tra `meta_title`, `meta_description`, `summary` để đảm bảo nội dung giới thiệu đề tự nhiên cho SEO → bấm **Publish**.
