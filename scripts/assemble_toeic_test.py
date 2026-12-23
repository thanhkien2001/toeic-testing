#!/usr/bin/env python3
"""
Assembles a 200-question TOEIC full test JSON from its 6 modular section files
under database/data/tests/test-XX/ and writes database/data/toeic_2026_full_test_XX.json.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

TEST_CATALOG: dict[int, dict] = {
    2: {
        "title": "Đề Thi Thử TOEIC 2026 — Bản Full 200 Câu Số 02",
        "slug": "de-thi-thu-toeic-2026-test-02",
        "category": "business-tech",
        "difficulty": "hard",
        "tags": ["2026", "full-200", "hard-800+", "logistics", "tech"],
        "meta_title": "Đề Thi Thử TOEIC 2026 Số 02 (Nâng Cao 800+) — Đủ 200 Câu & File Nghe",
        "meta_description": "Đề thi thử TOEIC nâng cao 800+ chủ đề chuỗi cung ứng, cảng biển, phần mềm doanh nghiệp và kỹ thuật. Đủ 200 câu, audio 4 giọng và giải thích chi tiết.",
        "summary": "Đề nâng cao mục tiêu 800+ xoay quanh vận hành chuỗi cung ứng, trung tâm dữ liệu, triển khai phần mềm doanh nghiệp và xuất nhập khẩu quốc tế với tỷ lệ bẫy gián tiếp cao ở Part 2–4 và bài đọc ba chuyên sâu.",
        "theme_en": "Supply chain & port logistics, enterprise software/SaaS rollouts, data centers, industrial engineering, international shipping & customs compliance",
    },
    3: {
        "title": "Đề Thi Thử TOEIC 2026 — Bản Full 200 Câu Số 03",
        "slug": "de-thi-thu-toeic-2026-test-03",
        "category": "workplace-basics",
        "difficulty": "easy",
        "tags": ["2026", "full-200", "easy-450+", "office", "everyday"],
        "meta_title": "Đề Thi Thử TOEIC 2026 Số 03 (Cơ Bản 450+) — Đủ 200 Câu & File Nghe",
        "meta_description": "Bộ đề thi thử TOEIC cơ bản mục tiêu 450–600+ bám sát giao tiếp văn phòng, đặt phòng khách sạn, đi lại hàng ngày. Đủ 200 câu kèm transcript & giải thích.",
        "summary": "Đề khởi động mục tiêu 450–600+ với từ vựng giao tiếp công sở quen thuộc, dịch vụ lễ tân, đi lại bằng tàu điện và thư từ hành chính rõ ràng giúp xây nền vững chắc ở cả 7 Part.",
        "theme_en": "Everyday office coordination, hotel front desk & reservations, commuter trains, café/retail customer service, basic scheduling & office supplies",
    },
    4: {
        "title": "Đề Thi Thử TOEIC 2026 — Bản Full 200 Câu Số 04",
        "slug": "de-thi-thu-toeic-2026-test-04",
        "category": "hospitality-events",
        "difficulty": "standard",
        "tags": ["2026", "full-200", "ets-style", "hospitality", "travel"],
        "meta_title": "Đề Thi Thử TOEIC 2026 Số 04 (Chuẩn ETS 650+) — Du Lịch, Nhà Hàng & Sự Kiện",
        "meta_description": "Thi thử TOEIC 2026 chuẩn ETS 650+ chủ đề nhà hàng, khách sạn, hàng không, bảo tàng và tổ chức sự kiện. Có file nghe 4 giọng và chấm điểm 10–990.",
        "summary": "Bộ đề chuẩn ETS 650+ tập trung vào ngành nhà hàng – ẩm thực, sân bay – hàng không, bảo tàng nghệ thuật và tổ chức tiệc hội nghị với bảng lịch trình và biểu phí sát đề thi thật.",
        "theme_en": "Restaurants & culinary catering, airport/airline travel operations, coffee shops, art galleries & museums, banquet venues & performing arts theaters",
    },
    5: {
        "title": "Đề Thi Thử TOEIC 2026 — Bản Full 200 Câu Số 05",
        "slug": "de-thi-thu-toeic-2026-test-05",
        "category": "finance-hr",
        "difficulty": "standard",
        "tags": ["2026", "full-200", "ets-style", "finance", "hr"],
        "meta_title": "Đề Thi Thử TOEIC 2026 Số 05 (Chuẩn ETS 650+) — Tài Chính, Nhân Sự & Văn Phòng",
        "meta_description": "Làm đề thi thử TOEIC chuẩn ETS 650+ chủ đề ngân hàng, kiểm toán, tuyển dụng nhân sự và hợp đồng thuê văn phòng. Đủ 200 câu, audio 4 giọng Anh–Mỹ–Úc–Canada.",
        "summary": "Bộ đề chuẩn ETS 650+ khai thác tình huống tài chính – kế toán, phỏng vấn tuyển dụng, đào tạo nhân sự mới, hội thảo doanh nghiệp và quản lý hợp đồng văn phòng.",
        "theme_en": "Corporate banking & quarterly audits, HR recruitment & onboarding, payroll/benefits administration, business networking events, commercial office leasing",
    },
    6: {
        "title": "Đề Thi Thử TOEIC 2026 — Bản Full 200 Câu Số 06",
        "slug": "de-thi-thu-toeic-2026-test-06",
        "category": "healthcare-biotech",
        "difficulty": "hard",
        "tags": ["2026", "full-200", "hard-800+", "healthcare", "science"],
        "meta_title": "Đề Thi Thử TOEIC 2026 Số 06 (Nâng Cao 800+) — Y Tế, Dược Phẩm & Phòng Lab",
        "meta_description": "Đề thi thử TOEIC nâng cao 800+ chủ đề quản trị bệnh viện, phòng thí nghiệm, dược phẩm và thiết bị y tế. Chấm điểm chuẩn 990 kèm giải thích chi tiết.",
        "summary": "Đề nâng cao mục tiêu 800+ với bối cảnh bệnh viện, nhà thuốc, phòng thí nghiệm nghiên cứu dược phẩm và mua sắm thiết bị y khoa, nhiều câu suy luận ngụ ý và đối chiếu đa văn bản.",
        "theme_en": "Hospital & clinic administration, pharmacy operations, biomedical laboratories, clinical research compliance, medical device procurement & patient wellness programs",
    },
    7: {
        "title": "Đề Thi Thử TOEIC 2026 — Bản Full 200 Câu Số 07",
        "slug": "de-thi-thu-toeic-2026-test-07",
        "category": "retail-community",
        "difficulty": "easy",
        "tags": ["2026", "full-200", "easy-450+", "retail", "community"],
        "meta_title": "Đề Thi Thử TOEIC 2026 Số 07 (Cơ Bản 450+) — Bán Lẻ, Thư Viện & Đời Sống",
        "meta_description": "Đề thi thử TOEIC cơ bản 450+ với tình huống tiệm bánh, siêu thị nông sản, thư viện, phòng tập gym và cửa hàng thời trang. Đủ 200 câu kèm file nghe chuẩn.",
        "summary": "Đề cơ bản mục tiêu 450–600+ gần gũi với đời sống: tiệm bánh, chợ nông sản, thư viện cộng đồng, phòng gym, cửa hàng thời trang và thông báo khu dân cư.",
        "theme_en": "Artisan bakeries, public libraries, farmers markets & grocery retail, fitness gyms, neighborhood bicycle commuting, clothing boutiques & apartment notices",
    },
    8: {
        "title": "Đề Thi Thử TOEIC 2026 — Bản Full 200 Câu Số 08",
        "slug": "de-thi-thu-toeic-2026-test-08",
        "category": "architecture-green",
        "difficulty": "standard",
        "tags": ["2026", "full-200", "ets-style", "architecture", "green-energy"],
        "meta_title": "Đề Thi Thử TOEIC 2026 Số 08 (Chuẩn ETS 650+) — Kiến Trúc, Xây Dựng & Năng Lượng Xanh",
        "meta_description": "Thi thử TOEIC chuẩn ETS 650+ chủ đề kiến trúc đô thị, xưởng mộc, năng lượng mặt trời, công trình công cộng và cảnh quan công viên. Đủ 200 câu & file nghe.",
        "summary": "Bộ đề chuẩn ETS 650+ xoay quanh thi công xây dựng, kiến trúc cảnh quan, lắp đặt điện mặt trời, bảo trì hạ tầng đô thị và dịch vụ chăm sóc cây xanh.",
        "theme_en": "Carpentry & woodworking workshops, urban architecture & commercial construction, rooftop solar energy installations, landscaping & public parks, municipal transit upgrades",
    },
    9: {
        "title": "Đề Thi Thử TOEIC 2026 — Bản Full 200 Câu Số 09",
        "slug": "de-thi-thu-toeic-2026-test-09",
        "category": "media-marketing",
        "difficulty": "hard",
        "tags": ["2026", "full-200", "hard-800+", "media", "marketing"],
        "meta_title": "Đề Thi Thử TOEIC 2026 Số 09 (Nâng Cao 800+) — Truyền Thông, Marketing & Xuất Bản",
        "meta_description": "Đề thi thử TOEIC nâng cao 800+ chủ đề studio phát thanh, thiết kế đồ họa, sản xuất phim, quảng cáo và hội chợ xuất bản. Đủ 200 câu & audio 4 giọng.",
        "summary": "Đề nâng cao mục tiêu 800+ khai thác chuyên sâu ngành truyền thông – quảng cáo, studio podcast/nhiếp ảnh, nhà xuất bản, đại lý nhạc cụ và chiến dịch PR đa kênh.",
        "theme_en": "Advertising & PR agencies, photography & film production, podcast/radio broadcasting studios, graphic design firms, publishing houses & music retail",
    },
    10: {
        "title": "Đề Thi Thử TOEIC 2026 — Bản Full 200 Câu Số 10",
        "slug": "de-thi-thu-toeic-2026-test-10",
        "category": "ets-style-2026",
        "difficulty": "standard",
        "tags": ["2026", "full-200", "ets-style", "mixed-exam", "final-mock"],
        "meta_title": "Đề Thi Thử TOEIC 2026 Số 10 (Chuẩn ETS 650+) — Tổng Hợp Mô Phỏng Đề Thật",
        "meta_description": "Đề thi thử TOEIC tổng hợp chuẩn ETS 2026 số 10 phủ đều đa lĩnh vực: bảo dưỡng ô tô, vận tải công cộng, biểu diễn nghệ thuật, du lịch hồ và thương mại.",
        "summary": "Bộ đề tổng hợp chuẩn ETS 2026 trộn đa lĩnh vực giống sát kỳ thi chính thức nhất: bảo dưỡng ô tô, giao thông công cộng, dịch vụ sân bay, biểu diễn âm nhạc, du lịch nghỉ dưỡng và doanh nghiệp.",
        "theme_en": "Balanced real-exam ETS mix across automotive repair, airport/city transit, live classical music events, lakeside tourism, legal/consulting services, manufacturing & telecommunications",
    },
}


def assemble_test(test_num: int) -> Path:
    if test_num not in TEST_CATALOG:
        raise ValueError(f"Unsupported test number: {test_num}")
    meta = TEST_CATALOG[test_num]
    tag = f"{test_num:02d}"
    sec_dir = ROOT / f"database/data/tests/test-{tag}"

    p1_p2 = json.loads((sec_dir / "p1_p2.json").read_text(encoding="utf-8"))
    p3 = json.loads((sec_dir / "p3.json").read_text(encoding="utf-8"))
    p4 = json.loads((sec_dir / "p4.json").read_text(encoding="utf-8"))
    p5_p6 = json.loads((sec_dir / "p5_p6.json").read_text(encoding="utf-8"))
    p7_single = json.loads((sec_dir / "p7_single.json").read_text(encoding="utf-8"))
    p7_multi = json.loads((sec_dir / "p7_multi.json").read_text(encoding="utf-8"))

    # Normalize local image_url paths for Part 1
    p1_qs = p1_p2["part1"]
    for idx, q in enumerate(p1_qs, 1):
        q["question_number"] = idx
        q["image_url"] = f"/images/part1/test-{tag}-q{idx:02d}.jpg"
        q["content"] = None
        q["options"] = {"A": "", "B": "", "C": "", "D": ""}

    # Normalize Part 2 options (strictly A, B, C)
    p2_qs = p1_p2["part2"]
    for idx, q in enumerate(p2_qs, 7):
        q["question_number"] = idx
        q["content"] = None
        q["options"] = {"A": "", "B": "", "C": ""}

    # Normalize Part 3 & 4 group order_index and has_graphic
    for idx, g in enumerate(p3, 1):
        g["order_index"] = idx
        g["has_graphic"] = bool(g.get("passages"))
    for idx, g in enumerate(p4, 1):
        g["order_index"] = idx
        g["has_graphic"] = bool(g.get("passages"))

    # Normalize Part 6 & 7 order_index
    p6_groups = p5_p6["part6"]
    for idx, g in enumerate(p6_groups, 1):
        g["order_index"] = idx

    p7_groups = list(p7_single) + list(p7_multi)
    for idx, g in enumerate(p7_groups, 1):
        g["order_index"] = idx

    full_test = {
        "schema_version": 2,
        "title": meta["title"],
        "slug": meta["slug"],
        "category": meta["category"],
        "difficulty": meta["difficulty"],
        "tags": meta["tags"],
        "meta_title": meta["meta_title"],
        "meta_description": meta["meta_description"],
        "summary": meta["summary"],
        "duration_minutes": 120,
        "full_audio_url": None,
        "full_audio_duration_ms": None,
        "parts": [
            {"part": 1, "type": "single", "questions": p1_qs},
            {"part": 2, "type": "single", "questions": p2_qs},
            {"part": 3, "type": "group", "groups": p3},
            {"part": 4, "type": "group", "groups": p4},
            {"part": 5, "type": "single", "questions": p5_p6["part5"]},
            {"part": 6, "type": "group", "groups": p6_groups},
            {"part": 7, "type": "group", "groups": p7_groups},
        ],
    }

    out_path = ROOT / f"database/data/toeic_2026_full_test_{tag}.json"
    out_path.write_text(json.dumps(full_test, ensure_ascii=False, indent=2), encoding="utf-8")
    print(f"Assembled {out_path} ({out_path.stat().st_size // 1024} KB)")
    return out_path


def main() -> int:
    nums = [int(a) for a in sys.argv[1:]] if len(sys.argv) > 1 else list(range(2, 11))
    for n in nums:
        assemble_test(n)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
