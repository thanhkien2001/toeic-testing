# Tài Liệu Kỹ Thuật Vận Hành & Tự Động Hóa Trên VPS — Lexis TOEIC

> **Mục đích**: Tài liệu chuẩn hóa (SOP / Runbook) đặt trực tiếp trên VPS `/var/www/lexistoeic` để **AI Agent vận hành trên VPS**, kỹ sư DevOps hoặc hệ thống **Cron / Script tự động** có thể đọc và thực thi công việc tự động một cách an toàn, nhất quán, không làm gián đoạn website `https://lexistoeic.com`.

---

## 1. Thông Số Hệ Thống Production (Ground Truth)

Mọi script và AI Agent chạy trên VPS phải tuân theo đúng các thông số sau (kiểm tra lại từ `/var/www/lexistoeic/.env` trước khi chạy SQL):

| Thành phần | Giá trị chuẩn trên VPS |
| --- | --- |
| **Domain chính** | `https://lexistoeic.com` |
| **Thư mục mã nguồn** | `/var/www/lexistoeic` |
| **Git remote / branch** | `origin` / `master` (`https://github.com/thanhkien2001/toeic-testing.git`) |
| **Binary Rust Production** | `/var/www/lexistoeic/target/release/toeic-testing` |
| **SSR Bundle** | `/var/www/lexistoeic/bootstrap/ssr/app.js` (cổng nội bộ `127.0.0.1:13714`) |
| **Web Server App** | `lexis-web.service` (cổng nội bộ `127.0.0.1:8000`, `INERTIA_SSR=true`) |
| **SSR Daemon** | `lexis-ssr.service` (`node bootstrap/ssr/app.js`) |
| **Reverse Proxy & SSL** | `nginx.service` + Certbot Let's Encrypt |
| **Database** | MySQL 8 (`127.0.0.1:3306`, đọc chính xác `DATABASE_URL` trong `.env`) |
| **Thư mục Audio (ngoài Git)** | `/var/www/lexistoeic/public/audio/` (~391 MB, 590 file MP3 — phục vụ trực tiếp qua Nginx `Accept-Ranges: bytes`) |
| **Thư mục Ảnh Part 1** | `/var/www/lexistoeic/public/images/part1/` (60 ảnh JPG cho Test 01–10) |
| **Thư mục Backup đề xuất** | `/var/backups/lexistoeic/` |

### Quy tắc an toàn tuyệt đối (NEVER-DO Rules cho Agent & Script)
1. **KHÔNG BAO GIỜ** chạy `migrate:fresh`, `DROP DATABASE`, `TRUNCATE users`, `TRUNCATE user_attempts`, hoặc nạp đè `database/dumps/toeic_testing_clean.sql` lên database production đang có người dùng thật.
2. **KHÔNG BAO GIỜ** xóa, ghi đè hàng loạt hoặc `git clean -fdx` làm mất `.env` hay thư mục `public/audio/`.
3. **KHÔNG BAO GIỜ** commit `.env`, dump có bảng `users`/`sessions`, hoặc lộ mật khẩu/API key lên Git.
4. **KHÔNG BAO GIỜ** đổi `question_number` hoặc `part` của câu hỏi thuộc đề thi đã xuất bản (sẽ lệch kết quả của các lượt thi cũ).
5. **LUÔN LUÔN** chạy `chown -R "$(stat -c '%U:%G' /var/www/lexistoeic)" /var/www/lexistoeic` sau khi build bằng quyền `root`.
6. **LUÔN LUÔN** chạy **Cổng kiểm tra sau tác vụ (Mục 8)** trước khi kết luận hoàn thành.

---

## 2. Quy Trình Tự Động 1: Deploy Code & Rollback An Toàn

### 2.1. Cài đặt script deploy chuẩn `/usr/local/bin/lexis-deploy`
Script này có khóa chống chạy trùng (`flock`), tự backup MySQL trước khi migrate, chỉ build phần có thay đổi, tự sửa quyền sở hữu file, kiểm tra healthcheck sau restart và tự rollback binary nếu dịch vụ lỗi:

