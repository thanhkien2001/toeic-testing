<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { ArrowRight, Award, Headphones, BookOpen } from 'lucide-vue-next';
import { computed, ref } from 'vue';
import PublicLayout from '@/layouts/PublicLayout.vue';

const props = defineProps<{
    listeningTable: number[];
    readingTable: number[];
}>();

const listeningCorrect = ref(78);
const readingCorrect = ref(74);

const listeningScore = computed(() => props.listeningTable[listeningCorrect.value] ?? 5);
const readingScore = computed(() => props.readingTable[readingCorrect.value] ?? 5);
const totalScore = computed(() => listeningScore.value + readingScore.value);

const cefrBand = computed(() => {
    const t = totalScore.value;
    if (t >= 945) return { code: 'C1', label: 'Thông thạo chuyên sâu (Advanced)' };
    if (t >= 785) return { code: 'B2', label: 'Sử dụng độc lập tốt (Upper-Intermediate)' };
    if (t >= 550) return { code: 'B1', label: 'Giao tiếp công việc cơ bản (Intermediate)' };
    if (t >= 225) return { code: 'A2', label: 'Sơ cấp (Elementary)' };
    return { code: 'A1', label: 'Mới bắt đầu (Beginner)' };
});
</script>

<template>
    <PublicLayout>
        <section class="bg-paper-grid border-b-[1.5px] border-[#14231F]">
            <div class="mx-auto max-w-5xl px-4 sm:px-6 py-12">
                <span class="text-xs font-extrabold text-[#C84B28]">
                    Công cụ quy đổi chuẩn ETS
                </span>
                <h1 class="font-serif text-3xl sm:text-4xl font-bold mt-2">
                    Bảng Quy Đổi Điểm TOEIC (10–990)
                </h1>
                <p class="text-[#34443E] mt-2 max-w-2xl">
                    Kéo thanh trượt số câu đúng Listening &amp; Reading để xem ngay điểm quy đổi thực tế theo đường cong
                    chuẩn hóa (không nhân tuyến tính 5 điểm/câu).
                </p>

                <!-- Interactive Score Instrument -->
                <div
                    class="mt-8 grid grid-cols-1 lg:grid-cols-12 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] shadow-[6px_6px_0_#14231F] overflow-hidden"
                >
                    <div class="lg:col-span-7 p-6 sm:p-8 space-y-6">
                        <div class="space-y-2.5">
                            <div class="flex items-center justify-between">
                                <label class="flex items-center gap-2 font-semibold text-sm">
                                    <Headphones class="w-4 h-4 text-[#156153]" />
                                    Listening đúng (0–100 câu)
                                </label>
                                <span class="text-lg font-extrabold tabular-nums text-[#156153]">
                                    {{ listeningCorrect }} câu → {{ listeningScore }} điểm
                                </span>
                            </div>
                            <input
                                v-model.number="listeningCorrect"
                                type="range"
                                min="0"
                                max="100"
                                class="w-full accent-[#156153] cursor-pointer"
                            />
                        </div>

                        <div class="space-y-2.5">
                            <div class="flex items-center justify-between">
                                <label class="flex items-center gap-2 font-semibold text-sm">
                                    <BookOpen class="w-4 h-4 text-[#C84B28]" />
                                    Reading đúng (0–100 câu)
                                </label>
                                <span class="text-lg font-extrabold tabular-nums text-[#C84B28]">
                                    {{ readingCorrect }} câu → {{ readingScore }} điểm
                                </span>
                            </div>
                            <input
                                v-model.number="readingCorrect"
                                type="range"
                                min="0"
                                max="100"
                                class="w-full accent-[#C84B28] cursor-pointer"
                            />
                        </div>

                        <div class="pt-4 border-t border-[#DBD3C5] flex flex-wrap items-center justify-between gap-3">
                            <div class="text-xs font-semibold text-[#34443E]">
                                Tổng số câu đúng: <strong class="font-extrabold tabular-nums text-[#14231F]">{{ listeningCorrect + readingCorrect }} / 200</strong>
                            </div>
                            <Link href="/de-thi-toeic" class="btn-stamp btn-stamp-primary px-4 py-2 text-xs">
                                Thi thử đo điểm thật
                                <ArrowRight class="w-3.5 h-3.5" />
                            </Link>
                        </div>
                    </div>

                    <div
                        class="lg:col-span-5 bg-[#14231F] text-[#F7F4EE] p-6 sm:p-8 flex flex-col justify-between gap-6"
                    >
                        <div class="flex items-center justify-between text-xs font-bold text-[#C9C1B2]">
                            <span>Tổng điểm dự kiến</span>
                            <Award class="w-4 h-4 text-[#C98A1A]" />
                        </div>

                        <div>
                            <div class="font-serif text-6xl font-extrabold tracking-tight text-[#FFFDF9] tabular-nums">
                                {{ totalScore }}
                            </div>
                            <div class="text-xs font-semibold text-[#C9C1B2] mt-1">Trên thang tối đa 990 điểm</div>
                        </div>

                        <div class="p-3.5 rounded-[4px] bg-white/8 border border-white/15 space-y-1">
                            <div class="text-xs font-extrabold text-[#FBF2DE]">
                                Tương đương CEFR {{ cefrBand.code }}
                            </div>
                            <div class="text-xs text-[#D8D1C4]">{{ cefrBand.label }}</div>
                        </div>
                    </div>
                </div>
            </div>
        </section>

        <!-- Full Lookup Ledger -->
        <section class="mx-auto max-w-5xl px-4 sm:px-6 pt-12">
            <h2 class="font-serif text-2xl font-bold mb-4">Bảng tra cứu chi tiết từng mốc câu đúng</h2>
            <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
                <div class="bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[4px] overflow-hidden">
                    <table class="w-full text-xs tabular-nums">
                        <thead class="bg-[#14231F] text-[#FFFDF9]">
                            <tr>
                                <th class="py-2.5 px-3 text-left">Số câu đúng</th>
                                <th class="py-2.5 px-3 text-right">Listening</th>
                                <th class="py-2.5 px-3 text-right">Reading</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-[#DBD3C5]">
                            <tr v-for="i in 51" :key="i - 1" class="even:bg-[#F7F4EE]">
                                <td class="py-1.5 px-3 font-semibold">{{ i - 1 }} câu</td>
                                <td class="py-1.5 px-3 text-right text-[#156153] font-bold">{{ listeningTable[i - 1] }}</td>
                                <td class="py-1.5 px-3 text-right text-[#C84B28] font-bold">{{ readingTable[i - 1] }}</td>
                            </tr>
                        </tbody>
                    </table>
                </div>
                <div class="bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[4px] overflow-hidden">
                    <table class="w-full text-xs tabular-nums">
                        <thead class="bg-[#14231F] text-[#FFFDF9]">
                            <tr>
                                <th class="py-2.5 px-3 text-left">Số câu đúng</th>
                                <th class="py-2.5 px-3 text-right">Listening</th>
                                <th class="py-2.5 px-3 text-right">Reading</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-[#DBD3C5]">
                            <tr v-for="i in 50" :key="i + 50" class="even:bg-[#F7F4EE]">
                                <td class="py-1.5 px-3 font-semibold">{{ i + 50 }} câu</td>
                                <td class="py-1.5 px-3 text-right text-[#156153] font-bold">{{ listeningTable[i + 50] }}</td>
                                <td class="py-1.5 px-3 text-right text-[#C84B28] font-bold">{{ readingTable[i + 50] }}</td>
                            </tr>
                        </tbody>
                    </table>
                </div>
            </div>
        </section>

        <!-- SEO FAQ matching FAQPage JSON-LD -->
        <section class="mx-auto max-w-5xl px-4 sm:px-6 pt-12">
            <h2 class="font-serif text-2xl font-bold mb-5">Câu hỏi thường gặp về cách tính điểm TOEIC</h2>
            <div class="space-y-3">
                <div class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] space-y-1.5">
                    <h3 class="font-serif text-base font-extrabold text-[#111E1A]">
                        Điểm TOEIC Listening &amp; Reading được tính như thế nào?
                    </h3>
                    <p class="text-sm text-[#34443E] leading-relaxed">
                        Bài thi gồm 100 câu Listening và 100 câu Reading. Mỗi kỹ năng được quy đổi theo đường cong độ khó
                        chuẩn hóa từ 5 đến 495 điểm, tổng điểm tối đa là 990 điểm (không nhân đều 5 điểm mỗi câu).
                    </p>
                </div>
                <div class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] space-y-1.5">
                    <h3 class="font-serif text-base font-extrabold text-[#111E1A]">
                        Đúng 100 câu TOEIC tổng cộng được bao nhiêu điểm?
                    </h3>
                    <p class="text-sm text-[#34443E] leading-relaxed">
                        Tùy phân bổ giữa Listening và Reading. Ví dụ nếu bạn đúng 50 câu Listening (245 điểm) và 50 câu
                        Reading (225 điểm), tổng điểm tương đương khoảng 470/990 điểm.
                    </p>
                </div>
                <div class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] space-y-1.5">
                    <h3 class="font-serif text-base font-extrabold text-[#111E1A]">
                        Mức điểm TOEIC 650, 750, 850 tương đương trình độ CEFR nào?
                    </h3>
                    <p class="text-sm text-[#34443E] leading-relaxed">
                        Theo chuẩn quy đổi ETS: từ 550 điểm tương đương <strong>B1</strong> (Trung cấp), từ 785 điểm
                        tương đương <strong>B2</strong> (Trung cao cấp), và từ 945 điểm tương đương <strong>C1</strong>
                        (Cao cấp).
                    </p>
                </div>
            </div>
        </section>
    </PublicLayout>
</template>
