# 02. ĐẶC TẢ FRONTEND INERTIA.JS + VUE 3 + SSR

Tài liệu này quy định cấu trúc mã nguồn Frontend, cơ chế tích hợp **Laravel Rust ↔ Inertia.js (Vue 3 + TypeScript + Tailwind CSS)**, chiến lược **SSR (`INERTIA_SSR=true`)**, và kiến trúc trạng thái cho **Phòng thi TOEIC** (Audio Controller, Server-synced Timer, Auto-save 3 lớp, Split-screen).

---

## 1. CẤU TRÚC THƯ MỤC FRONTEND & ROOT VIEW

```text
resources/
├── views/
│   └── app.html                      # Root template (MiniJinja) nạp Vite, {{ inertia_head }}, {{ inertia }}
├── css/
│   └── app.css                       # Tailwind CSS v4 + typography cho đoạn văn Part 6/7
└── js/
    ├── app.ts                        # Entry point phía trình duyệt (createInertiaApp + createSSRApp)
    ├── ssr.ts                        # Entry point cho Inertia SSR server (Bun / Node.js)
    ├── types/
    │   ├── inertia.d.ts              # SharedProps (auth, flash, csrf_token, app_url)
    │   └── toeic.ts                  # ExamPayload, QuestionDto, GroupDto, ResultPayload
    ├── composables/
    │   ├── useExamStore.ts           # Quản lý đáp án, cờ đánh dấu, điều hướng 200 câu
    │   ├── useExamTimer.ts           # Đồng hồ đếm ngược đồng bộ server_now & expires_at
    │   ├── useExamAutosave.ts        # Auto-save 3 lớp (localStorage + debounced PATCH + sendBeacon)
    │   ├── useAudioController.ts     # Điều khiển Audio cho Full Test (khóa tua) & Practice (cue-points)
    │   └── usePassageHighlight.ts    # Công cụ bôi đen highlight đoạn văn Part 6 & 7
    ├── Layouts/
    │   ├── PublicLayout.vue          # Header/Footer gọn nhẹ tối ưu Core Web Vitals cho trang SEO
    │   ├── ExamLayout.vue            # Layout phòng thi toàn màn hình (không footer, không sidebar marketing)
    │   └── AdminLayout.vue           # Layout quản trị đề & theo dõi AI Workflow
    ├── Components/
    │   ├── SeoHead.vue               # Wrapper <Head> chuẩn hóa title, description, canonical, OG, JSON-LD
    │   └── exam/
    │       ├── ExamTopBar.vue        # Tab Part 1-7, Đồng hồ, Trạng thái lưu, Nút Nộp bài
    │       ├── AudioPlayerBar.vue    # Trình phát Audio cố định, không unmount khi đổi Part
    │       ├── QuestionSingle.vue    # Render Part 1, 2, 5
    │       ├── QuestionGroupSplit.vue# Split-screen 55/45 cho Part 3, 4 (graphic), 6, 7
    │       ├── PassageRenderer.vue   # Render HTML an toàn + nút click [[131]] & [1]-[4]
    │       └── QuestionNavigator.vue # Bảng 200 ô số bên phải (trắng/xanh/vàng)
    └── Pages/
        ├── Home.vue
        ├── Tests/
        │   ├── Index.vue             # Danh sách đề thi
        │   └── Show.vue              # Chi tiết đề thi + chọn Full Test / Practice Mode
        ├── Practice/
        │   └── PartLanding.vue       # Trang SEO luyện riêng từng Part 1-7
        ├── Exam/
        │   ├── Take.vue              # Phòng thi (Client-heavy, noindex)
        │   └── Result.vue            # Kết quả 10-990, phân tích Part/Skill, transcript & giải thích
        ├── Account/
        │   └── History.vue           # Lịch sử làm bài & biểu đồ tiến độ
        └── Admin/
            ├── Tests/Index.vue       # Danh sách đề + modal kích hoạt AI Generation Workflow
            └── Tests/Review.vue      # Màn hình duyệt câu hỏi AI, nghe thử audio & Publish
```