```bash
cat <<'EOF' | sudo tee /usr/local/bin/lexis-deploy > /dev/null
#!/usr/bin/env bash
set -euo pipefail

APP_DIR="/var/www/lexistoeic"
BACKUP_DIR="/var/backups/lexistoeic"
LOCK_FILE="/var/lock/lexis-deploy.lock"
SITE_URL="https://lexistoeic.com"

exec 9>"$LOCK_FILE"
if ! flock -n 9; then
  echo "[ABORT] Một tiến trình lexis-deploy khác đang chạy."
  exit 1
fi

# Nạp Rust toolchain nếu chạy dưới root/cron
if [ -f "$HOME/.cargo/env" ]; then
  source "$HOME/.cargo/env"
fi

git config --global --add safe.directory "$APP_DIR"
mkdir -p "$BACKUP_DIR"
cd "$APP_DIR"

OLD_REV=$(git rev-parse HEAD)
APP_OWNER=$(stat -c '%U:%G' "$APP_DIR")

echo "[1/7] Backup MySQL trước khi deploy..."
DB_URL=$(grep -E '^DATABASE_URL=' .env | cut -d= -f2- | tr -d '"' | tr -d "'")
DB_USER=$(echo "$DB_URL" | sed -E 's|^mysql://([^:]+):.*|\1|')
DB_PASS=$(echo "$DB_URL" | sed -E 's|^mysql://[^:]+:([^@]+)@.*|\1|')
DB_NAME=$(echo "$DB_URL" | sed -E 's|^.*/([^/?]+).*|\1|')
STAMP=$(date +%Y%m%d_%H%M%S)
MYSQL_PWD="$DB_PASS" mysqldump -u "$DB_USER" -h 127.0.0.1 \
  --single-transaction --routines --triggers --set-gtid-purged=OFF \
  "$DB_NAME" | gzip > "$BACKUP_DIR/pre_deploy_${STAMP}.sql.gz"

echo "[2/7] Kéo mã nguồn mới từ origin/master..."
git fetch origin master
git pull --ff-only origin master
NEW_REV=$(git rev-parse HEAD)

if [ "$OLD_REV" = "$NEW_REV" ] && [ "${1:-}" != "--force" ]; then
  echo "[OK] Mã nguồn đã mới nhất ($NEW_REV). Dùng --force để build lại."
  exit 0
fi

CHANGED_FILES=$(git diff --name-only "$OLD_REV" "$NEW_REV" || true)

echo "[3/7] Build Frontend + SSR..."
if echo "$CHANGED_FILES" | grep -qE '^(package(-lock)?\.json|resources/|vite\.config|tsconfig)' || [ "${1:-}" = "--force" ]; then
  if echo "$CHANGED_FILES" | grep -qE '^package(-lock)?\.json$' || [ "${1:-}" = "--force" ]; then
    npm ci
  fi
  npm run build:ssr
else
  echo "  -> Không thay đổi frontend, bỏ qua npm build."
fi

echo "[4/7] Build Backend Rust release..."
if [ -f target/release/toeic-testing ]; then
  cp target/release/toeic-testing target/release/toeic-testing.prev
fi
cargo build --release

echo "[5/7] Chạy migration forward-only & nạp seed idempotent..."
./target/release/toeic-testing migrate
./target/release/toeic-testing toeic:seed

echo "[6/7] Khôi phục quyền sở hữu ($APP_OWNER) & khởi động lại services..."
chown -R "$APP_OWNER" "$APP_DIR"
systemctl restart lexis-ssr
sleep 2
systemctl restart lexis-web
sleep 2

echo "[7/7] Kiểm tra healthcheck sau deploy..."
if ! curl -fsS --max-time 10 "http://127.0.0.1:8000/up" > /dev/null; then
  echo "[ERROR] Healthcheck thất bại! Đang rollback binary..."
  if [ -f target/release/toeic-testing.prev ]; then
    mv target/release/toeic-testing.prev target/release/toeic-testing
    chown "$APP_OWNER" target/release/toeic-testing
    systemctl restart lexis-web
  fi
  exit 1
fi

# Xóa cache sitemap để đảm bảo URL mới xuất hiện ngay
MYSQL_PWD="$DB_PASS" mysql -u "$DB_USER" -h 127.0.0.1 "$DB_NAME" \
  -e "DELETE FROM cache WHERE \`key\` LIKE '%sitemap%';" || true

echo "[PASS] Deploy thành công: $OLD_REV -> $NEW_REV"
curl -sI "$SITE_URL/" | head -n 3
echo "Sitemap URLs: $(curl -fsS "$SITE_URL/sitemap.xml" | grep -c '<url>')"
EOF
sudo chmod +x /usr/local/bin/lexis-deploy
```

