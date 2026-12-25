<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import {
    ArrowRight,
    AudioLines,
    CheckCircle2,
    FileSpreadsheet,
    Headphones,
    Layers,
    Play,
} from 'lucide-vue-next';
import { ref } from 'vue';
import TestDossierCard from '@/components/TestDossierCard.vue';
import PublicLayout from '@/layouts/PublicLayout.vue';
import type { AttemptRecord, ToeicTest } from '@/types/toeic';

defineProps<{
    featuredTests: ToeicTest[];
    activeAttempt?: AttemptRecord | null;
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
        <!-- Resume In-Progress Attempt Banner (Guests & Logged-in Learners) -->
        <div
            v-if="activeAttempt"
            class="border-b-[1.5px] border-[#111E1A] bg-[#FBF0D6]"
        >
            <div class="mx-auto max-w-7xl px-4 sm:px-6 py-3 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div class="flex items-center gap-2.5 text-sm font-bold text-[#111E1A]">
                    <span class="w-2.5 h-2.5 rounded-full bg-[#C84B28] shrink-0 animate-pulse" />
                    <span>
                        Bạn đang làm dở
                        <strong class="text-[#C84B28]">{{ activeAttempt.test?.title || `Đề #${activeAttempt.test_id}` }}</strong>
                        ({{ activeAttempt.mode === 'full' ? 'Full Test' : 'Luyện tập' }} ·
                        <span class="tabular-nums">{{ activeAttempt.answered_count }}/{{ activeAttempt.total_questions_assigned }}</span> câu)
                    </span>
                </div>
                <Link
                    :href="`/attempts/${activeAttempt.id}`"
                    class="btn-stamp btn-stamp-primary px-4 py-1.5 text-xs shrink-0 self-start sm:self-auto"
                >
                    <Play class="w-3.5 h-3.5 fill-current" />
                    Làm tiếp ngay
                </Link>
            </div>
        </div>

        <!-- Crisp Editorial Hero -->
        <section class="bg-paper-grid border-b-[1.5px] border-[#111E1A] overflow-hidden">
            <div class="mx-auto max-w-7xl px-4 sm:px-6 py-12 lg:py-16">
                <div class="grid grid-cols-1 lg:grid-cols-12 gap-10 lg:gap-12 items-center">
                    <!-- Left Copy -->
                    <div class="lg:col-span-7 space-y-5">
                        <h1
                            class="font-serif text-4xl sm:text-5xl lg:text-[3.35rem] font-extrabold leading-[1.1] tracking-tight text-[#111E1A]"
                        >
                            Thi thử TOEIC
                            <span class="text-[#C84B28]">chuẩn 200 câu</span>, chấm điểm ngay thang 990.
                        </h1>

                        <p class="text-base sm:text-lg font-medium text-[#34443E] leading-relaxed max-w-xl">
                            Làm bài trên nền giấy ấm chống mỏi mắt, đủ file nghe 4 giọng Anh–Mỹ–Úc–Canada, có đáp án và
                            giải thích chi tiết ngay khi nộp.
                        </p>

                        <div class="flex flex-wrap items-center gap-3.5 pt-1">
                            <Link
                                href="/de-thi-toeic"
                                prefetch
                                class="btn-stamp btn-stamp-primary px-6 py-3 text-sm sm:text-base"
                            >
                                Vào làm đề ngay
                                <ArrowRight class="w-4 h-4" />
                            </Link>
                            <Link
                                href="/huong-dan/cach-tinh-diem-toeic"
                                prefetch
                                class="btn-stamp btn-stamp-paper px-5 py-3 text-sm sm:text-base"
                            >
                                Tính điểm 10–990
                            </Link>
                        </div>

                        <!-- Compact Bold 4-Cell Stats Bar (Sans Vietnamese Labels) -->
                        <div
                            class="grid grid-cols-2 sm:grid-cols-4 border-[1.5px] border-[#111E1A] bg-[#FFFDF9] rounded-[5px] divide-y sm:divide-y-0 sm:divide-x divide-[#CFC6B6] mt-4"
                        >
                            <div class="p-3.5">
                                <div class="text-xl font-extrabold tabular-nums text-[#111E1A]">200</div>
                                <div class="text-xs font-bold text-[#34443E] mt-0.5">Câu chuẩn ETS</div>
                            </div>
                            <div class="p-3.5">
                                <div class="text-xl font-extrabold text-[#11574A]">4 giọng</div>
                                <div class="text-xs font-bold text-[#34443E] mt-0.5">Anh · Mỹ · Úc · Canada</div>
                            </div>
                            <div class="p-3.5">
                                <div class="text-xl font-extrabold tabular-nums text-[#C84B28]">10–990</div>
                                <div class="text-xs font-bold text-[#34443E] mt-0.5">Quy đổi chuẩn</div>
                            </div>
                            <div class="p-3.5">
                                <div class="text-xl font-extrabold tabular-nums text-[#111E1A]">120p</div>
                                <div class="text-xs font-bold text-[#34443E] mt-0.5">Full &amp; Luyện Part</div>
                            </div>
                        </div>
                    </div>

                    <!-- Right Interactive Sample Card -->
                    <div class="lg:col-span-5">
                        <div
                            class="relative bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] shadow-[6px_6px_0_#111E1A] overflow-hidden"
                        >
                            <div class="bg-[#111E1A] text-[#F7F4EE] px-4 py-3 flex items-center justify-between">
                                <div class="flex items-center gap-2 text-xs font-bold">
                                    <span class="w-2 h-2 rounded-full bg-[#24A98B]" />
                                    <span>Thử nhanh · Part 5 · Câu 101</span>
                                </div>
                                <div class="text-xs font-extrabold text-[#FBF0D6] tabular-nums">118:42</div>
                            </div>

                            <div
                                class="px-4 py-2.5 bg-[#EFEAE0] border-b border-[#CFC6B6] flex items-center justify-between gap-3"
                            >
                                <div class="flex items-center gap-2 text-xs text-[#11574A] font-bold">
                                    <AudioLines class="w-4 h-4" />
                                    <span>Audio chuẩn phòng thi</span>
                                </div>
                                <div class="flex items-end gap-0.5 h-4">
                                    <span
                                        v-for="(h, idx) in [40, 85, 55, 100, 70, 35, 90, 65, 50, 80, 45, 75, 60, 95, 40]"
                                        :key="idx"
                                        class="w-1 rounded-full"
                                        :class="idx < 9 ? 'bg-[#11574A]' : 'bg-[#BFB6A5]'"
                                        :style="{ height: `${h}%` }"
                                    />
                                </div>
                                <span class="text-xs font-extrabold tabular-nums text-[#34443E]">14:20</span>
                            </div>

                            <div class="p-5 space-y-4">
                                <p class="text-[15px] font-semibold leading-relaxed text-[#111E1A]">
                                    All regional managers must submit their quarterly staffing forecasts
                                    <span
                                        class="inline-block min-w-[3.75rem] text-center border-b-2 border-[#C84B28] px-2 mx-1 font-bold text-[#C84B28] align-baseline"
                                    >
                                        {{ demoSelected === 'B' ? 'by' : '\u00A0' }}
                                    </span>
                                    Friday at 5:00 P.M.
                                </p>

                                <div class="grid grid-cols-2 gap-2.5">
                                    <button
                                        v-for="opt in demoOptions"
                                        :key="opt.key"
                                        type="button"
                                        class="flex items-center gap-2.5 p-2.5 rounded-[4px] border-[1.5px] text-left transition-all cursor-pointer"
                                        :class="
                                            demoSelected === opt.key
                                                ? 'border-[#11574A] bg-[#E0F0EB] shadow-[2px_2px_0_#11574A]'
                                                : 'border-[#CFC6B6] bg-[#F7F4EE] hover:border-[#111E1A]'
                                        "
                                        @click="demoSelected = opt.key"
                                    >
                                        <span
                                            class="omr-bubble !w-7 !h-7 !text-xs"
                                            :class="demoSelected === opt.key ? 'omr-bubble-selected' : ''"
                                        >
                                            {{ opt.key }}
                                        </span>
                                        <span class="text-sm font-bold">{{ opt.text }}</span>
                                    </button>
                                </div>

                                <div
                                    class="p-3 rounded-[4px] border-[1.5px] text-xs font-medium leading-relaxed flex items-start gap-2.5"
                                    :class="
                                        demoSelected === 'B'
                                            ? 'bg-[#E0F0EB] border-[#11574A]/45 text-[#111E1A]'
                                            : 'bg-[#FBF0D6] border-[#B87A10]/60 text-[#111E1A]'
                                    "
                                >
                                    <CheckCircle2
                                        class="w-4 h-4 shrink-0 mt-0.5"
                                        :class="demoSelected === 'B' ? 'text-[#11574A]' : 'text-[#C84B28]'"
                                    />
                                    <span v-if="demoSelected === 'B'">
                                        <strong>Chính xác!</strong>
                                        <span class="px-1.5 py-0.5 rounded-[3px] bg-[#11574A]/12 font-bold text-[#11574A]">
                                            by + mốc thời gian
                                        </span>
                                        dùng để chỉ hạn chót nộp bài (deadline).
                                    </span>
                                    <span v-else>
                                        Gợi ý: Câu đang nói về <strong>hạn chót thứ Sáu</strong> — hãy chọn giới từ chỉ
                                        deadline.
                                    </span>
                                </div>
                            </div>

                            <div
                                class="px-5 py-3 bg-[#F7F4EE] border-t border-[#CFC6B6] flex items-center justify-between"
                            >
                                <span class="text-xs font-bold text-[#34443E]">Điểm quy đổi mẫu</span>
                                <div class="flex items-center gap-3 text-xs font-extrabold tabular-nums">
                                    <span class="text-[#11574A]">L: 445</span>
                                    <span class="text-[#C84B28]">R: 420</span>
                                    <span class="px-2 py-0.5 bg-[#111E1A] text-[#FFFDF9] rounded-[3px]">
                                        865 / 990
                                    </span>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>

        <!-- Featured Tests -->
        <section class="mx-auto max-w-7xl px-4 sm:px-6 pt-14">
            <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4 pb-4 border-b-[1.5px] border-[#111E1A]">
                <h2 class="font-serif text-2xl sm:text-3xl font-extrabold text-[#111E1A]">
                    Đề thi mới nhất
                </h2>
                <Link href="/de-thi-toeic" prefetch class="btn-stamp btn-stamp-paper px-4 py-2 text-xs">
                    Xem tất cả đề
                    <ArrowRight class="w-3.5 h-3.5" />
                </Link>
            </div>

            <div v-if="featuredTests.length" class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6 mt-7">
                <TestDossierCard
                    v-for="(test, idx) in featuredTests"
                    :key="test.id"
                    :test="test"
                    :issue-number="idx + 1"
                />
            </div>
        </section>

        <!-- 7-Part Practice Bar -->
        <section class="mx-auto max-w-7xl px-4 sm:px-6 pt-14">
            <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-3 pb-4 border-b-[1.5px] border-[#111E1A]">
                <h2 class="font-serif text-2xl sm:text-3xl font-extrabold text-[#111E1A]">
                    Luyện theo từng Part
                </h2>
                <span class="text-sm font-bold text-[#34443E]">100 câu Nghe · 100 câu Đọc</span>
            </div>

            <div class="grid grid-cols-2 sm:grid-cols-4 lg:grid-cols-7 gap-3 mt-7">
                <Link
                    v-for="item in partsMatrix"
                    :key="item.part"
                    :href="`/luyen-tap/part-${item.part}`"
                    prefetch
                    class="group p-4 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] flex flex-col justify-between gap-3.5 hover:-translate-y-1 transition-all shadow-[3px_3px_0_rgba(17,30,26,0.12)] hover:shadow-[4px_4px_0_#111E1A]"
                >
                    <div class="flex items-center justify-between">
                        <span
                            class="text-xs font-extrabold tabular-nums px-2 py-0.5 rounded-[3px] border-[1.5px]"
                            :class="
                                item.group === 'Listening'
                                    ? 'bg-[#E0F0EB] text-[#11574A] border-[#11574A]/50'
                                    : 'bg-[#FBF0D6] text-[#8F5D0A] border-[#B87A10]/60'
                            "
                        >
                            P{{ item.part }}
                        </span>
                        <span class="text-xs font-bold tabular-nums text-[#34443E]">{{ item.count }} câu</span>
                    </div>
                    <div>
                        <div class="font-serif text-base font-extrabold text-[#111E1A] group-hover:text-[#C84B28]">
                            {{ item.name }}
                        </div>
                        <div class="text-xs font-semibold text-[#34443E] mt-0.5">
                            {{ item.group }}
                        </div>
                    </div>
                </Link>
            </div>
        </section>

        <!-- Concise 3-Column Highlights -->
        <section class="mx-auto max-w-7xl px-4 sm:px-6 pt-14">
            <div class="grid grid-cols-1 md:grid-cols-3 gap-5">
                <div class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] space-y-2.5">
                    <div class="w-9 h-9 rounded-[4px] bg-[#E0F0EB] border-[1.5px] border-[#11574A] flex items-center justify-center text-[#11574A]">
                        <Headphones class="w-4 h-4" />
                    </div>
                    <h3 class="font-serif text-lg font-extrabold">Nghe xuyên suốt không ngắt</h3>
                    <p class="text-sm font-medium text-[#34443E] leading-relaxed">
                        Chuyển qua lại 7 Part mượt mà, tự nhớ vị trí audio nếu lỡ tải lại trang.
                    </p>
                </div>

                <div class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] space-y-2.5">
                    <div class="w-9 h-9 rounded-[4px] bg-[#FBF0D6] border-[1.5px] border-[#B87A10] flex items-center justify-center text-[#8F5D0A]">
                        <Layers class="w-4 h-4" />
                    </div>
                    <h3 class="font-serif text-lg font-extrabold">Chia đôi màn hình Part 6–7</h3>
                    <p class="text-sm font-medium text-[#34443E] leading-relaxed">
                        Đọc đoạn văn bên trái, tô đáp án bên phải, hỗ trợ highlight và gạch loại trừ.
                    </p>
                </div>

                <div class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] space-y-2.5">
                    <div class="w-9 h-9 rounded-[4px] bg-[#C84B28]/12 border-[1.5px] border-[#C84B28] flex items-center justify-center text-[#C84B28]">
                        <FileSpreadsheet class="w-4 h-4" />
                    </div>
                    <h3 class="font-serif text-lg font-extrabold">Chấm điểm &amp; Chỉ rõ lỗ hổng</h3>
                    <p class="text-sm font-medium text-[#34443E] leading-relaxed">
                        Tự động lưu đáp án, quy đổi chuẩn 10–990 và lọc nhanh các dạng câu hay sai.
                    </p>
                </div>
            </div>
        </section>
    </PublicLayout>
</template>
