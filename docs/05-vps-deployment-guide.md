# Hướng Dẫn & Những Điểm Chú Ý Khi Deploy Lexis TOEIC Lên VPS

Tài liệu này tổng hợp đầy đủ các lưu ý kỹ thuật, bảo mật, tối ưu băng thông và cấu hình mẫu (`systemd` + `Nginx` + `SSL`) để triển khai **Lexis TOEIC** (Laravel Rust + Inertia Vue 3 SSR + MySQL 8 + 10 bộ đề 200 câu) lên VPS Ubuntu 24.04 LTS.

---

## 1. Cấu hình VPS đề xuất & Lưu ý quan trọng trước khi bắt đầu

- **Cấu hình khuyên dùng**: **2 vCPU / 4 GB RAM / 30–40 GB SSD** (Ubuntu 24.04 LTS).
  - Khi chạy thực tế, app Rust rất nhẹ (~30–80 MB RAM), Inertia SSR (~80–120 MB RAM), MySQL (~300–500 MB RAM).
  - **Cảnh báo RAM khi build Rust**: `cargo build --release` tiêu tốn khoảng **3.5–4 GB RAM**. Nếu VPS chỉ có **2 GB RAM**, bắt buộc tạo thêm 4 GB Swap trước khi biên dịch để tránh bị OOM Kill:
    ```bash
    sudo fallocate -l 4G /swapfile
    sudo chmod 600 /swapfile
    sudo mkswap /swapfile
    sudo swapon /swapfile
    echo '/swapfile none swap sw 0 0' | sudo tee -a /etc/fstab
    ```
- **Những thứ KHÔNG up từ local lên VPS**: `target/` (~2.9 GB), `node_modules/` (~288 MB), `storage/app/audio_build/` (~123 MB), `.env` local.
- **Thư mục `public/audio/` (~391 MB / 590 file MP3)** đã được loại khỏi Git để repo gọn nhẹ — bạn sẽ đồng bộ riêng bằng `rsync` (hoặc chuyển lên Cloudflare R2 sau này).

---

## 2. Cài đặt môi trường nền trên VPS (Ubuntu 24.04)

```bash
sudo apt update && sudo apt upgrade -y
sudo apt install -y build-essential pkg-config libssl-dev git curl rsync nginx certbot python3-certbot-nginx mysql-server ufw

# Cài Node.js 22 LTS (cho Inertia SSR & Vite build)
curl -fsSL https://deb.nodesource.com/setup_22.x | sudo -E bash -
sudo apt install -y nodejs

# Cài Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
```

### Bật tường lửa UFW & khóa cổng MySQL nội bộ
```bash
sudo ufw allow OpenSSH
sudo ufw allow 'Nginx Full'
sudo ufw enable
```
> Đảm bảo MySQL chỉ nghe tại `127.0.0.1` trong `/etc/mysql/mysql.conf.d/mysqld.cnf` (`bind-address = 127.0.0.1`), **tuyệt đối không mở cổng `3306` ra ngoài internet**.

---

## 3. Tạo Database, Clone Code & Đồng Bộ Audio

### 3.1. Tạo user MySQL riêng (KHÔNG dùng root / mật khẩu yếu)
```bash
sudo mysql -e "
CREATE DATABASE IF NOT EXISTS toeic_testing CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci;
CREATE USER 'lexis_app'@'127.0.0.1' IDENTIFIED BY 'THAY_BANG_MAT_KHAU_MANH_32_KY_TU';
GRANT ALL PRIVILEGES ON toeic_testing.* TO 'lexis_app'@'127.0.0.1';
FLUSH PRIVILEGES;
"
```

### 3.2. Clone mã nguồn & nạp sẵn 10 bộ đề (2.000 câu)
```bash
sudo mkdir -p /var/www/lexis-toeic
sudo chown -R $USER:$USER /var/www/lexis-toeic
git clone https://github.com/thanhkien2001/toeic-testing.git /var/www/lexis-toeic
cd /var/www/lexis-toeic

# Nạp schema + 10 đề chuẩn 200 câu (dump sạch, không chứa user/session local)
mysql -u lexis_app -p toeic_testing < database/dumps/toeic_testing_clean.sql

# Xác nhận đã nạp đủ 10 đề / 2.000 câu
mysql -u lexis_app -p toeic_testing -e "SELECT COUNT(*) AS tests FROM tests; SELECT COUNT(*) AS questions FROM questions;"
```

### 3.3. Đồng bộ thư mục audio từ máy local lên VPS
Chạy lệnh sau **từ máy local (WSL)** của bạn:
```bash
rsync -avz --progress /var/www/toeic-testing/public/audio/ <user>@<vps-ip>:/var/www/lexis-toeic/public/audio/
```
*(Hoặc nếu muốn tạo lại audio trực tiếp trên VPS không cần rsync, cài `edge-tts imageio-ffmpeg mutagen` rồi chạy `python3 scripts/generate_toeic_audio.py --all`.)*

---

## 4. Cấu hình `.env` chuẩn Production & Bảo mật bắt buộc