### 2.2. Cách chạy
- Deploy bình thường: `sudo lexis-deploy`
- Ép build lại toàn bộ (khi vừa sửa `.env` hoặc rebuild sạch): `sudo lexis-deploy --force`

---

## 3. Quy Trình Tự Động 2: Xuất Bản Bài Viết Cẩm Nang SEO (`/cam-nang`)

Hệ thống đã có sẵn bảng `posts`, bộ render Markdown + tự sinh Mục lục (`TOC`) + chống XSS ([article_renderer.rs](../src/support/article_renderer.rs)), JSON-LD `Article` + `BreadcrumbList`, và tự động đồng bộ vào `/sitemap.xml`.

### 3.1. Chuẩn nội dung SEO bắt buộc (Content Quality Contract)
Khi AI Agent trên VPS tự viết và xuất bản bài SEO định kỳ (**khuyến nghị 2–3 bài/tuần**, không spam hàng loạt):
1. **Độ dài**: 1.200 – 1.800 từ tiếng Việt tự nhiên, thực chiến, có ít nhất 1 bảng so sánh (`| ... |`) hoặc ví dụ câu hỏi TOEIC thực tế kèm phân tích.
2. **Cấu trúc Heading**:
   - Không dùng `# H1` trong `body` (vì `title` đã là `<h1>`).
   - Dùng `##` (3–5 mục chính) và `###` (mục phụ) — hệ thống tự tạo neo `#id` và **Mục lục bài viết** bên phải.
   - Dùng `> ...` cho khung Mẹo/Lưu ý nổi bật.
3. **Internal Link & CTA bắt buộc**:
   - Trong `body` phải có tối thiểu **2 liên kết nội bộ** dẫn về `/de-thi-toeic`, `/luyen-tap/part-1`..`part-7`, hoặc `/huong-dan/cach-tinh-diem-toeic`.
   - Cột `cta_label` và `cta_url` bắt buộc điền phù hợp với chủ đề bài viết.
4. **Chuẩn thẻ Meta & Slug**:
   - `slug`: chỉ gồm `a-z`, `0-9`, dấu `-`, không dấu tiếng Việt, **không trùng** bài đã có.
   - `meta_title`: 45–60 ký tự, chứa từ khóa chính ở đầu.
   - `meta_description`: 125–158 ký tự, rõ lợi ích & có lời kêu gọi hành động.
   - `category`: chỉ được dùng 1 trong 4 giá trị hợp lệ:
     - `meo-thi` (*Mẹo làm từng Part*)
     - `lo-trinh` (*Lộ trình tự học*)
     - `thang-diem` (*Thang điểm & Cấu trúc*)
     - `tu-vung-ngu-phap` (*Từ vựng & Ngữ pháp*)
   - `status`: `published` (hiển thị công khai & vào `sitemap.xml`) hoặc `draft` (chờ người dùng duyệt trong `/admin/posts`).

### 3.2. Cách xuất bản bài viết an toàn trực tiếp trên VPS (Cho Agent/Cron)
Sau khi soạn bài viết ra file JSON/Python, Agent chèn bài vào MySQL bằng **parameterized query** (không nối chuỗi SQL trực tiếp để tránh lỗi dấu nháy), sau đó **bắt buộc xóa cache sitemap**:

```sql
-- 1. Kiểm tra trùng slug trước khi chèn
SELECT id, slug FROM posts WHERE slug = 'slug-bai-viet-moi';

-- 2. Sau khi INSERT thành công bài status = 'published', xóa cache sitemap:
DELETE FROM cache WHERE `key` LIKE '%sitemap%';
```

