use laravel::model::create;

use crate::models::{Post, PostStatus, User};
use crate::support::article_renderer::estimate_reading_minutes;

struct SeedArticle {
    slug: &'static str,
    title: &'static str,
    category: &'static str,
    excerpt: &'static str,
    meta_title: &'static str,
    meta_description: &'static str,
    cta_label: &'static str,
    cta_url: &'static str,
    body: &'static str,
}

const SEED_ARTICLES: &[SeedArticle] = &[
    SeedArticle {
        slug: "thang-diem-toeic-450-550-650-750-can-dung-bao-nhieu-cau",
        title: "Thang điểm TOEIC 450, 550, 650, 750 cần đúng bao nhiêu câu? (Cập nhật 2026)",
        category: "thang-diem",
        excerpt: "Giải mã đường cong quy đổi điểm TOEIC Listening & Reading chuẩn ETS và gợi ý phân bổ số câu đúng tối ưu cho từng mục tiêu 450, 550, 650, 750+.",
        meta_title: "TOEIC 450, 550, 650, 750 cần đúng bao nhiêu câu? Bảng chuẩn 2026",
        meta_description: "Tra cứu chính xác số câu cần làm đúng ở Listening và Reading để đạt mốc 450, 550, 650, 750+ TOEIC kèm chiến lược phân bổ điểm dễ ăn nhất.",
        cta_label: "Mở công cụ tính điểm 10–990 ngay",
        cta_url: "/huong-dan/cach-tinh-diem-toeic",
        body: r#"## Tại sao không thể nhân 5 điểm cho mỗi câu đúng TOEIC?

Rất nhiều thí sinh mới ôn TOEIC thường ước lượng bằng cách lấy tổng số câu đúng nhân với `5`. Cách tính này **sai lệch khá lớn** vì ETS chấm điểm theo đường cong chuẩn hóa (*Scaled Score* từ 5 đến 495 cho mỗi kỹ năng):

- Ở phần **Listening**, đường cong ưu ái hơn: bạn thường chỉ cần đúng khoảng **93–96/100 câu** là đã chạm trần **495 điểm**.
- Ở phần **Reading**, điểm tăng chậm hơn ở đoạn đầu nhưng tăng nhanh ở ngưỡng trên: để đạt 495 điểm Reading, bạn gần như phải đúng **98–100/100 câu**.
- Không có điểm `0` — kể cả bỏ trống toàn bộ, mức sàn vẫn là `5 + 5 = 10` điểm.

## Bảng số câu đúng ước tính theo từng mục tiêu điểm

Bảng dưới đây tổng hợp chiến lược phân bổ **Listening cao hơn Reading** — đây là hướng đi thực tế nhất vì Listening dễ kéo điểm nhanh hơn trong 4–8 tuần ôn luyện:

| Mục tiêu điểm | Listening (câu đúng → điểm) | Reading (câu đúng → điểm) | Tổng câu đúng cần đạt |
| --- | --- | --- | --- |
| **450 TOEIC** | 50 câu (~245đ) | 46 câu (~205đ) | **~96 / 200 câu** |
| **550 TOEIC** | 60 câu (~305đ) | 54 câu (~245đ) | **~114 / 200 câu** |
| **650 TOEIC** | 70 câu (~365đ) | 62 câu (~285đ) | **~132 / 200 câu** |
| **750 TOEIC** | 79 câu (~420đ) | 71 câu (~330đ) | **~150 / 200 câu** |
| **850 TOEIC** | 88 câu (~465đ) | 82 câu (~385đ) | **~170 / 200 câu** |

> Bạn có thể kéo thanh trượt số câu đúng thực tế ở [Bảng quy đổi điểm TOEIC 10–990](/huong-dan/cach-tinh-diem-toeic) để xem điểm từng kỹ năng và mức trình độ CEFR tương ứng ngay lập tức.

## Chiến lược phân bổ số câu đúng theo từng Part

### Mốc 450 – 550 (Chuẩn đầu ra đại học)
- **Part 1 & Part 2**: Đặt mục tiêu ăn chắc **20–24/31 câu** — đây là khu vực điểm rẻ nhất vì câu ngắn, từ vựng lặp lại nhiều.
- **Part 5**: Nắm vững 8 nhóm ngữ pháp cốt lõi (từ loại, chia thì, giới từ, liên từ) để đạt **18–22/30 câu**.
- **Part 3, 4 & Part 7**: Ưu tiên các câu hỏi thông tin trực tiếp ở nửa đầu mỗi Part, không để mất bình tĩnh khi gặp đoạn kép/đoạn ba.

### Mốc 650 – 750+ (Tuyển dụng & doanh nghiệp quốc tế)
- Đẩy **Listening lên 380–430 điểm** bằng cách luyện nghe trước 3 câu hỏi Part 3 & 4 trong 8 giây nghỉ giữa mỗi đoạn.
- Hoàn thành trọn vẹn **Part 5 + Part 6 trong tối đa 18–20 phút** để dành đủ **55 phút cho Part 7** — chìa khóa quyết định vượt mốc 700+.

## Bước tiếp theo nên làm ngay

Đừng đoán trình độ bằng cảm giác. Hãy dành 120 phút làm 1 đề [Full Test chuẩn 200 câu](/de-thi-toeic) — hệ thống sẽ tự động quy đổi điểm 10–990 và chỉ rõ Part nào đang kéo tụt điểm của bạn nhất."#,
    },
    SeedArticle {
        slug: "meo-lam-part-5-toeic-trong-10-phut-tranh-10-bay-ngu-phap",
        title: "Mẹo làm Part 5 TOEIC trong 10 phút: 10 bẫy từ loại, giới từ và chia thì hay gặp",
        category: "meo-thi",
        excerpt: "Quy trình 3 bước quét nhanh câu hỏi Part 5 giúp tiết kiệm 15 phút quý giá cho Part 7, kèm phân tích chi tiết các bẫy ngữ pháp xuất hiện dày đặc trong đề 2026.",
        meta_title: "Mẹo làm Part 5 TOEIC trong 10 phút — Tránh 10 bẫy ngữ pháp ETS",
        meta_description: "Hướng dẫn chiến thuật làm 30 câu Part 5 TOEIC chỉ trong 10 phút với quy trình 3 bước nhìn đáp án và danh sách bẫy từ loại, giới từ, liên từ hay gặp nhất.",
        cta_label: "Luyện ngay 30 câu Part 5 có giải thích",
        cta_url: "/luyen-tap/part-5",
        body: r#"## Nguyên tắc vàng: Nhìn 4 đáp án trước khi đọc câu

Sai lầm lớn nhất của thí sinh ở **Part 5 (30 câu)** là dịch từng chữ từ đầu câu tới cuối câu. Thực tế, khoảng **12–15 câu trong Part 5 là câu ngữ pháp thuần túy** — bạn chỉ mất **10–15 giây/câu** nếu làm đúng quy trình 3 bước sau:

1. **Bước 1 — Phân loại đáp án**: Nếu 4 đáp án cùng gốc từ (ví dụ: *compliment, compliments, complimentary, complimented*), đây là câu **Từ loại / Chia động từ** → không cần dịch cả câu.
2. **Bước 2 — Soi 2 từ trước và 2 từ sau chỗ trống**: Xác định vị trí cần danh từ, tính từ, trạng từ hay động từ chính.
3. **Bước 3 — Chỉ dịch sâu câu Từ vựng & Liên từ**: Dành quỹ thời gian tiết kiệm được cho 10–12 câu kiểm tra nghĩa từ vựng thương mại và cụm từ cố định (*collocations*).

## 5 nhóm bẫy Part 5 xuất hiện gần như mọi đề thi

### 1. Bẫy Tính từ đuôi -ly và Trạng từ không đuôi -ly
Nhiều bạn thấy đuôi `-ly` là mặc định chọn trạng từ. Hãy cảnh giác các **tính từ** quen mặt trong TOEIC: `timely`, `costly`, `friendly`, `likely`, `quarterly`, `annual/annually`.
- Ví dụ: *a **timely** response* (tính từ bổ nghĩa cho danh từ *response*).

### 2. Bẫy Giới từ vs Liên từ cùng nghĩa
ETS cực kỳ thích đặt chung một cặp đồng nghĩa vào 4 phương án để kiểm tra cấu trúc phía sau chỗ trống:

| Nghĩa | Liên từ (+ S + V) | Giới từ (+ Danh từ / V-ing) |
| --- | --- | --- |
| Mặc dù | `although`, `even though`, `though` | `despite`, `in spite of` |
| Bởi vì | `because`, `since`, `now that` | `because of`, `due to`, `owing to` |
| Trong khi | `while`, `whereas` | `during` |

### 3. Bẫy Giới từ chỉ hạn chót `by` và `until`
- `by + mốc thời gian`: hoàn thành **trước hoặc đúng** hạn chót (*submit reports **by** Friday*).
- `until + mốc thời gian`: hành động **kéo dài liên tục** đến thời điểm đó (*the office remains open **until** 6:00 P.M.*).

### 4. Bẫy Danh từ ghép (Compound Nouns)
Thấy danh từ đứng sau chỗ trống chưa chắc cần tính từ! Các cụm danh từ ghép phổ biến trong môi trường văn phòng như `safety inspection`, `customer satisfaction`, `budget approval`, `performance review` dùng **danh từ bổ nghĩa cho danh từ**.

### 5. Bẫy Bị động rút gọn mệnh đề quan hệ
Khi câu đã có sẵn **động từ chính**, chỗ trống bổ nghĩa cho danh từ phía trước thường là **V-ing** (chủ động) hoặc **V3/ed** (bị động):
- *All items **ordered** before noon will ship today.* (các món hàng *được đặt* → bị động `V3/ed`).

> Mẹo kiểm soát giờ: Hãy đặt đồng hồ bấm giờ **12 phút** cho 30 câu Part 5 mỗi lần luyện tập. Khi đã quen nhịp, bạn sẽ rút xuống còn **9–10 phút** với độ chính xác trên 85%.

## Thực hành ngay trên đề chuẩn

Lý thuyết chỉ nhớ lâu khi bạn tự vấp và đọc giải thích ngay lập tức. Mở ngay chế độ [Luyện từng Part — Part 5](/luyen-tap/part-5) để làm 30 câu sát format mới và xem thống kê điểm yếu theo từng dạng ngữ pháp."#,
    },
    SeedArticle {
        slug: "lo-trinh-tu-hoc-toeic-tu-mat-goc-len-650-trong-8-tuan",
        title: "Lộ trình tự học TOEIC từ mất gốc lên 650+ trong 8 tuần cho người bận rộn",
        category: "lo-trinh",
        excerpt: "Kế hoạch ôn luyện thực tế mỗi ngày 60–90 phút, chia rõ 3 chặng từ lấy lại gốc ngữ pháp–nghe cơ bản đến luyện đề Full Test 200 câu và chữa lỗi sâu.",
        meta_title: "Lộ trình tự học TOEIC từ mất gốc lên 650+ trong 8 tuần (2026)",
        meta_description: "Lộ trình tự học TOEIC 650+ trong 8 tuần dành cho sinh viên và người đi làm bận rộn: học gì từng tuần, cách nghe chép chính tả và quy tắc chữa đề tăng điểm nhanh.",
        cta_label: "Làm bài test đầu vào miễn phí ngay",
        cta_url: "/de-thi-toeic",
        body: r#"## Bước 0: Làm 1 bài test đầu vào trước khi mua sách

Đừng bắt đầu bằng việc tải hàng GB tài liệu rồi bỏ xó. Ngay tối hôm nay, hãy chọn **Test 01** trong [Kho đề thi TOEIC 2026](/de-thi-toeic) và làm trọn vẹn 120 phút. Sau khi nộp bài, ghi lại 3 con số:
- Điểm **Listening** và **Reading** hiện tại.
- **2 Part yếu nhất** có tỷ lệ đúng thấp nhất.
- Số câu bạn **không kịp làm** ở Part 7.

## Chặng 1 (Tuần 1 – Tuần 3): Xây móng Ngữ pháp & Phản xạ nghe ngắn

Mục tiêu chặng này là đạt tối thiểu **450–500 điểm** nhờ làm chủ các phần ngắn và dễ tăng điểm nhất:

- **Thứ 2 – Thứ 4 – Thứ 6 (Reading 60 phút)**: Ôn lần lượt Từ loại → Thì động từ → Giới từ/Liên từ → Mệnh đề quan hệ. Mỗi buổi làm ngay 1 lượt **30 câu Part 5** và ghi lại toàn bộ câu sai vào sổ lỗi.
- **Thứ 3 – Thứ 5 – Thứ 7 (Listening 60 phút)**: Luyện [Part 1](/luyen-tap/part-1) & [Part 2](/luyen-tap/part-2). Sau khi chấm điểm, bật lại audio và **đọc Transcript song song** để nhận ra những từ mình biết mặt chữ nhưng nghe không ra vì nối âm hoặc đổi giọng Anh–Úc–Canada.
- **Chủ nhật**: Nghỉ ngơi hoặc ôn lại 50 từ vựng đã ghi chú trong tuần.

## Chặng 2 (Tuần 4 – Tuần 6): Tăng tốc Part 3, 4 và Part 6, 7

Khi Part 1, 2, 5 đã đạt độ chính xác trên 75%, chuyển trọng tâm sang các bài dài chiếm **139/200 câu**:

| Kỹ năng | Trọng tâm luyện tập | Tần suất mỗi tuần |
| --- | --- | --- |
| **Part 3 & Part 4** | Tập đọc trước 3 câu hỏi + 4 đáp án ngắn trong 8 giây nghỉ, bắt *paraphrase* (từ đồng nghĩa) | 3 buổi × 1 Part |
| **Part 6** | Luyện câu điền cả câu hoàn chỉnh dựa vào mạch câu trước–sau | 2 buổi × 16 câu |
| **Part 7** | Chia nhỏ luyện 5–7 đoạn/buổi, luyện nối thông tin ở đoạn kép & đoạn ba | 4 buổi × 25–30 câu |

## Chặng 3 (Tuần 7 – Tuần 8): Giải đề Full Test bấm giờ & Chữa sâu

Hai tuần cuối **không học lan man kiến thức mới**, chỉ tập trung mô phỏng áp lực phòng thi thật:

1. Mỗi tuần làm **2 đề Full Test 120 phút** vào đúng khung giờ bạn dự định đi thi thật (sáng 8h30 hoặc chiều 13h30).
2. **Quy tắc 1 đề làm = 2 buổi chữa**: Không bao giờ làm xong xem điểm rồi bỏ qua. Hãy lọc riêng các **Câu sai** trên trang kết quả, đọc kỹ phần **Giải thích chi tiết** và tự hỏi: *Mình sai do thiếu từ vựng, sai ngữ pháp hay hết giờ?*
3. Theo dõi đường cong điểm trong mục **Lịch sử làm bài** để thấy rõ tốc độ tăng điểm qua từng tuần.

> Duy trì đều **60 phút mỗi ngày** hiệu quả hơn gấp nhiều lần việc dồn 6 tiếng vào cuối tuần. Hãy tạo tài khoản miễn phí để lưu lại toàn bộ tiến độ và mục tiêu điểm của riêng bạn."#,
    },
];

pub async fn seed_seo_posts() -> laravel::Result<()> {
    let admin_id = User::query()
        .filter(User::email.eq("admin@banthi.vn"))
        .first()
        .await?
        .map(|u| u.id);

    for item in SEED_ARTICLES {
        if Post::query()
            .filter(Post::slug.eq(item.slug))
            .first()
            .await?
            .is_some()
        {
            continue;
        }

        let minutes = estimate_reading_minutes(item.body);

        let _ = create!(Post {
            user_id: admin_id,
            title: item.title,
            slug: item.slug,
            category: item.category,
            excerpt: Some(item.excerpt.to_owned()),
            body: item.body,
            meta_title: Some(item.meta_title.to_owned()),
            meta_description: Some(item.meta_description.to_owned()),
            cta_label: Some(item.cta_label.to_owned()),
            cta_url: Some(item.cta_url.to_owned()),
            reading_minutes: minutes,
            status: PostStatus::Published,
            published_at: Some(laravel::now()),
        })
        .await?;
    }

    Ok(())
}