Tạo `/var/www/lexis-toeic/.env` trên VPS và **kiểm tra kỹ 6 mục bảo mật sau**:

```ini
APP_NAME="Lexis TOEIC"
APP_ENV=production
APP_DEBUG=false
APP_KEY=base64:TAO_KEY_MOI_32_BYTES_O_DAY
APP_URL=https://ten-mien-cua-ban.com
APP_LOCALE=vi
APP_FALLBACK_LOCALE=en

LOG_CHANNEL=stderr
LOG_LEVEL=info

DB_CONNECTION=mysql
DATABASE_URL=mysql://lexis_app:THAY_BANG_MAT_KHAU_MANH@127.0.0.1:3306/toeic_testing

SESSION_DRIVER=database
SESSION_LIFETIME=120
SESSION_ENCRYPT=true

CACHE_STORE=database
QUEUE_CONNECTION=database

INERTIA_SSR=true
```

> **Checklist bảo mật bắt buộc:**
> 1. **`APP_DEBUG=false`** — tuyệt đối không để `true` trên production để tránh lộ stack trace.
> 2. **`APP_URL=https://ten-mien-cua-ban.com`** (không có dấu `/` ở cuối) — quyết định đúng URL trong `canonical`, `og:image`, `/robots.txt` và `/sitemap.xml`.
> 3. **Sinh `APP_KEY` mới**: `echo "base64:$(openssl rand -base64 32)"` (không dùng lại key local).
> 4. **Quyền thư mục**: `chmod 600 .env` và đảm bảo user chạy service có quyền ghi vào `storage/`.
> 5. **Tài khoản Admin**: Sau khi mở web, tự đăng ký tài khoản thật trên `/register` rồi chạy 1 lệnh nâng quyền:
>    ```bash
>    mysql -u lexis_app -p toeic_testing -e "UPDATE users SET role = 'admin' WHERE email = 'email-cua-ban@domain.com';"
>    ```
> 6. **Xác nhận không có tệp tĩnh `public/robots.txt`** (`ls public/robots.txt` phải báo không tồn tại) để Nginx chuyển `/robots.txt` vào route động của Rust.

---

## 5. Build Frontend (Client + SSR) & Binary Rust Release

```bash
cd /var/www/lexis-toeic

# Build tài nguyên tĩnh + bundle Inertia Vue 3 SSR
npm ci
npm run build:ssr

# Biên dịch bản release tối ưu hiệu năng (nhanh hơn debug rất nhiều)
cargo build --release
```

---

## 6. Cấu hình `systemd` chạy nền ổn định (2 Services)

### 6.1. Service Inertia SSR — `/etc/systemd/system/lexis-ssr.service`
```ini
[Unit]
Description=Lexis TOEIC Inertia Vue 3 SSR Server
After=network.target

[Service]
Type=simple
User=www-data
WorkingDirectory=/var/www/lexis-toeic
ExecStart=/usr/bin/node /var/www/lexis-toeic/bootstrap/ssr/app.js
Restart=always
RestartSec=3
Environment=NODE_ENV=production

[Install]
WantedBy=multi-user.target
```

### 6.2. Service Laravel Rust Web — `/etc/systemd/system/lexis-web.service`
```ini
[Unit]
Description=Lexis TOEIC Laravel Rust Web Server
After=network.target mysql.service lexis-ssr.service
Wants=lexis-ssr.service

[Service]
Type=simple
User=www-data
WorkingDirectory=/var/www/lexis-toeic
ExecStart=/var/www/lexis-toeic/target/release/toeic-testing serve --host 127.0.0.1 --port 8000
Restart=always
RestartSec=3
Environment=INERTIA_SSR=true

[Install]
WantedBy=multi-user.target
```

### 6.3. Phân quyền & kích hoạt service
```bash
sudo chown -R www-data:www-data /var/www/lexis-toeic
sudo systemctl daemon-reload
sudo systemctl enable --now lexis-ssr lexis-web
sudo systemctl status lexis-ssr lexis-web --no-pager
```

---

## 7. Cấu hình Nginx Reverse Proxy + Static/Audio Caching + SSL

Tạo `/etc/nginx/sites-available/lexis-toeic` *(thay `ten-mien-cua-ban.com` bằng domain thật)*:

```nginx
server {
    listen 80;
    server_name ten-mien-cua-ban.com www.ten-mien-cua-ban.com;

    root /var/www/lexis-toeic/public;
    client_max_body_size 25M;

    # Nén text/HTML/JS/CSS (KHÔNG nén MP3/JPG)
    gzip on;
    gzip_types text/plain text/css application/json application/javascript application/xml image/svg+xml;
    gzip_min_length 1024;

    # Serve trực tiếp file nghe MP3 (hỗ trợ tua 206 Partial Content + cache dài hạn)
    location ^~ /audio/ {
        alias /var/www/lexis-toeic/public/audio/;
        add_header Accept-Ranges bytes;
        add_header Cache-Control "public, max-age=31536000, immutable";
        gzip off;
        access_log off;
    }

    # Serve trực tiếp ảnh Part 1, ảnh OG/Brand và asset build Vite
    location ^~ /images/ {
        add_header Cache-Control "public, max-age=31536000, immutable";
        access_log off;
    }

    location ^~ /brand/ {
        add_header Cache-Control "public, max-age=604800";
        access_log off;
    }

    location ^~ /build/ {
        add_header Cache-Control "public, max-age=31536000, immutable";
        access_log off;
    }

    location = /favicon.svg {
        add_header Cache-Control "public, max-age=604800";
        access_log off;
    }

    # Chuyển toàn bộ route ứng dụng (gồm cả /robots.txt và /sitemap.xml) về Laravel Rust
    location / {
        proxy_pass http://127.0.0.1:8000;
        proxy_http_version 1.1;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_read_timeout 60s;
    }
}
```

