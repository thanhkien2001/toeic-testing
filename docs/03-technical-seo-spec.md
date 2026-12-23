# 03. ĐẶC TẢ TECHNICAL SEO (INERTIA VUE 3 SSR)

Tài liệu này quy định toàn bộ tiêu chuẩn SEO kỹ thuật cho web thi thử TOEIC chạy **Laravel Rust + Inertia.js Vue 3 + SSR (`INERTIA_SSR=true`)**, nhằm đảm bảo Googlebot thu thập đầy đủ nội dung, đạt điểm Core Web Vitals cao và an toàn trước chính sách chống nội dung AI mỏng của Google.

---

## 1. KIẾN TRÚC URL & CHÍNH SÁCH INDEXATION

### 1.1. Quy chuẩn URL tiếng Việt chuẩn SEO
- Dùng chữ thường, không dấu, phân tách bằng dấu gạch nối `-`, không có trailing slash `/` dư thừa (301 redirect thống nhất về bản không có trailing slash).
- Không đưa ID kỹ thuật vô nghĩa vào URL public nếu đã có `slug` duy nhất.

| Nhóm trang | URL mẫu | Robots Meta | Sitemap | SSR |
| --- | --- | --- | --- | --- |
| Trang chủ | `/` | `index, follow` | Có (priority 1.0) | Bắt buộc |
| Thư viện đề thi | `/de-thi-toeic` | `index, follow` | Có (priority 0.9) | Bắt buộc |
| Trang bộ lọc/phân trang | `/de-thi-toeic?page=2&difficulty=hard` | `noindex, follow` (với filter) / Canonical về `/de-thi-toeic` | Không | Có |
| Chi tiết 1 đề thi | `/de-thi-toeic/{slug}` | `index, follow` | Có (priority 0.8) | Bắt buộc |
| Trang luyện theo Part | `/luyen-tap/part-1` … `/luyen-tap/part-7` | `index, follow` | Có (priority 0.8) | Bắt buộc |
| Hướng dẫn tính điểm / Cấu trúc | `/huong-dan/cach-tinh-diem-toeic` | `index, follow` | Có (priority 0.7) | Bắt buộc |
| **Phòng thi đang làm** | `/attempts/{id}` | **`noindex, nofollow`** | **Không** | Không |
| **Trang kết quả cá nhân** | `/ket-qua/{id}` | **`noindex, nofollow`** | **Không** | Không |
| Tài khoản / Đăng nhập / Admin | `/tai-khoan/*`, `/login`, `/admin/*` | **`noindex, nofollow`** | **Không** | Không |

### 1.2. Cấu hình `GET /robots.txt`
Render trực tiếp từ Rust route handler:
```text
User-agent: *
Allow: /
Disallow: /attempts/
Disallow: /ket-qua/
Disallow: /tai-khoan/
Disallow: /admin/
Disallow: /api/

Sitemap: https://your-domain.com/sitemap.xml
```

---

## 2. META TAGS, OPEN GRAPH & VERIFICATION CHO INERTIA SSR

### 2.1. Component chuẩn `<SeoHead>` (`Components/SeoHead.vue`)
Mọi trang public dùng chung component `<SeoHead>` bọc `<Head>` của `@inertiajs/vue3` để đảm bảo **không trang nào bị thiếu thẻ meta**:
- `<title>`: Dài 50–60 ký tự, có từ khóa chính ở đầu (VD: `Thi Thử TOEIC 2026 - Test 01 Có Đáp Án & Giải Thích | Brand`).
- `<meta name="description">`: Dài 140–155 ký tự, nêu rõ 200 câu, 120 phút, file nghe chuẩn, chấm điểm 10–990.
- `<link rel="canonical" :href="canonicalUrl" />`: Luôn dùng URL tuyệt đối (`https://...`), loại bỏ các tham số tracking (`utm_*`, `fbclid`, `gclid`).
- **Open Graph & Zalo/Facebook Share:**
  - `og:type` (`website` hoặc `article`)
  - `og:title`, `og:description`, `og:url`, `og:locale="vi_VN"`
  - `og:image` (kích thước chuẩn `1200x630px` WebP/PNG từ R2 — đảm bảo share link lên Facebook/Zalo/Messenger hiện thumbnail rõ nét)
  - `twitter:card="summary_large_image"`

### 2.2. Kiểm chứng bắt buộc cho SSR (Automated Smoke Test)
Trước mỗi lần release, chạy lệnh kiểm tra HTML thô mà server Rust trả về (không chạy JS):
```bash
curl -s https://your-domain.com/de-thi-toeic/de-thi-thu-toeic-2026-test-01 | grep -E "<title>|canonical|og:title|application/ld\+json|<h1"
```
**Tiêu chí đạt:** Toàn bộ `<title>`, `<link rel="canonical">`, `og:*`, JSON-LD và nội dung `<h1>` + mô tả đề thi phải xuất hiện **ngay trong HTML tĩnh trả về từ SSR**, không bị rỗng chờ JavaScript hydrate.

---

## 3. STRUCTURED DATA (JSON-LD SCHEMA)

Chèn `<script type="application/ld+json">` thông qua SSR trên từng loại trang:

