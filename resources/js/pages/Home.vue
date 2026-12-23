<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import {
    ArrowRight,
    AudioLines,
    CheckCircle2,
    FileSpreadsheet,
    Flame,
    Headphones,
    Layers,
    Sparkles,
    Timer,
} from 'lucide-vue-next';
import { ref } from 'vue';
import TestDossierCard from '@/components/TestDossierCard.vue';
import PublicLayout from '@/layouts/PublicLayout.vue';
import type { ToeicTest } from '@/types/toeic';

defineProps<{
    featuredTests: ToeicTest[];
    stats: {
        total_tests: number;
        total_attempts: number;
        questions_per_test: number;
        accents: number;
    };
}>();

const demoSelected = ref<'A' | 'B' | 'C' | 'D'>('B');
const demoOptions: Array<{ key: 'A' | 'B' | 'C' | 'D'; text: string }> = [
    { key: 'A', text: 'until' },
    { key: 'B', text: 'by' },
    { key: 'C', text: 'since' },
    { key: 'D', text: 'between' },
];

const partsMatrix = [
    { part: 1, name: 'Mô tả tranh', count: 6, group: 'Listening' },
    { part: 2, name: 'Hỏi – Đáp', count: 25, group: 'Listening' },
    { part: 3, name: 'Hội thoại', count: 39, group: 'Listening' },
    { part: 4, name: 'Bài nói ngắn', count: 30, group: 'Listening' },
    { part: 5, name: 'Điền câu', count: 30, group: 'Reading' },
    { part: 6, name: 'Điền đoạn văn', count: 16, group: 'Reading' },
    { part: 7, name: 'Đọc hiểu', count: 54, group: 'Reading' },
];
</script>