**Kiểm tra ngay sau khi xuất bản**:
```bash
SLUG="slug-bai-viet-moi"
curl -fsS -o /dev/null -w "HTTP %{http_code}\n" "https://lexistoeic.com/cam-nang/${SLUG}"
curl -fsS "https://lexistoeic.com/cam-nang/${SLUG}" | grep -o '"@type":"Article"'
curl -fsS "https://lexistoeic.com/sitemap.xml" | grep "/cam-nang/${SLUG}"
```

### 3.3. Danh sách 12 chủ đề SEO ưu tiên (Hàng đợi tự động cho 4–6 tuần đầu)
Agent kiểm tra `SELECT slug FROM posts;` để chọn chủ đề tiếp theo chưa tồn tại:

| # | Từ khóa mục tiêu | Category | CTA đích |
| --- | --- | --- | --- |
| 1 | Mẹo nghe TOEIC Part 2 tránh bẫy đồng âm và câu trả lời gián tiếp | `meo-thi` | `/luyen-tap/part-2` |
| 2 | Cách nghe TOEIC Part 1 mô tả tranh: 40 động từ hành động hay ra nhất | `meo-thi` | `/luyen-tap/part-1` |
| 3 | Chiến thuật đọc nhanh Part 7 TOEIC không bị thiếu giờ ở đoạn kép & đoạn ba | `meo-thi` | `/luyen-tap/part-7` |
| 4 | Mẹo làm Part 6 TOEIC: Cách chọn câu điền hoàn chỉnh chính xác 90% | `meo-thi` | `/luyen-tap/part-6` |
| 5 | Kinh nghiệm thi TOEIC trên máy tính tại IIG 2026 từ A đến Z | `thang-diem` | `/de-thi-toeic` |
| 6 | Cấu trúc đề thi TOEIC 2026 mới nhất: Số câu, thời gian và tỷ trọng từng Part | `thang-diem` | `/de-thi-toeic` |
| 7 | Cách nghe Part 3 & Part 4 TOEIC: Kỹ thuật đọc trước câu hỏi trong 8 giây | `meo-thi` | `/luyen-tap/part-3` |
| 8 | 100 cặp từ dễ nhầm lẫn (Confusing Words) hay bẫy trong TOEIC Part 5 | `tu-vung-ngu-phap` | `/luyen-tap/part-5` |
| 9 | Lộ trình tự học TOEIC từ 500 lên 750+ trong 6 tuần cho người đi làm | `lo-trinh` | `/de-thi-toeic` |
| 10 | Tổng hợp giới từ và cụm động từ thương mại xuất hiện nhiều nhất trong TOEIC | `tu-vung-ngu-phap` | `/luyen-tap/part-5` |
| 11 | Phân biệt 4 giọng Anh – Mỹ – Úc – Canada trong bài thi TOEIC Listening | `meo-thi` | `/luyen-tap/part-4` |
| 12 | Cách chữa đề TOEIC sau khi làm Full Test để tăng 100 điểm sau 5 đề | `lo-trinh` | `/de-thi-toeic` |

---

## 4. Quy Trình Tự Động 3: Rà Soát & Xử Lý Báo Lỗi Câu Hỏi (`question_reports`)

Khi người dùng bấm **"Báo lỗi"** trên trang kết quả `/ket-qua/{id}`, bản ghi được lưu vào bảng `question_reports` với `status = 'open'`.

### 4.1. Truy vấn các báo lỗi đang chờ xử lý
```sql
SELECT
    r.id AS report_id,
    t.slug AS test_slug,
    q.id AS question_id,
    q.part,
    q.question_number,
    r.reason,
    r.message,
    q.content,
    q.options,
    q.correct_option,
    q.transcript,
    q.explanation,
    r.created_at
FROM question_reports r
JOIN tests t ON t.id = r.test_id
JOIN questions q ON q.id = r.question_id
WHERE r.status = 'open'
ORDER BY r.created_at ASC;
```