### Root View (`resources/views/app.html`)
```html
<!DOCTYPE html>
<html lang="vi">
<head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <meta name="csrf-token" content="{{ csrf_token }}" />
    {{ inertia_head }}
    {{ vite("resources/js/app.ts") }}
</head>
<body class="bg-slate-50 text-slate-900 antialiased">
    {{ inertia }}
</body>
</html>
```

---

## 2. CHIẾN LƯỢC INERTIA SSR & CODE-SPLITTING

### 2.1. Cấu hình SSR (`INERTIA_SSR=true`)
- **Runtime khuyên dùng:** **Bun** (nhanh, tốn ít RAM hơn Node.js) hoặc Node.js 22 LTS chạy song song làm background service ở nội bộ `127.0.0.1:13714`.
- **Chính sách SSR theo nhóm trang:**
  - **Bắt buộc SSR:** Tất cả trang Public SEO (`/`, `/de-thi-toeic`, `/de-thi-toeic/{slug}`, `/luyen-tap/part-{n}`).
  - **Không cần hoặc bỏ qua SSR (Client-only render):** `/attempts/{id}`, `/ket-qua/{id}`, `/tai-khoan/*`, `/admin/*` (giảm tải CPU cho SSR server và tránh hydration mismatch từ audio/timer/biểu đồ).
- **Quy tắc chống lỗi Hydration trên Vue 3:**
  - Tuyệt đối không truy cập `window`, `document`, `localStorage`, `Audio`, `Date.now()` trực tiếp trong `<script setup>` top-level. Mọi logic liên quan trình duyệt phải đặt trong `onMounted()` hoặc guarded bằng `if (typeof window !== 'undefined')`.
  - Mọi ngày giờ hiển thị trên trang Public phải format thống nhất theo múi giờ `Asia/Ho_Chi_Minh` từ server hoặc dùng hàm format deterministic.

### 2.2. Vite Code-Splitting bảo vệ Core Web Vitals
- Trong `resources/js/app.ts`, dùng **lazy dynamic import** (`import.meta.glob('./Pages/**/*.vue')` không bật `{ eager: true }` ở client bundle; chỉ bật `eager: true` ở `ssr.ts`).
- Nhờ đó, người dùng/Googlebot vào trang SEO `/de-thi-toeic/{slug}` **không bao giờ phải tải JS của Phòng thi hay biểu đồ Admin/Result**.

---

## 3. HỢP ĐỒNG DỮ LIỆU LARAVEL RUST ↔ VUE 3 (TYPESCRIPT PROPS)

### 3.1. Shared Props (`HandleInertiaRequests`)
Mọi trang Inertia đều nhận các prop dùng chung từ Rust middleware:
```ts
export interface SharedProps {
  auth: {
    user: { id: number; full_name: string; email: string; role: 'user' | 'admin' | 'reviewer'; target_score: number } | null;
    is_guest: boolean;
  };
  csrf_token: string;
  flash: { success?: string; error?: string };
  app_url: string;
}
```

### 3.2. Props Phòng thi (`Pages/Exam/Take.vue`)
> **Ràng buộc bảo mật:** Rust backend chỉ serialize qua `ExamQuestionDto` — **hoàn toàn không tồn tại** các field `correct_option`, `transcript`, `explanation` trong payload JSON.

```ts
export interface ExamTakeProps {
  attempt: {
    id: number;
    mode: 'full' | 'practice';
    selected_parts: number[];
    started_at: string;            // ISO-8601 UTC
    expires_at: string | null;     // ISO-8601 UTC
    server_now: string;            // Dùng tính clock_offset tránh lệch giờ máy người dùng
    audio_position_ms: number;
  };
  test: {
    id: number;
    title: string;
    slug: string;
    full_audio_url: string | null;
    full_audio_duration_ms: number | null;
  };
  groups: ExamGroupDto[];          // Part 3, 4, 6, 7 (không chứa transcript)
  questions: ExamQuestionDto[];    // 200 câu hoặc các câu thuộc selected_parts
  saved_answers: Record<number, { selected_option: 'A' | 'B' | 'C' | 'D' | null; is_flagged: boolean }>;
}
```

---

## 4. KIẾN TRÚC PHÒNG THI (`Pages/Exam/Take.vue`)