<template>
    <PublicLayout>
        <!-- Editorial Asymmetric Hero -->
        <section class="bg-paper-grid border-b-[1.5px] border-[#14231F] overflow-hidden">
            <div class="mx-auto max-w-7xl px-4 sm:px-6 py-14 lg:py-20">
                <div class="grid grid-cols-1 lg:grid-cols-12 gap-10 lg:gap-12 items-center">
                    <!-- Left Masthead Column -->
                    <div class="lg:col-span-7 space-y-6">
                        <div class="flex flex-wrap items-center gap-2.5">
                            <span class="seal-tag text-[#C84B28] bg-[#FFFDF9]">
                                <Sparkles class="w-3.5 h-3.5" />
                                ĐỀ THI AI KIỂM ĐỊNH CHÉO
                            </span>
                            <span class="seal-tag text-[#156153] bg-[#E3F1ED]">
                                KHÔNG CẦN ĐĂNG NHẬP ĐỂ THI THỬ
                            </span>
                        </div>

                        <h1
                            class="font-serif text-4xl sm:text-5xl lg:text-[3.4rem] font-extrabold leading-[1.1] tracking-tight text-[#14231F]"
                        >
                            Phòng thi TOEIC
                            <span class="font-extrabold text-[#C84B28]">chân thực như giấy</span>, chấm điểm tức thì
                            thang 990.
                        </h1>

                        <p class="text-base sm:text-lg text-[#34443E] leading-relaxed max-w-2xl">
                            Trải nghiệm trọn vẹn 200 câu Listening &amp; Reading trên giao diện giấy ấm chống mỏi mắt,
                            đồng bộ âm thanh 4 chất giọng Anh–Mỹ–Úc–Canada, chia đôi màn hình Part 6–7 và phân tích điểm
                            yếu theo từng kỹ năng.
                        </p>

                        <div class="flex flex-wrap items-center gap-3.5 pt-2">
                            <Link href="/de-thi-toeic" prefetch class="btn-stamp btn-stamp-primary px-6 py-3 text-sm sm:text-base">
                                Khám phá kho đề 2026
                                <ArrowRight class="w-4 h-4" />
                            </Link>
                            <Link
                                href="/huong-dan/cach-tinh-diem-toeic"
                                prefetch
                                class="btn-stamp btn-stamp-paper px-5 py-3 text-sm sm:text-base"
                            >
                                Thử bảng quy đổi 10–990
                            </Link>
                        </div>

                        <!-- 4-Cell Mono Telemetry Ledger -->
                        <div
                            class="grid grid-cols-2 sm:grid-cols-4 border-[1.5px] border-[#14231F] bg-[#FFFDF9] rounded-[4px] divide-y sm:divide-y-0 sm:divide-x divide-[#DBD3C5] mt-6"
                        >
                            <div class="p-3.5">
                                <div class="font-mono text-xl font-bold text-[#14231F]">200</div>
                                <div class="font-mono text-xs font-semibold font-bold uppercase tracking-wider text-[#34443E]">
                                    Câu chuẩn ETS
                                </div>
                            </div>
                            <div class="p-3.5">
                                <div class="font-mono text-xl font-bold text-[#156153]">4 Giọng</div>
                                <div class="font-mono text-xs font-semibold font-bold uppercase tracking-wider text-[#34443E]">
                                    US · UK · AU · CA
                                </div>
                            </div>
                            <div class="p-3.5">
                                <div class="font-mono text-xl font-bold text-[#C84B28]">10–990</div>
                                <div class="font-mono text-xs font-semibold font-bold uppercase tracking-wider text-[#34443E]">
                                    Đường cong chuẩn
                                </div>
                            </div>
                            <div class="p-3.5">
                                <div class="font-mono text-xl font-bold text-[#14231F]">
                                    {{ stats.total_tests || 1 }}+
                                </div>
                                <div class="font-mono text-xs font-semibold font-bold uppercase tracking-wider text-[#34443E]">
                                    Bộ đề sẵn sàng
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Right Interactive Exam Specimen Card -->
                    <div class="lg:col-span-5">
                        <div
                            class="relative bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] shadow-[6px_6px_0_#14231F] overflow-hidden"
                        >
                            <!-- Acoustic Deck Header -->
                            <div class="bg-[#14231F] text-[#F7F4EE] px-4 py-3 flex items-center justify-between">
                                <div class="flex items-center gap-2 font-mono text-xs font-semibold">
                                    <span class="w-2 h-2 rounded-full bg-[#22C55E] animate-pulse" />
                                    <span>SPECIMEN · PART 5 · Q101</span>
                                </div>
                                <div class="font-mono text-xs font-bold text-[#FBF2DE] tabular-nums">118:42</div>
                            </div>

                            <!-- Mini Acoustic Waveform Strip -->
                            <div
                                class="px-4 py-2.5 bg-[#EFEAE0] border-b border-[#DBD3C5] flex items-center justify-between gap-3"
                            >
                                <div class="flex items-center gap-2 font-mono text-xs font-semibold text-[#156153] font-semibold">
                                    <AudioLines class="w-4 h-4" />
                                    <span>AUDIO FULL LOCK</span>
                                </div>
                                <div class="flex items-end gap-0.5 h-4">
                                    <span
                                        v-for="(h, idx) in [40, 85, 55, 100, 70, 35, 90, 65, 50, 80, 45, 75, 60, 95, 40]"
                                        :key="idx"
                                        class="w-1 rounded-full"
                                        :class="idx < 9 ? 'bg-[#156153]' : 'bg-[#C5BCAD]'"
                                        :style="{ height: `${h}%` }"
                                    />
                                </div>
                                <span class="font-mono text-xs font-semibold text-[#34443E]">14:20 / 45:00</span>
                            </div>

                            <!-- Interactive OMR Sample -->
                            <div class="p-5 space-y-4">
                                <p class="text-sm font-medium leading-relaxed text-[#14231F]">
                                    All regional managers must submit their quarterly staffing forecasts
                                    <span class="inline-block border-b-2 border-[#C84B28] px-2 font-mono text-[#C84B28]">
                                        {{ demoSelected === 'B' ? 'by' : '_____' }}
                                    </span>
                                    Friday at 5:00 P.M.
                                </p>

                                <div class="grid grid-cols-2 gap-2.5">
                                    <button
                                        v-for="opt in demoOptions"
                                        :key="opt.key"
                                        type="button"
                                        class="flex items-center gap-2.5 p-2.5 rounded-[4px] border text-left transition-all cursor-pointer"
                                        :class="
                                            demoSelected === opt.key
                                                ? 'border-[#156153] bg-[#E3F1ED] shadow-[2px_2px_0_#156153]'
                                                : 'border-[#DBD3C5] bg-[#F7F4EE] hover:border-[#14231F]'
                                        "
                                        @click="demoSelected = opt.key"
                                    >
                                        <span
                                            class="omr-bubble !w-7 !h-7 !text-xs"
                                            :class="demoSelected === opt.key ? 'omr-bubble-selected' : ''"
                                        >
                                            {{ opt.key }}
                                        </span>
                                        <span class="text-sm font-medium">{{ opt.text }}</span>
                                    </button>
                                </div>

                                <!-- Instant Feedback Ribbon -->
                                <div
                                    class="p-3 rounded-[4px] border text-xs leading-relaxed flex items-start gap-2.5"
                                    :class="
                                        demoSelected === 'B'
                                            ? 'bg-[#E3F1ED] border-[#156153]/40 text-[#14231F]'
                                            : 'bg-[#FBF2DE] border-[#C98A1A]/50 text-[#14231F]'
                                    "
                                >
                                    <CheckCircle2
                                        class="w-4 h-4 shrink-0 mt-0.5"
                                        :class="demoSelected === 'B' ? 'text-[#156153]' : 'text-[#C84B28]'"
                                    />
                                    <span v-if="demoSelected === 'B'">
                                        <strong>Chính xác!</strong> <code>by + mốc thời gian</code> chỉ hạn chót
                                        (deadline). Thử bấm các phương án khác để xem trải nghiệm phiếu OMR.
                                    </span>
                                    <span v-else>
                                        Gợi ý: Câu đang nhắc tới <strong>hạn chót nộp báo cáo</strong> — hãy chọn giới từ
                                        chỉ deadline (<code>by</code>).
                                    </span>
                                </div>
                            </div>

                            <!-- Specimen Score Footer -->
                            <div
                                class="px-5 py-3 bg-[#F7F4EE] border-t border-[#DBD3C5] flex items-center justify-between"
                            >
                                <span class="font-mono text-xs font-semibold text-[#34443E]">MÔ PHỎNG KẾT QUẢ</span>
                                <div class="flex items-center gap-3 font-mono text-xs">
                                    <span class="text-[#156153] font-bold">L: 445</span>
                                    <span class="text-[#C84B28] font-bold">R: 420</span>
                                    <span class="px-2 py-0.5 bg-[#14231F] text-[#FFFDF9] rounded-[2px] font-bold">
                                        865 / 990
                                    </span>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>

        <!-- Featured Test Dossiers -->
        <section class="mx-auto max-w-7xl px-4 sm:px-6 pt-16">
            <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4 pb-6 border-b-[1.5px] border-[#14231F]">
                <div>
                    <span class="font-mono text-xs font-bold uppercase tracking-widest text-[#C84B28]">
                        HỒ SƠ ĐỀ THI MỚI NHẤT
                    </span>
                    <h2 class="font-serif text-3xl font-bold text-[#14231F] mt-1">
                        Bộ đề luyện thi tuyển chọn 2026
                    </h2>
                </div>
                <Link href="/de-thi-toeic" prefetch class="btn-stamp btn-stamp-paper px-4 py-2 text-xs font-mono uppercase">
                    Xem tất cả bộ đề
                    <ArrowRight class="w-3.5 h-3.5" />
                </Link>
            </div>

            <div v-if="featuredTests.length" class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6 mt-8">
                <TestDossierCard
                    v-for="(test, idx) in featuredTests"
                    :key="test.id"
                    :test="test"
                    :issue-number="idx + 1"
                />
            </div>

            <div
                v-else
                class="mt-8 p-10 border-[1.5px] border-dashed border-[#14231F] rounded-[5px] bg-[#FFFDF9] text-center space-y-3"
            >
                <p class="font-serif text-xl font-semibold">Chưa có bộ đề nào được xuất bản.</p>
                <p class="text-sm text-[#34443E]">
                    Chạy lệnh <code class="font-mono bg-[#EFEAE0] px-1.5 py-0.5 rounded">laravel toeic:seed</code> để nạp
                    bộ đề mẫu 2026 hoặc tạo đề mới trong AI Studio.
                </p>
            </div>
        </section>

        <!-- 7-Part Anatomical Practice Index -->
        <section class="mx-auto max-w-7xl px-4 sm:px-6 pt-16">
            <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4 pb-6 border-b-[1.5px] border-[#14231F]">
                <div>
                    <span class="font-mono text-xs font-bold uppercase tracking-widest text-[#156153]">
                        CẤU TRÚC 7 PHẦN THI
                    </span>
                    <h2 class="font-serif text-3xl font-bold text-[#14231F] mt-1">
                        Luyện sâu từng Part theo điểm yếu
                    </h2>
                </div>
                <span class="font-mono text-xs text-[#34443E]">100 CÂU NGHE · 100 CÂU ĐỌC</span>
            </div>

            <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-7 gap-3 mt-8">
                <Link
                    v-for="item in partsMatrix"
                    :key="item.part"
                    :href="`/luyen-tap/part-${item.part}`"
                    prefetch
                    class="group p-4 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[4px] flex flex-col justify-between gap-4 hover:-translate-y-1 transition-all shadow-[3px_3px_0_rgba(20,35,31,0.12)] hover:shadow-[4px_4px_0_#14231F]"
                >
                    <div class="flex items-center justify-between">
                        <span class="font-mono text-xs font-bold px-2 py-0.5 rounded-[2px] border"
                            :class="
                                item.group === 'Listening'
                                    ? 'bg-[#E3F1ED] text-[#156153] border-[#156153]/40'
                                    : 'bg-[#FBF2DE] text-[#A06A0C] border-[#C98A1A]/50'
                            "
                        >
                            P{{ item.part }}
                        </span>
                        <span class="font-mono text-xs font-semibold text-[#34443E]">{{ item.count }}q</span>
                    </div>
                    <div>
                        <div class="font-serif text-base font-bold text-[#14231F] group-hover:text-[#C84B28]">
                            {{ item.name }}
                        </div>
                        <div class="font-mono text-xs font-semibold font-bold uppercase tracking-wider text-[#34443E] mt-0.5">
                            {{ item.group }}
                        </div>
                    </div>
                </Link>
            </div>
        </section>

        <!-- Craft Manifesto Strip -->
        <section class="mx-auto max-w-7xl px-4 sm:px-6 pt-16">
            <div class="grid grid-cols-1 md:grid-cols-3 gap-6">
                <div class="p-6 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] space-y-3">
                    <div class="w-10 h-10 rounded-[4px] bg-[#E3F1ED] border border-[#156153] flex items-center justify-center text-[#156153]">
                        <Headphones class="w-5 h-5" />
                    </div>
                    <h3 class="font-serif text-xl font-bold">Audio liên tục không ngắt quãng</h3>
                    <p class="text-sm text-[#34443E] leading-relaxed">
                        Chuyển qua lại 7 Part thoải mái trong phòng thi mà file nghe 45 phút vẫn chạy mượt, tự lưu mốc
                        thời gian để khôi phục ngay nếu lỡ F5.
                    </p>
                </div>

                <div class="p-6 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] space-y-3">
                    <div class="w-10 h-10 rounded-[4px] bg-[#FBF2DE] border border-[#C98A1A] flex items-center justify-center text-[#A06A0C]">
                        <Layers class="w-5 h-5" />
                    </div>
                    <h3 class="font-serif text-xl font-bold">Chia đôi màn hình &amp; Gạch loại trừ</h3>
                    <p class="text-sm text-[#34443E] leading-relaxed">
                        Part 6 và Part 7 tách 2 khung cuộn độc lập, hỗ trợ bôi vàng từ khóa trong đoạn văn và gạch bỏ
                        phương án nhiễu như cầm bút chì 2B.
                    </p>
                </div>

                <div class="p-6 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] space-y-3">
                    <div class="w-10 h-10 rounded-[4px] bg-[#C84B28]/10 border border-[#C84B28] flex items-center justify-center text-[#C84B28]">
                        <FileSpreadsheet class="w-5 h-5" />
                    </div>
                    <h3 class="font-serif text-xl font-bold">Auto-save 3 lớp &amp; Phân tích kỹ năng</h3>
                    <p class="text-sm text-[#34443E] leading-relaxed">
                        Đáp án được đồng bộ tự động vào trình duyệt và MySQL theo thời gian thực. Sau khi nộp bài, hệ
                        thống chỉ rõ 5 dạng câu hay sai nhất.
                    </p>
                </div>
            </div>
        </section>
    </PublicLayout>
</template>