### 4.2. Ma trận phân quyền tự xử lý cho AI Agent trên VPS
- **Được phép tự sửa ngay & chốt `resolved`**:
  - `reason = 'typo'` (lỗi chính tả tiếng Việt/Anh rõ ràng trong đề hoặc lời giải).
  - `reason = 'explanation'` (lời giải thiếu ví dụ hoặc chưa phân tích rõ phương án nhiễu).
  - Sau khi sửa `questions`, cập nhật `question_reports` với `status = 'resolved'` và ghi rõ `admin_note` (ví dụ: `"Đã chuẩn hóa chính tả và bổ sung giải thích phương án nhiễu."`).
- **Phải đối chiếu chéo chặt chẽ (hoặc chỉ ghi chú đề xuất để Admin duyệt)**:
  - `reason = 'wrong_answer'`: Phải kiểm chứng đầy đủ `content`, `options`, `question_groups.passages` (Part 6–7) hoặc `transcript` (Part 1–4). Chỉ sửa `correct_option` khi chắc chắn 100% đáp án cũ sai ngữ pháp/dữ kiện; nếu còn mơ hồ, giữ `status = 'open'` và ghi phân tích vào `admin_note` để chủ web quyết định trong `/admin/reports`.
  - `reason = 'audio_issue'`: Kiểm tra trực tiếp file MP3 thực tế trong `/var/www/lexistoeic/public/audio/` xem file có tồn tại, kích thước > 5 KB và khớp `audio_url` hay không. Nếu cần render lại MP3, chạy `scripts/generate_toeic_audio.py` cho riêng test/câu đó.

---

## 5. Quy Trình Tự Động 4: Thêm Bộ Đề Thi Mới (Test 11+)

Mọi bộ đề mới phải tuân thủ **100% quy chuẩn ETS 200 câu** như Test 01–10:
1. Tạo file JSON mới tại `database/data/toeic_2026_full_test_XX.json` (đủ 200 câu: Part 1 = 6, Part 2 = 25 chỉ gồm A–C, Part 3 = 39, Part 4 = 30, Part 5 = 30, Part 6 = 16, Part 7 = 54).
2. Chuẩn bị 6 ảnh Part 1 tại `public/images/part1/test-XX-q01.jpg`..`q06.jpg` khớp hoàn toàn với transcript Part 1.
3. Tạo audio đa giọng (Anh–Mỹ–Úc–Canada) và ghép `full.mp3`:
   ```bash
   python3 scripts/generate_toeic_audio.py --test XX
   ```
4. **Cổng kiểm định bắt buộc** (phải đạt `[PASS]` với **0 lỗi** trước khi nạp DB):
   ```bash
   python3 scripts/validate_toeic_tests.py --check-audio
   ```
5. Nạp vào DB & làm mới sitemap (idempotent, không đụng các đề cũ):
   ```bash
   ./target/release/toeic-testing toeic:seed
   # Xóa cache sitemap để đề mới xuất hiện ngay trong /sitemap.xml
   ```
6. Xác nhận live HTTP `200` trên `/de-thi-toeic/<slug>` và HTTP `206` trên `/audio/test-XX/full.mp3`.

---

## 6. Quy Trình Tự Động 5: Backup, Giám Sát Tự Phục Hồi & Cron Jobs

### 6.1. Script backup MySQL hằng ngày (`/usr/local/bin/lexis-backup`)
Giữ lại 14 ngày gần nhất để không đầy ổ đĩa:

```bash
cat <<'EOF' | sudo tee /usr/local/bin/lexis-backup > /dev/null
#!/usr/bin/env bash
set -euo pipefail

APP_DIR="/var/www/lexistoeic"
BACKUP_DIR="/var/backups/lexistoeic/daily"
mkdir -p "$BACKUP_DIR"

DB_URL=$(grep -E '^DATABASE_URL=' "$APP_DIR/.env" | cut -d= -f2- | tr -d '"' | tr -d "'")
DB_USER=$(echo "$DB_URL" | sed -E 's|^mysql://([^:]+):.*|\1|')
DB_PASS=$(echo "$DB_URL" | sed -E 's|^mysql://[^:]+:([^@]+)@.*|\1|')
DB_NAME=$(echo "$DB_URL" | sed -E 's|^.*/([^/?]+).*|\1|')

STAMP=$(date +%Y%m%d_%H%M%S)
OUT_FILE="$BACKUP_DIR/${DB_NAME}_${STAMP}.sql.gz"

MYSQL_PWD="$DB_PASS" mysqldump -u "$DB_USER" -h 127.0.0.1 \
  --single-transaction --routines --triggers --set-gtid-purged=OFF \
  "$DB_NAME" | gzip > "$OUT_FILE"

# Xóa bản backup cũ hơn 14 ngày
find "$BACKUP_DIR" -name '*.sql.gz' -mtime +14 -delete
echo "[OK] Backup hoàn tất: $OUT_FILE ($(du -h "$OUT_FILE" | cut -f1))"
EOF
sudo chmod +x /usr/local/bin/lexis-backup
```