### 4.1. Nguyên tắc Audio không bao giờ bị ngắt
- Toàn bộ 7 Part (hoặc các Part đã chọn) được quản lý bên trong **1 page component duy nhất (`Take.vue`)**.
- `<AudioPlayerBar>` được mount ở tầng trên của `Take.vue`. Chuyển giữa các Part 1–7 chỉ đổi reactive state `activePart`, dùng `v-show` hoặc render có điều kiện phần câu hỏi bên dưới → `<audio>` element **không bị destroy/reload**.
- **Xử lý chính sách Autoplay của trình duyệt (Chrome/Safari):**
  - Trình duyệt chặn tự động phát audio có tiếng khi vừa load trang (đặc biệt sau khi F5).
  - Giải pháp: Hiển thị một modal overlay gọn ở lần vào phòng thi hoặc sau F5: **"Sẵn sàng làm bài / Tiếp tục nghe từ phút XX:YY"** → 1 cú click của người dùng vừa mở khóa AudioContext/HTMLAudioElement vừa seek ngay tới `audio_position_ms` đã lưu!

### 4.2. Hành vi Audio Controller theo 2 chế độ
| Tính năng | Full Test (`mode = 'full'`) | Practice Mode (`mode = 'practice'`) |
| --- | --- | --- |
| Nguồn audio | 1 file `full_audio_url` chạy xuyên suốt | Từng câu/nhóm phát theo `audio_url` riêng hoặc seek `[audio_start_ms, audio_end_ms]` |
| Thanh tua & Tạm dừng | **Khóa hoàn toàn** (chỉ cho chỉnh âm lượng) | Mở toàn bộ: Play/Pause, tua ±5s, chọn tốc độ `0.75x / 1.0x / 1.25x / 1.5x` |
| Đồng bộ giao diện | Dùng `audio_start_ms` / `audio_end_ms` để highlight câu/Part đang phát (tùy chọn tự cuộn) | Bấm nút Loa ngay tại từng câu/nhóm để nghe lại |
| Lưu vị trí | Gửi `audio_position_ms` kèm mỗi lần auto-save (và mỗi 10s) | Không cần khóa vị trí |

### 4.3. Đồng hồ đếm ngược đồng bộ Server (`useExamTimer.ts`)
1. Khi vào trang: tính `clockOffsetMs = Date.parse(attempt.server_now) - Date.now()`.
2. Thời gian còn lại tại mọi thời điểm:
   `remainingMs = Date.parse(attempt.expires_at) - (Date.now() + clockOffsetMs)`.
3. Khi `remainingMs <= 300_000` (5 phút cuối): chuyển màu đồng hồ sang đỏ và nhấp nháy nhẹ.
4. Khi `remainingMs <= 0`: khóa nút chọn đáp án, xả ngay hàng đợi đáp án chưa lưu và gọi `POST /attempts/{id}/submit` tự động.

### 4.4. Cơ chế Auto-save 3 lớp (`useExamAutosave.ts`)
Tránh tuyệt đối tình trạng rớt mạng hoặc F5 làm mất 100 câu đã làm:
1. **Lớp 1 (Tức thì — `localStorage`):** Ngay khi người dùng chọn đáp án hoặc cắm cờ, ghi ngay vào `localStorage` theo key `toeic_draft_{attempt_id}` kèm `updated_at`. Nếu mạng rớt và người dùng F5, ứng dụng tự so sánh và đồng bộ các đáp án mới hơn trong `localStorage` lên server khi có mạng lại.
2. **Lớp 2 (Định kỳ & Debounce — `PATCH /attempts/{id}/progress`):** Gom các câu vừa thay đổi (`dirtyAnswers`) và gửi 1 batch request sau **1.5 giây** kể từ thao tác cuối cùng (hoặc tối đa **30 giây**/lần khi đang phát audio Full Test). Header đính kèm `X-CSRF-TOKEN`.
3. **Lớp 3 (Thoát trang đột ngột — `pagehide` / `visibilitychange`):** Khi người dùng đóng tab hoặc chuyển app trên điện thoại, nếu `dirtyAnswers` còn phần tử, dùng `fetch(..., { keepalive: true })` (kèm CSRF header) để đẩy nốt dữ liệu lên server.
4. Hiển thị chỉ báo góc trên: *"Đã lưu lúc 14:22"* / *"Đang lưu..."* / *"Mất kết nối — Đang lưu tạm trên máy"*.

