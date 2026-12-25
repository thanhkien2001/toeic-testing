<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import {
    ArrowUpRight,
    CalendarCheck2,
    Check,
    Compass,
    Pencil,
    Play,
    Target,
    TrendingUp,
    Trophy,
    X,
} from 'lucide-vue-next';
import { computed, ref } from 'vue';
import TestDossierCard from '@/components/TestDossierCard.vue';
import PublicLayout from '@/layouts/PublicLayout.vue';
import type { AttemptRecord, ToeicTest } from '@/types/toeic';

interface ScorePoint {
    id: number;
    total_score: number;
    listening_score: number;
    reading_score: number;
    date: string;
}

interface CumulativePartStat {
    part: number;
    correct: number;
    total: number;
    accuracy_percent: number;
}

const props = defineProps<{
    attempts: AttemptRecord[];
    activeAttempt?: AttemptRecord | null;
    recommendedTests: ToeicTest[];
    scoreHistory?: ScorePoint[];
    partStats?: CumulativePartStat[];
    studyDaysCount?: number;
    targetScore: number;
}>();

const editingTarget = ref(false);
const targetForm = useForm({
    target_score: props.targetScore,
});

function saveTargetScore() {
    targetForm.patch('/tai-khoan/muc-tieu', {
        preserveScroll: true,
        onSuccess: () => {
            editingTarget.value = false;
        },
    });
}

const bestScore = computed(() => {
    const scores = props.attempts.map((a) => a.total_score ?? 0).filter((s) => s > 0);
    return scores.length ? Math.max(...scores) : null;
});

const progressToTarget = computed(() => {
    if (!bestScore.value || !props.targetScore) return 0;
    return Math.min(100, Math.round((bestScore.value / props.targetScore) * 100));
});

const weakestPart = computed(() => {
    const list = props.partStats ?? [];
    if (!list.length) return null;
    return [...list].sort((a, b) => a.accuracy_percent - b.accuracy_percent)[0];
});

// Compute responsive SVG coordinates for Full Test score trend chart
const chartPoints = computed(() => {
    const pts = props.scoreHistory ?? [];
    if (!pts.length) return [];
    const w = 520;
    const h = 160;
    const padX = 28;
    const padY = 18;
    const spanX = w - padX * 2;
    const spanY = h - padY * 2;
    return pts.map((p, idx) => {
        const x = pts.length === 1 ? w / 2 : padX + (idx / (pts.length - 1)) * spanX;
        const y = padY + spanY * (1 - Math.min(990, Math.max(10, p.total_score)) / 990);
        return { ...p, x: Math.round(x), y: Math.round(y) };
    });
});

const chartPolyline = computed(() => chartPoints.value.map((p) => `${p.x},${p.y}`).join(' '));
const targetLineY = computed(() => Math.round(18 + (160 - 36) * (1 - props.targetScore / 990)));
</script>