### Bật site & cài SSL HTTPS miễn phí (tự gia hạn)
```bash
sudo ln -s /etc/nginx/sites-available/lexis-toeic /etc/nginx/sites-enabled/
sudo rm -f /etc/nginx/sites-enabled/default
sudo nginx -t && sudo systemctl reload nginx

# Cấp chứng chỉ SSL Let's Encrypt
sudo certbot --nginx -d ten-mien-cua-ban.com -d www.ten-mien-cua-ban.com
```

---

## 8. Lưu ý về Băng Thông Audio & Khi Traffic Tăng Mạnh

- Mỗi bản `full.mp3` dài ~42–46 phút nặng khoảng **19–21 MB** (`10 đề ≈ 391 MB`).
- Giai đoạn mới ra mắt (**100–500 lượt thi/ngày**): Nginx serve trực tiếp từ VPS hoàn toàn thoải mái (~2–10 GB băng thông/ngày, nằm gọn trong gói VPS 1–2 TB/tháng).
- Khi traffic vượt **1.000+ lượt Full Test/ngày**: nên đẩy thư mục `public/audio/` lên **Cloudflare R2** (miễn phí 10 GB lưu trữ & **0 đồng phí băng thông egress**) rồi gắn custom domain (VD `https://media.ten-mien-cua-ban.com/audio/...`) và cập nhật cột `full_audio_url` / `audio_url` trong MySQL.

---

## 9. Backup MySQL tự động & Kiểm tra sau khi Go-Live

### 9.1. Cron backup MySQL hằng ngày lúc 03:00 sáng (giữ 7 ngày gần nhất)
```bash
sudo mkdir -p /var/backups/lexis-toeic
sudo crontab -e
# Thêm dòng sau:
0 3 * * * mysqldump -u lexis_app -p'MAT_KHAU' --single-transaction toeic_testing | gzip > /var/backups/lexis-toeic/db_$(date +\%F).sql.gz && find /var/backups/lexis-toeic -name 'db_*.sql.gz' -mtime +7 -delete
```

### 9.2. Checklist nghiệm thu ngay sau khi bật HTTPS
```bash
DOMAIN="https://ten-mien-cua-ban.com"

# 1. Trang chủ, Kho đề, Robots, Sitemap, OG image
curl -sI "$DOMAIN/" | head -n 5
curl -s "$DOMAIN/robots.txt"
curl -s "$DOMAIN/sitemap.xml" | grep -c '<url>'   # Phải ra 20
curl -sI "$DOMAIN/brand/og-default.png" | head -n 3

# 2. Kiểm tra audio tua được (bắt buộc trả 206 Partial Content)
curl -sI -r 0-1023 "$DOMAIN/audio/test-10/full.mp3" | head -n 6

# 3. Kiểm tra trang lỗi 404 & chống crawl trang lọc
curl -s "$DOMAIN/de-thi-toeic?difficulty=hard" | grep -o 'noindex, follow'
curl -sI "$DOMAIN/khong-ton-tai-404" | head -n 1   # Phải ra 404
```

### 9.3. Checklist SEO Ngày 1 sau khi lên sóng
1. Vào **Google Search Console** → xác minh tên miền → submit `https://ten-mien-cua-ban.com/sitemap.xml` → bấm *Yêu cầu lập chỉ mục* cho `/`, `/de-thi-toeic`, `/huong-dan/cach-tinh-diem-toeic`, `/luyen-tap/part-5` và Đề 01.
2. Dán link trang chủ vào **Facebook Sharing Debugger** (`developers.facebook.com/tools/debug/`) để xác nhận ảnh `og-default.png` (1200×630) hiển thị sắc nét khi chia sẻ.
3. Thử đăng ký 1 tài khoản thật, làm thử 1 bài Practice Mode, kiểm tra nghe audio + nộp bài + nhận điểm + nâng quyền admin.

---

## 10. Quy trình cập nhật code mỗi lần push mới

```bash
cd /var/www/lexis-toeic
git pull origin master
npm ci && npm run build:ssr
cargo build --release
sudo systemctl restart lexis-ssr lexis-web
```
*(Nếu có thêm đề thi JSON mới trong `database/data/`, chạy thêm `./target/release/toeic-testing toeic:seed` và rsync thư mục `public/audio/test-XX/` mới lên VPS.)*