### 4.5. Giao diện Split-screen & Tương tác tiện ích
- **Part 1, 2, 5:** 1 cột căn giữa (`max-w-3xl`), ảnh Part 1 hỗ trợ bấm phóng to (lightbox).
- **Part 3, 4 (có biểu đồ) & Part 6, 7:**
  - *Desktop (`lg:` trở lên):* Chia 2 cột `55% / 45%` với thanh cuộn độc lập (`overflow-y-auto h-[calc(100vh-112px)]`). Cột trái hiển thị đoạn văn/bảng biểu (có tab chuyển nhanh Document 1 / Document 2 / Document 3 cho bài đôi/ba Part 7); cột phải hiển thị câu hỏi tương ứng.
  - *Mobile/Tablet:* Chuyển sang chế độ Tab hoặc Split dọc có thể kéo gọn phần đoạn văn để không bị chật.
- **Placeholder tương tác (`PassageRenderer.vue`):**
  - Chuyển `[[131]]` (Part 6) thành nút badge `[131]` có màu trạng thái (chưa chọn / đã chọn đáp án A–D); bấm vào badge sẽ cuộn mượt đến câu 131 ở cột phải.
  - Highlight rõ mốc `[1]`, `[2]`, `[3]`, `[4]` (Part 7) cho câu hỏi chèn câu.
- **Highlight đoạn văn (Client-only):** Cho phép bôi đen đoạn text trong passage và bấm nút Highlight vàng (như phòng thi máy tính thật), xóa khi nộp bài.
- **Phím tắt (Desktop):** Phím `1/2/3/4` hoặc `A/B/C/D` chọn đáp án câu đang focus, `F` cắm cờ, `←`/`→` chuyển câu.

---

## 5. TRANG KẾT QUẢ (`Pages/Exam/Result.vue`) & ADMIN REVIEW

### 5.1. Trang Kết quả & Ôn tập
- **Khối tổng quan:**
  - *Full Test:* Hiển thị đồng hồ điểm tổng **10–990**, tách rõ **Listening (5–495)** và **Reading (5–495)**, so sánh với `target_score` của người dùng.
  - *Practice Mode:* Hiển thị **Số câu đúng / Tổng câu** và **% Chính xác** (không hiển thị điểm 10–990 gây sai lệch).
- **Phân tích chi tiết:**
  - Bảng thống kê tỷ lệ đúng theo từng Part (Part 1 → Part 7).
  - Top 5 kỹ năng yếu nhất tổng hợp từ `skill_tags` (VD: *"Part 5 — Giới từ: 2/6 đúng"*).
- **Chế độ Xem lại bài làm (Review Mode):**
  - Bộ lọc nhanh: `Tất cả` · `Câu làm sai` · `Câu bỏ trống` · `Câu cắm cờ`.
  - Mỗi câu hiển thị: Đáp án bạn chọn (đỏ nếu sai), đáp án đúng (xanh), nút **Nghe lại đúng câu này** (dùng `audio_start_ms`–`audio_end_ms`), hộp **Transcript** (có toggle ẩn/hiện) và **Giải thích tiếng Việt**.
- **CTA cho Guest:** Nếu là khách vãng lai, hiện banner *"Đăng ký miễn phí trong 10 giây để lưu bài thi này vào hồ sơ và theo dõi tiến độ"*.

### 5.2. Màn hình Admin AI Review (`Pages/Admin/Tests/Review.vue`)
- Xem tiến trình realtime từng bước trong `ai_generation_steps` (thanh tiến độ, trạng thái, chi phí USD tạm tính, nút **Retry step** nếu 1 bước lỗi).
- Bộ lọc **Chỉ hiện câu bị AI Critic gắn cờ** để Reviewer tập trung xử lý nhanh trong 10–15 phút.
- Form sửa trực tiếp nội dung câu hỏi, đáp án đúng, giải thích, thay ảnh Part 1 hoặc chạy regenerate riêng 1 câu/1 clip audio trước khi bấm **Publish**.