### 6.2. Script Watchdog tự phục hồi (`/usr/local/bin/lexis-watchdog`)
Chạy mỗi 5 phút: kiểm tra cổng SSR (`13714`), app web (`/up`), ổ đĩa, tự restart khi treo và gửi cảnh báo Telegram (nếu cấu hình `TELEGRAM_BOT_TOKEN` & `TELEGRAM_CHAT_ID`):

```bash
cat <<'EOF' | sudo tee /usr/local/bin/lexis-watchdog > /dev/null
#!/usr/bin/env bash
set -euo pipefail

notify() {
  local msg="$1"
  logger -t lexis-watchdog "$msg"
  if [ -n "${TELEGRAM_BOT_TOKEN:-}" ] && [ -n "${TELEGRAM_CHAT_ID:-}" ]; then
    curl -fsS -X POST "https://api.telegram.org/bot${TELEGRAM_BOT_TOKEN}/sendMessage" \
      -d chat_id="$TELEGRAM_CHAT_ID" \
      --data-urlencode "text=[Lexis TOEIC VPS] $msg" > /dev/null || true
  fi
}

# 1. Kiểm tra SSR daemon (port 13714)
if ! ss -tln | grep -q ':13714 '; then
  notify "Cảnh báo: lexis-ssr (13714) ngừng phản hồi -> đang khởi động lại..."
  systemctl restart lexis-ssr
  sleep 2
fi

# 2. Kiểm tra Web server (http://127.0.0.1:8000/up)
if ! curl -fsS --max-time 8 "http://127.0.0.1:8000/up" > /dev/null; then
  notify "Cảnh báo: lexis-web (8000/up) lỗi -> đang khởi động lại lexis-ssr & lexis-web..."
  systemctl restart lexis-ssr lexis-web
  sleep 3
  if curl -fsS --max-time 8 "http://127.0.0.1:8000/up" > /dev/null; then
    notify "Đã tự phục hồi lexis-web thành công."
  else
    notify "KHẨN CẤP: lexis-web vẫn không phản hồi sau khi restart! Cần kiểm tra journalctl -u lexis-web -n 50."
  fi
fi

# 3. Kiểm tra dung lượng ổ đĩa (> 85%)
DISK_PCT=$(df / --output=pcent | tail -1 | tr -dc '0-9')
if [ "$DISK_PCT" -ge 85 ]; then
  notify "Cảnh báo ổ đĩa gốc đã dùng ${DISK_PCT}%! Kiểm tra /var/backups/lexistoeic và journalctl --vacuum-size=200M."
fi
EOF
sudo chmod +x /usr/local/bin/lexis-watchdog
```

### 6.3. Cấu hình Crontab chuẩn trên VPS (`sudo crontab -e`)
```cron
# Kiểm tra & tự phục hồi dịch vụ mỗi 5 phút
*/5 * * * * /usr/local/bin/lexis-watchdog >> /var/log/lexis-watchdog.log 2>&1

# Backup MySQL hằng ngày lúc 03:00 sáng
0 3 * * * /usr/local/bin/lexis-backup >> /var/log/lexis-backup.log 2>&1

# Dọn log systemd cũ vào Chủ nhật hàng tuần (giữ tối đa 200 MB)
30 3 * * 0 journalctl --vacuum-size=200M >> /var/log/lexis-backup.log 2>&1
```

---

## 7. Báo Cáo Vận Hành Tự Động (KPI Digest Hằng Ngày / Tuần)