1. **Trang chủ (`/`):** `WebSite` (kèm `SearchAction` trỏ tới `/de-thi-toeic?q={search_term_string}`) + `Organization`.
2. **Trang chi tiết đề thi (`/de-thi-toeic/{slug}`):**
   - `BreadcrumbList`: `Trang chủ` → `Đề thi thử TOEIC` → `{test.title}`.
   - `LearningResource` (kèm `educationalLevel`, `timeRequired: "PT120M"`, `inLanguage: "en"`, `isAccessibleForFree: true`).
   - `FAQPage` (3–4 câu hỏi ngắn gọn thực tế về đề thi: thời gian làm bài, thang điểm, cách luyện từng Part).
3. **Trang luyện Part (`/luyen-tap/part-{n}`):** `BreadcrumbList` + `Course` / `LearningResource` mô tả cấu trúc Part và mẹo làm bài.

---

## 4. SITEMAP XML ĐỘNG & CACHING

- Route `GET /sitemap.xml` được xử lý trực tiếp bằng Rust handler:
  - Query danh sách các `tests` có `status = 'published'` (lấy `slug`, `updated_at`), cộng thêm các trang tĩnh và 7 trang `/luyen-tap/part-{1..7}`.
  - Trả về header `Content-Type: application/xml; charset=utf-8` và `Cache-Control: public, max-age=3600`.
  - **Cache invalidation:** Lưu XML vào cache (in-memory hoặc file/Redis), tự động xóa cache ngay khi Admin bấm **Publish** hoặc **Archive** một đề thi.
  - Nếu sau này vượt quá 50.000 URL (khi mở rộng thêm blog/từ vựng), tách sang Sitemap Index (`sitemap-tests.xml`, `sitemap-pages.xml`).

---

## 5. CORE WEB VITALS & TỐI ƯU TỐC ĐỘ TẢI TRANG

Mục tiêu đo bằng PageSpeed Insights (Mobile): **LCP < 2.0s · INP < 200ms · CLS < 0.05**.

1. **Tách hoàn toàn bundle phòng thi khỏi trang Public:**
   - Trang `/de-thi-toeic/{slug}` không import AudioPlayer, Chart library hay dữ liệu 200 câu hỏi. Chỉ load phần giới thiệu đề + form chọn chế độ thi.
2. **Tối ưu hình ảnh & Font chữ:**
   - Mọi thumbnail và ảnh Part 1 chuyển sang **WebP** (có khai báo rõ `width` và `height` trên thẻ `<img>` để CLS = 0).
   - Ảnh nằm ngoài khung hình đầu tiên dùng `loading="lazy" decoding="async"`; ảnh hero/thumbnail chính dùng `fetchpriority="high"`.
   - Font tiếng Việt (VD: `Inter` hoặc `Be Vietnam Pro`) self-host subset `vietnamese + latin` dạng `woff2` kèm `font-display: swap`.
3. **Không preload file Audio 45 phút trên trang giới thiệu đề:**
   - Tuyệt đối không chèn `<audio preload="auto">` ở trang `/de-thi-toeic/{slug}`. Chỉ khởi tạo tải audio (`preload="metadata"` rồi stream range request `206 Partial Content` từ Cloudflare R2) khi người dùng đã vào `/attempts/{id}`.

---

## 6. CHIẾN LƯỢC CHỐNG PHẠT NỘI DUNG AI (SCALED CONTENT ABUSE)

Vì toàn bộ đề thi được AI sinh ra 100%, đây là điểm cực kỳ quan trọng để website lên top bền vững và không bị Google hạ thứ hạng:

1. **Tuyệt đối không xuất bản hàng loạt trăm đề giống hệt nhau trong 1 ngày:**
   - Publish đều đặn (VD: 2–3 bộ đề/tuần) sau khi đã qua vòng **AI Critic** và **Human Review**.
2. **Mỗi trang `/de-thi-toeic/{slug}` phải có nội dung độc nhất (Unique Value):**
   - Không dùng chung 1 đoạn mô tả rập khuôn chỉ thay số `Test 01`, `Test 02`.
   - Trên trang giới thiệu đề, hiển thị dữ liệu thực rút trích từ chính đề đó:
     - **Chủ đề nổi bật của đề** (`tests.summary`): bối cảnh công sở, chủ đề đọc hiểu Part 7.
     - **Phân bổ dạng câu hỏi (`skill_tags`)** rút tự động từ 200 câu trong DB (VD: 8 câu giới từ, 6 câu từ loại, 3 bài hội thoại có biểu đồ...).
     - **Danh sách 10–15 từ vựng trọng tâm** xuất hiện trong đề kèm phiên âm & nghĩa tiếng Việt.
     - **Thống kê thực tế từ người dùng:** số lượt làm bài (`attempt_count`), điểm trung bình, tỷ lệ đúng từng Part của cộng đồng.
3. **Trang SEO vệ tinh chất lượng cao (Hub & Spoke):**
   - Xây dựng 7 trang `/luyen-tap/part-1` đến `/luyen-tap/part-7` có hướng dẫn chiến thuật làm bài thực tế + nút bấm vào luyện ngay từng Part từ kho đề AI.
   - Tạo trang công cụ **Quy đổi điểm TOEIC online** (`/huong-dan/cach-tinh-diem-toeic`) dùng chính bảng quy đổi ở Mục 5 để kéo traffic tự nhiên có nhu cầu thi thử cực cao.