<template>
    <PublicLayout>
        <!-- Active Attempt Resume Strip -->
        <div v-if="activeAttempt" class="border-b-[1.5px] border-[#111E1A] bg-[#FBF0D6]">
            <div class="mx-auto max-w-6xl px-4 sm:px-6 py-3 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div class="flex items-center gap-2.5 text-sm font-bold text-[#111E1A]">
                    <span class="w-2.5 h-2.5 rounded-full bg-[#C84B28] shrink-0 animate-pulse" />
                    <span>
                        Đang làm dở: <strong class="text-[#C84B28]">{{ activeAttempt.test?.title }}</strong>
                        (<span class="tabular-nums">{{ activeAttempt.answered_count }}/{{ activeAttempt.total_questions_assigned }}</span> câu)
                    </span>
                </div>
                <Link :href="`/attempts/${activeAttempt.id}`" class="btn-stamp btn-stamp-primary px-4 py-1.5 text-xs shrink-0">
                    <Play class="w-3.5 h-3.5 fill-current" />
                    Làm tiếp ngay
                </Link>
            </div>
        </div>

        <section class="bg-paper-grid border-b-[1.5px] border-[#14231F]">
            <div class="mx-auto max-w-6xl px-4 sm:px-6 py-10">
                <span class="text-xs font-extrabold text-[#156153]">Theo dõi tiến độ</span>
                <h1 class="font-serif text-3xl font-bold mt-1">Lịch sử thi thử &amp; Điểm số</h1>

                <!-- KPI Strip -->
                <div class="grid grid-cols-1 md:grid-cols-12 gap-5 mt-6">
                    <div class="md:col-span-3 p-5 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px]">
                        <div class="text-xs font-bold text-[#34443E] flex items-center gap-1.5">
                            <Trophy class="w-4 h-4 text-[#C84B28]" /> Điểm cao nhất
                        </div>
                        <div class="font-serif text-4xl font-extrabold tabular-nums mt-2">
                            {{ bestScore ?? '—' }} <span class="text-sm font-sans text-[#34443E] font-semibold">/ 990</span>
                        </div>
                    </div>

                    <div class="md:col-span-3 p-5 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px]">
                        <div class="text-xs font-bold text-[#34443E] flex items-center gap-1.5">
                            <CalendarCheck2 class="w-4 h-4 text-[#156153]" /> Nhịp độ ôn luyện
                        </div>
                        <div class="font-serif text-4xl font-extrabold tabular-nums mt-2">
                            {{ studyDaysCount ?? 0 }}
                            <span class="text-sm font-sans text-[#34443E] font-semibold">ngày</span>
                        </div>
                        <p class="text-xs font-semibold text-[#34443E] mt-1 tabular-nums">
                            Tổng {{ attempts.length }} lượt đã làm
                        </p>
                    </div>

                    <div class="md:col-span-6 p-5 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] space-y-3">
                        <div class="flex items-center justify-between gap-2 text-xs tabular-nums">
                            <span class="flex items-center gap-1.5 font-bold">
                                <Target class="w-4 h-4 text-[#156153]" />
                                Mục tiêu cá nhân: <strong class="text-sm">{{ targetScore }} điểm</strong>
                            </span>
                            <div class="flex items-center gap-2">
                                <span class="font-extrabold text-[#156153]">{{ progressToTarget }}%</span>
                                <button
                                    v-if="!editingTarget"
                                    type="button"
                                    class="px-2 py-0.5 rounded-[3px] border border-[#DBD3C5] bg-[#F7F4EE] hover:border-[#14231F] text-[#34443E] font-bold flex items-center gap-1 cursor-pointer"
                                    @click="editingTarget = true"
                                >
                                    <Pencil class="w-3 h-3" /> Đổi mục tiêu
                                </button>
                            </div>
                        </div>

                        <div v-if="!editingTarget" class="h-3 bg-[#EFEAE0] border border-[#14231F] rounded-[2px] overflow-hidden">
                            <div class="h-full bg-[#156153] transition-all" :style="{ width: `${progressToTarget}%` }" />
                        </div>

                        <form v-else class="space-y-2.5 pt-1" @submit.prevent="saveTargetScore">
                            <div class="flex items-center gap-3">
                                <input
                                    v-model.number="targetForm.target_score"
                                    type="range"
                                    min="450"
                                    max="990"
                                    step="5"
                                    class="flex-1 accent-[#156153]"
                                />
                                <span class="text-sm font-extrabold tabular-nums text-[#156153] w-16 text-right">
                                    {{ targetForm.target_score }}
                                </span>
                            </div>
                            <div class="flex items-center gap-2">
                                <button
                                    type="submit"
                                    :disabled="targetForm.processing"
                                    class="btn-stamp btn-stamp-teal px-3 py-1 text-xs"
                                >
                                    <Check class="w-3.5 h-3.5" /> Lưu mục tiêu
                                </button>
                                <button
                                    type="button"
                                    class="px-2.5 py-1 rounded-[3px] border border-[#DBD3C5] text-xs font-bold text-[#34443E] cursor-pointer flex items-center gap-1"
                                    @click="editingTarget = false"
                                >
                                    <X class="w-3.5 h-3.5" /> Hủy
                                </button>
                            </div>
                        </form>

                        <p class="text-xs font-medium text-[#34443E]">
                            <template v-if="bestScore && bestScore >= targetScore">
                                Xuất sắc! Bạn đã chạm mốc mục tiêu — hãy nâng mục tiêu cao hơn để bứt phá.
                            </template>
                            <template v-else-if="bestScore">
                                Còn <strong class="tabular-nums text-[#C84B28]">{{ targetScore - bestScore }} điểm</strong> nữa để đạt mục tiêu Full Test.
                            </template>
                            <template v-else>
                                Hoàn thành 1 bài Full Test 200 câu để đo mốc điểm xuất phát đầu tiên của bạn.
                            </template>
                        </p>
                    </div>
                </div>

                <!-- Score Trend Chart + Cumulative 7-Part Accuracy -->
                <div
                    v-if="(scoreHistory && scoreHistory.length) || (partStats && partStats.length)"
                    class="grid grid-cols-1 lg:grid-cols-12 gap-5 mt-6"
                >
                    <!-- Score Progression SVG Chart -->
                    <div class="lg:col-span-6 p-5 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] space-y-3">
                        <div class="flex items-center justify-between">
                            <h2 class="text-sm font-extrabold flex items-center gap-1.5">
                                <TrendingUp class="w-4 h-4 text-[#156153]" /> Biểu đồ điểm Full Test gần đây
                            </h2>
                            <span class="text-xs font-bold text-[#34443E]">Mục tiêu: {{ targetScore }}</span>
                        </div>

                        <div v-if="chartPoints.length" class="w-full overflow-x-auto">
                            <svg viewBox="0 0 520 185" class="w-full h-44">
                                <line
                                    x1="20"
                                    :y1="targetLineY"
                                    x2="500"
                                    :y2="targetLineY"
                                    stroke="#C84B28"
                                    stroke-width="1.5"
                                    stroke-dasharray="5 4"
                                />
                                <polyline
                                    v-if="chartPoints.length > 1"
                                    :points="chartPolyline"
                                    fill="none"
                                    stroke="#11574A"
                                    stroke-width="3"
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                />
                                <g v-for="pt in chartPoints" :key="pt.id">
                                    <circle :cx="pt.x" :cy="pt.y" r="5" fill="#11574A" stroke="#FFFDF9" stroke-width="2" />
                                    <text :x="pt.x" :y="pt.y - 10" text-anchor="middle" font-size="11" font-weight="800" fill="#111E1A">
                                        {{ pt.total_score }}
                                    </text>
                                    <text :x="pt.x" y="176" text-anchor="middle" font-size="10" font-weight="700" fill="#34443E">
                                        {{ pt.date }}
                                    </text>
                                </g>
                            </svg>
                        </div>
                        <p v-else class="text-xs font-medium text-[#34443E] py-6">
                            Chưa có lượt Full Test 200 câu hoàn chỉnh để vẽ đường tiến bộ.
                        </p>
                    </div>

                    <!-- Cumulative 7-Part Accuracy & Weakest Part Action -->
                    <div class="lg:col-span-6 p-5 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] space-y-3">
                        <div class="flex items-center justify-between gap-2">
                            <h2 class="text-sm font-extrabold flex items-center gap-1.5">
                                <Compass class="w-4 h-4 text-[#C84B28]" /> Độ chính xác tích lũy theo Part
                            </h2>
                            <Link
                                v-if="weakestPart"
                                :href="`/luyen-tap/part-${weakestPart.part}`"
                                class="text-xs font-extrabold text-[#C84B28] hover:underline"
                            >
                                Luyện ngay Part {{ weakestPart.part }} →
                            </Link>
                        </div>

                        <div v-if="partStats && partStats.length" class="space-y-2">
                            <div
                                v-for="ps in partStats"
                                :key="ps.part"
                                class="grid grid-cols-12 items-center gap-2.5 text-xs tabular-nums"
                            >
                                <span class="col-span-2 font-extrabold">Part {{ ps.part }}</span>
                                <div class="col-span-7 h-2.5 bg-[#EFEAE0] border border-[#DBD3C5] rounded-[2px] overflow-hidden">
                                    <div
                                        class="h-full"
                                        :class="
                                            ps.accuracy_percent >= 75
                                                ? 'bg-[#156153]'
                                                : ps.accuracy_percent >= 50
                                                  ? 'bg-[#C98A1A]'
                                                  : 'bg-[#C84B28]'
                                        "
                                        :style="{ width: `${ps.accuracy_percent}%` }"
                                    />
                                </div>
                                <span class="col-span-3 text-right font-bold">
                                    {{ ps.accuracy_percent }}% ({{ ps.correct }}/{{ ps.total }})
                                </span>
                            </div>
                        </div>
                        <p v-else class="text-xs font-medium text-[#34443E] py-6">
                            Nộp bài đầu tiên để hệ thống tự tổng hợp điểm mạnh – điểm yếu theo từng Part.
                        </p>
                    </div>
                </div>
            </div>
        </section>

        <!-- Attempts Ledger -->
        <section class="mx-auto max-w-6xl px-4 sm:px-6 pt-10 space-y-10">
            <div class="space-y-4">
                <h2 class="font-serif text-2xl font-bold">Danh sách lượt làm bài</h2>

                <div v-if="attempts.length" class="bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] overflow-x-auto">
                    <table class="w-full text-sm">
                        <thead class="bg-[#14231F] text-[#FFFDF9] text-xs font-bold">
                            <tr>
                                <th class="py-3 px-4 text-left">Đề thi</th>
                                <th class="py-3 px-4 text-left">Chế độ</th>
                                <th class="py-3 px-4 text-right">Kết quả</th>
                                <th class="py-3 px-4 text-right">Trạng thái</th>
                                <th class="py-3 px-4 text-right">Hành động</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-[#DBD3C5]">
                            <tr v-for="att in attempts" :key="att.id" class="hover:bg-[#F7F4EE]">
                                <td class="py-3 px-4 font-semibold">{{ att.test?.title || `Đề #${att.test_id}` }}</td>
                                <td class="py-3 px-4 text-xs font-bold">{{ att.mode === 'full' ? 'Full Test' : 'Luyện tập' }}</td>
                                <td class="py-3 px-4 text-right font-extrabold tabular-nums text-[#156153]">
                                    <span v-if="att.total_score !== null">{{ att.total_score }} / 990</span>
                                    <span v-else-if="att.accuracy_percent !== null">{{ att.accuracy_percent }}%</span>
                                    <span v-else>—</span>
                                </td>
                                <td class="py-3 px-4 text-right text-xs font-bold text-[#34443E]">
                                    {{ att.status === 'completed' ? 'Đã nộp' : 'Đang làm' }}
                                </td>
                                <td class="py-3 px-4 text-right">
                                    <Link
                                        :href="att.status === 'completed' ? `/ket-qua/${att.id}` : `/attempts/${att.id}`"
                                        class="inline-flex items-center gap-1 text-xs font-extrabold text-[#C84B28] hover:underline"
                                    >
                                        {{ att.status === 'completed' ? 'Xem bài' : 'Làm tiếp' }}
                                        <ArrowUpRight class="w-3.5 h-3.5" />
                                    </Link>
                                </td>
                            </tr>
                        </tbody>
                    </table>
                </div>

                <div v-else class="p-10 bg-[#FFFDF9] border-[1.5px] border-dashed border-[#14231F] rounded-[5px] text-center space-y-3">
                    <p class="font-serif text-xl font-bold">Bạn chưa hoàn thành lượt thi nào</p>
                    <Link href="/de-thi-toeic" class="btn-stamp btn-stamp-primary px-5 py-2 text-sm">
                        Chọn bộ đề đầu tiên ngay
                    </Link>
                </div>
            </div>

            <!-- Next Recommended Uncompleted Tests -->
            <div v-if="recommendedTests.length" class="space-y-4">
                <div class="flex items-end justify-between pb-3 border-b-[1.5px] border-[#14231F]">
                    <h2 class="font-serif text-2xl font-bold">Đề thi gợi ý tiếp theo cho bạn</h2>
                    <Link href="/de-thi-toeic" class="text-xs font-extrabold text-[#C84B28] hover:underline">
                        Xem toàn bộ kho đề →
                    </Link>
                </div>
                <div class="grid grid-cols-1 md:grid-cols-3 gap-5">
                    <TestDossierCard v-for="test in recommendedTests" :key="test.id" :test="test" />
                </div>
            </div>
        </section>
    </PublicLayout>
</template>