AI Agent hoặc cron báo cáo có thể chạy nhanh khối SQL này để gửi báo cáo tóm tắt tình hình hoạt động của `lexistoeic.com`:

```sql
SELECT
  (SELECT COUNT(*) FROM users) AS total_users,
  (SELECT COUNT(*) FROM users WHERE created_at >= NOW() - INTERVAL 7 DAY) AS new_users_7d,
  (SELECT COUNT(*) FROM tests WHERE status = 'published') AS published_tests,
  (SELECT COUNT(*) FROM posts WHERE status = 'published') AS published_seo_posts,
  (SELECT COUNT(*) FROM user_attempts) AS total_attempts,
  (SELECT COUNT(*) FROM user_attempts WHERE started_at >= NOW() - INTERVAL 7 DAY) AS attempts_7d,
  (SELECT COUNT(*) FROM user_attempts WHERE status = 'completed') AS completed_attempts,
  (SELECT ROUND(AVG(total_score)) FROM user_attempts WHERE status = 'completed' AND mode = 'full' AND total_score IS NOT NULL) AS avg_full_score,
  (SELECT COUNT(*) FROM question_reports WHERE status = 'open') AS open_reports;
```

**Top 5 bài viết Cẩm nang SEO được đọc nhiều nhất**:
```sql
SELECT title, slug, view_count, published_at
FROM posts
WHERE status = 'published'
ORDER BY view_count DESC
LIMIT 5;
```

---

## 8. Cổng Xác Minh Bắt Buộc Sau Mọi Tác Vụ Tự Động (Verification Gate)

Trước khi AI Agent trên VPS báo cáo đã hoàn thành bất kỳ tác vụ nào (deploy, thêm bài SEO, sửa câu hỏi, bảo trì), **bắt buộc chạy và đạt 100% các lệnh kiểm tra sau**:

```bash
set -e
# 1. Dịch vụ đều đang active
systemctl is-active --quiet lexis-ssr lexis-web nginx mysql

# 2. Các trang public SEO trả HTTP 200 & có nội dung SSR thật
for path in "/" "/de-thi-toeic" "/cam-nang" "/huong-dan/cach-tinh-diem-toeic" "/robots.txt" "/sitemap.xml"; do
  code=$(curl -s -o /dev/null -w "%{http_code}" "https://lexistoeic.com${path}")
  echo "${path} -> HTTP ${code}"
  test "$code" -eq 200
done

# 3. Audio hỗ trợ tua nhanh (HTTP 206 Partial Content)
audio_code=$(curl -s -r 0-1023 -o /dev/null -w "%{http_code}" "https://lexistoeic.com/audio/test-01/full.mp3")
echo "Audio range -> HTTP ${audio_code}"
test "$audio_code" -eq 206

# 4. Sitemap hợp lệ và có đầy đủ URL đề thi + cẩm nang
url_count=$(curl -fsS "https://lexistoeic.com/sitemap.xml" | grep -c '<url>')
echo "Sitemap URLs: ${url_count}"
test "$url_count" -ge 20

# 5. Không có lỗi nghiêm trọng mới trong 2 phút gần nhất
journalctl -u lexis-web --since "2 minutes ago" -p err --no-pager
```

---

## 9. Ghi Chú Cấu Hình SEO Analytics Trong `.env` Production

Chỉ cần điền mã đo lường vào `/var/www/lexistoeic/.env` và chạy `systemctl restart lexis-web` — hệ thống tự động chèn thẻ xác minh vào `<head>` SSR và tự gửi sự kiện `page_view` trên mọi lần chuyển trang SPA:

```ini
GA4_MEASUREMENT_ID=G-XXXXXXXXXX
GOOGLE_SITE_VERIFICATION=ma_xac_minh_google_search_console
BING_SITE_VERIFICATION=ma_xac_minh_bing_neu_dung
CLARITY_PROJECT_ID=ma_microsoft_clarity_neu_dung
```

Xác nhận nhanh sau khi gắn:
```bash
curl -fsS https://lexistoeic.com/ | grep -E "google-site-verification|googletagmanager|clarity"
```
