<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import {
    AlertTriangle,
    Award,
    BookOpen,
    Check,
    CheckCircle2,
    ChevronDown,
    ChevronUp,
    Clock,
    Copy,
    Flag,
    Headphones,
    Play,
    RotateCcw,
    Send,
    Sparkles,
    Volume2,
    XCircle,
} from 'lucide-vue-next';
import { computed, ref } from 'vue';
import PassageRenderer from '@/components/exam/PassageRenderer.vue';
import PublicLayout from '@/layouts/PublicLayout.vue';
import type {
    AttemptRecord,
    ReviewAnswerState,
    ReviewGroupDto,
    ReviewQuestionDto,
    SkillWeakness,
} from '@/types/toeic';

const props = defineProps<{
    attempt: AttemptRecord;
    test: {
        id: number;
        title: string;
        slug: string;
        full_audio_url: string | null;
    };
    groups: ReviewGroupDto[];
    questions: ReviewQuestionDto[];
    answers: Record<string, ReviewAnswerState>;
    skillWeaknesses: SkillWeakness[];
    isGuestAttempt: boolean;
}>();

const filterMode = ref<'all' | 'wrong' | 'unanswered' | 'flagged'>('all');
const selectedPartFilter = ref<number | null>(null);
const collapsedTranscripts = ref<Record<number, boolean>>({});
const copiedSummary = ref(false);
const reportingQuestionId = ref<number | null>(null);
const reportReason = ref('wrong_answer');
const reportMessage = ref('');
const reportSubmitting = ref(false);
const reportedQuestions = ref<Record<number, boolean>>({});
const reviewAudioEl = ref<HTMLAudioElement | null>(null);
const segmentStopSec = ref<number | null>(null);

function readCsrfToken(): string {
    if (typeof document === 'undefined') return '';
    return document.querySelector<HTMLMetaElement>('meta[name="csrf-token"]')?.content ?? '';
}

function openReportBox(qId: number) {
    if (reportingQuestionId.value === qId) {
        reportingQuestionId.value = null;
        return;
    }
    reportingQuestionId.value = qId;
    reportReason.value = 'wrong_answer';
    reportMessage.value = '';
}

async function submitQuestionReport(qId: number) {
    if (reportSubmitting.value) return;
    reportSubmitting.value = true;
    try {
        const res = await fetch(`/questions/${qId}/report`, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
                Accept: 'application/json',
                'X-CSRF-TOKEN': readCsrfToken(),
            },
            body: JSON.stringify({
                reason: reportReason.value,
                message: reportMessage.value.trim() || null,
            }),
        });
        if (res.ok) {
            reportedQuestions.value[qId] = true;
            reportingQuestionId.value = null;
            reportMessage.value = '';
        }
    } finally {
        reportSubmitting.value = false;
    }
}

const availableParts = computed(() => {
    const set = new Set<number>(props.questions.map((q) => q.part));
    return [1, 2, 3, 4, 5, 6, 7].filter((p) => set.has(p));
});

const weakParts = computed(() =>
    (props.attempt.part_breakdown ?? [])
        .filter((pb) => pb.accuracy_percent < 75)
        .map((pb) => pb.part),
);

const groupsById = computed(() => {
    const map: Record<number, ReviewGroupDto> = {};
    for (const g of props.groups) map[g.id] = g;
    return map;
});

const filteredQuestions = computed(() =>
    props.questions.filter((q) => {
        if (selectedPartFilter.value !== null && q.part !== selectedPartFilter.value) return false;
        const ans = props.answers[String(q.id)];
        if (filterMode.value === 'wrong') return Boolean(ans?.selected_option) && !ans?.is_correct;
        if (filterMode.value === 'unanswered') return !ans?.selected_option;
        if (filterMode.value === 'flagged') return Boolean(ans?.is_flagged);
        return true;
    }),
);

function startWeakPartsDrill() {
    if (!weakParts.value.length) return;
    router.post(`/de-thi-toeic/${props.test.slug}/start`, {
        mode: 'practice',
        selected_parts: weakParts.value,
        time_limit_minutes: null,
    });
}

async function copyScoreSummary() {
    const scoreLine =
        props.attempt.total_score !== null
            ? `Tổng điểm: ${props.attempt.total_score}/990 (Listening ${props.attempt.listening_score} · Reading ${props.attempt.reading_score})`
            : `Độ chính xác: ${props.attempt.accuracy_percent ?? 0}% (${(props.attempt.listening_correct ?? 0) + (props.attempt.reading_correct ?? 0)}/${props.attempt.total_questions_assigned} câu đúng)`;
    const url = typeof window !== 'undefined' ? `${window.location.origin}/de-thi-toeic/${props.test.slug}` : '';
    const text = `Vừa hoàn thành ${props.test.title} trên Lexis TOEIC!\n${scoreLine}\nThi thử miễn phí tại: ${url}`;
    try {
        await navigator.clipboard.writeText(text);
        copiedSummary.value = true;
        setTimeout(() => {
            copiedSummary.value = false;
        }, 2500);
    } catch {
        // Ignore clipboard errors on non-HTTPS origins
    }
}

function splitBlanks(text: string): Array<{ isBlank: boolean; text: string }> {
    return text.split(/(_{3,})/).map((part) => ({
        isBlank: /^_{3,}$/.test(part),
        text: part,
    }));
}

function formatSpent(sec: number): string {
    const m = Math.floor(sec / 60);
    const s = sec % 60;
    return `${m} phút ${s} giây`;
}

const DISTRACTOR_SPLIT_RE =
    /(?:(?<=[.;])|(?<=,))\s+(?=(?:\([A-D]\)(?:\s*(?:,|và)\s*\([A-D]\))*\s+(?:sai|bẫy|lặp|nhắc|trả lời|không|chưa|chỉ|nói|nêu|mô tả|mâu thuẫn|lệch|nhầm|dùng|bị|là|có|đổi|đang|ngược|khác|trùng|tự|gần âm|vì|đưa ra|đề cập|mang nghĩa)))/i;

function parseExplanation(raw: string): { main: string; distractors: Array<{ tag: string; detail: string }> } {
    const parts = raw
        .trim()
        .split(DISTRACTOR_SPLIT_RE)
        .map((p) => p.trim().replace(/[,;]+$/, '').trim())
        .filter(Boolean);

    if (parts.length <= 1) {
        return { main: raw.trim(), distractors: [] };
    }

    const [main, ...rest] = parts;
    const distractors = rest.map((line) => {
        const m = line.match(/^(\([A-D]\)(?:\s*(?:,|và)\s*\([A-D]\))*)\s+(.+)$/i);
        if (m) {
            return { tag: m[1], detail: m[2] };
        }
        return { tag: '', detail: line };
    });

    return { main, distractors };
}

function playCue(q: ReviewQuestionDto) {
    const g = q.group_id ? groupsById.value[q.group_id] : null;
    const clipUrl = q.audio_url || g?.audio_url || null;
    const src = clipUrl || props.test.full_audio_url;
    if (!src || !reviewAudioEl.value) return;

    if (!reviewAudioEl.value.src.endsWith(src)) {
        reviewAudioEl.value.src = src;
    }

    if (clipUrl) {
        reviewAudioEl.value.currentTime = 0;
        segmentStopSec.value = null;
    } else {
        const startMs = q.audio_start_ms ?? g?.audio_start_ms ?? 0;
        const endMs = q.audio_end_ms ?? g?.audio_end_ms ?? null;
        reviewAudioEl.value.currentTime = startMs / 1000;
        segmentStopSec.value = endMs ? endMs / 1000 : null;
    }
    void reviewAudioEl.value.play().catch(() => {});
}

function handleAudioTick() {
    if (!reviewAudioEl.value || segmentStopSec.value === null) return;
    if (reviewAudioEl.value.currentTime >= segmentStopSec.value) {
        reviewAudioEl.value.pause();
        segmentStopSec.value = null;
    }
}
</script>

<template>
    <PublicLayout>
        <audio ref="reviewAudioEl" class="hidden" @timeupdate="handleAudioTick" />

        <!-- Score Certificate Header -->
        <section class="bg-paper-grid border-b-[1.5px] border-[#14231F]">
            <div class="mx-auto max-w-6xl px-4 sm:px-6 py-10 space-y-6">
                <!-- Guest Save Banner -->
                <div
                    v-if="isGuestAttempt"
                    class="p-4 bg-[#FBF2DE] border-[1.5px] border-[#C98A1A] rounded-[4px] flex flex-col sm:flex-row sm:items-center justify-between gap-3"
                >
                    <div class="flex items-center gap-2.5 text-sm">
                        <Sparkles class="w-4 h-4 text-[#C84B28] shrink-0" />
                        <span>
                            Bạn đang xem kết quả ở chế độ <strong>Khách</strong>. Đăng ký miễn phí để lưu vĩnh viễn bài
                            thi này vào hồ sơ tiến độ!
                        </span>
                    </div>
                    <Link href="/register" class="btn-stamp btn-stamp-primary px-4 py-1.5 text-xs shrink-0">
                        Lưu vào tài khoản
                    </Link>
                </div>

                <!-- Score Certificate Card -->
                <div
                    class="grid grid-cols-1 lg:grid-cols-12 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] shadow-[6px_6px_0_#14231F] overflow-hidden"
                >
                    <div class="lg:col-span-5 bg-[#14231F] text-[#F7F4EE] p-6 sm:p-8 flex flex-col justify-between gap-5">
                        <div class="flex items-center justify-between text-xs font-bold text-[#C9C1B2]">
                            <span>Phiếu kết quả · {{ attempt.mode === 'full' ? 'Full Test' : 'Luyện tập' }}</span>
                            <Award class="w-5 h-5 text-[#C98A1A]" />
                        </div>

                        <div v-if="attempt.total_score !== null">
                            <div class="font-serif text-6xl font-extrabold tracking-tight tabular-nums">
                                {{ attempt.total_score }}
                                <span class="text-xl font-sans text-[#A6B3AD] font-semibold">/ 990</span>
                            </div>
                            <div class="mt-4 grid grid-cols-2 gap-3 text-xs tabular-nums">
                                <div class="p-2.5 rounded-[3px] bg-white/8 border border-white/15">
                                    <div class="font-bold text-[#A6B3AD]">Listening</div>
                                    <div class="text-xl font-extrabold text-[#4ADE80]">{{ attempt.listening_score }}</div>
                                    <div class="text-xs font-semibold text-[#C9C1B2]">{{ attempt.listening_correct }} / 100 đúng</div>
                                </div>
                                <div class="p-2.5 rounded-[3px] bg-white/8 border border-white/15">
                                    <div class="font-bold text-[#A6B3AD]">Reading</div>
                                    <div class="text-xl font-extrabold text-[#FB923C]">{{ attempt.reading_score }}</div>
                                    <div class="text-xs font-semibold text-[#C9C1B2]">{{ attempt.reading_correct }} / 100 đúng</div>
                                </div>
                            </div>
                        </div>

                        <div v-else>
                            <div class="font-serif text-5xl font-extrabold tabular-nums text-[#4ADE80]">
                                {{ attempt.accuracy_percent ?? 0 }}%
                            </div>
                            <p class="text-xs font-bold tabular-nums text-[#C9C1B2] mt-2">
                                Chế độ luyện tập · {{ (attempt.listening_correct ?? 0) + (attempt.reading_correct ?? 0) }} /
                                {{ attempt.total_questions_assigned }} câu đúng
                            </p>
                        </div>

                        <div class="flex flex-wrap items-center justify-between gap-2 pt-3 border-t border-white/15 text-xs font-bold tabular-nums text-[#C9C1B2]">
                            <span class="flex items-center gap-1.5">
                                <Clock class="w-3.5 h-3.5" />
                                {{ formatSpent(attempt.time_spent_seconds) }}
                            </span>
                            <div class="flex items-center gap-3">
                                <button
                                    type="button"
                                    class="text-[#FBF2DE] hover:text-white flex items-center gap-1 cursor-pointer"
                                    @click="copyScoreSummary"
                                >
                                    <Check v-if="copiedSummary" class="w-3.5 h-3.5 text-[#4ADE80]" />
                                    <Copy v-else class="w-3.5 h-3.5" />
                                    {{ copiedSummary ? 'Đã sao chép' : 'Chia sẻ điểm' }}
                                </button>
                                <Link :href="`/de-thi-toeic/${test.slug}`" class="text-[#FBF2DE] underline flex items-center gap-1">
                                    <RotateCcw class="w-3.5 h-3.5" /> Làm lại
                                </Link>
                            </div>
                        </div>
                    </div>

                    <!-- Part Breakdown & Skill Diagnosis -->
                    <div class="lg:col-span-7 p-6 sm:p-8 space-y-6">
                        <div>
                            <h1 class="font-serif text-2xl font-bold text-[#14231F]">{{ test.title }}</h1>
                            <p class="text-xs font-bold tabular-nums text-[#34443E] mt-1">
                                Đã trả lời {{ attempt.answered_count }} / {{ attempt.total_questions_assigned }} câu
                            </p>
                        </div>

                        <!-- Part Breakdown Bars -->
                        <div v-if="attempt.part_breakdown?.length" class="space-y-2.5">
                            <h2 class="text-xs font-extrabold tracking-normal text-[#14231F]">
                                Tỷ lệ chính xác theo từng Part
                            </h2>
                            <div
                                v-for="pb in attempt.part_breakdown"
                                :key="pb.part"
                                class="grid grid-cols-12 items-center gap-3 text-xs tabular-nums"
                            >
                                <span class="col-span-2 font-extrabold">Part {{ pb.part }}</span>
                                <div class="col-span-7 h-2.5 bg-[#EFEAE0] border border-[#DBD3C5] rounded-[2px] overflow-hidden">
                                    <div
                                        class="h-full transition-all"
                                        :class="pb.accuracy_percent >= 75 ? 'bg-[#156153]' : pb.accuracy_percent >= 50 ? 'bg-[#C98A1A]' : 'bg-[#C84B28]'"
                                        :style="{ width: `${pb.accuracy_percent}%` }"
                                    />
                                </div>
                                <span class="col-span-3 text-right font-bold">
                                    {{ pb.correct }}/{{ pb.total }} ({{ pb.accuracy_percent }}%)
                                </span>
                            </div>
                        </div>

                        <!-- Weakness Diagnosis & Targeted Re-Practice CTA -->
                        <div v-if="skillWeaknesses.length || weakParts.length" class="pt-4 border-t border-[#DBD3C5] space-y-3">
                            <div v-if="skillWeaknesses.length" class="space-y-2">
                                <h2 class="text-xs font-extrabold tracking-normal text-[#C84B28]">
                                    Dạng câu cần ưu tiên ôn lại
                                </h2>
                                <div class="flex flex-wrap gap-2">
                                    <span
                                        v-for="sw in skillWeaknesses"
                                        :key="sw.tag"
                                        class="px-2.5 py-1 rounded-[3px] border text-xs font-semibold tabular-nums"
                                        :class="
                                            sw.accuracy_percent < 60
                                                ? 'bg-[#C84B28]/10 border-[#C84B28]/40 text-[#A63A1B]'
                                                : 'bg-[#F7F4EE] border-[#DBD3C5] text-[#34443E]'
                                        "
                                    >
                                        {{ sw.tag.replaceAll('_', ' ') }}: <strong>{{ sw.correct }}/{{ sw.total }}</strong>
                                    </span>
                                </div>
                            </div>

                            <div
                                v-if="weakParts.length"
                                class="p-3.5 rounded-[4px] bg-[#E0F0EB] border border-[#11574A]/40 flex flex-col sm:flex-row sm:items-center justify-between gap-3"
                            >
                                <div class="text-xs sm:text-sm font-semibold text-[#111E1A]">
                                    Ôn tập trung vào
                                    <strong class="text-[#11574A]">
                                        {{ weakParts.map((p) => `Part ${p}`).join(', ') }}
                                    </strong>
                                    (đang dưới 75%) để kéo điểm nhanh nhất.
                                </div>
                                <button
                                    type="button"
                                    class="btn-stamp btn-stamp-teal px-3.5 py-1.5 text-xs shrink-0 self-start sm:self-auto"
                                    @click="startWeakPartsDrill"
                                >
                                    <Play class="w-3.5 h-3.5 fill-current" />
                                    Luyện ngay Part yếu
                                </button>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>

        <!-- Detailed Review Workbench -->
        <section class="mx-auto max-w-5xl px-4 sm:px-6 pt-10 space-y-6">
            <div class="space-y-3 pb-4 border-b-[1.5px] border-[#14231F]">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <h2 class="font-serif text-2xl font-bold">Xem chi tiết đáp án, Transcript &amp; Giải thích</h2>
                    <div class="flex flex-wrap gap-1.5">
                        <button
                            v-for="tab in [
                                { id: 'all', label: `Tất cả (${questions.length})` },
                                { id: 'wrong', label: 'Làm sai' },
                                { id: 'unanswered', label: 'Bỏ trống' },
                                { id: 'flagged', label: 'Đã cắm cờ' },
                            ]"
                            :key="tab.id"
                            type="button"
                            class="px-3 py-1.5 rounded-[3px] text-xs font-bold border cursor-pointer"
                            :class="
                                filterMode === tab.id
                                    ? 'bg-[#14231F] text-[#FFFDF9] border-[#14231F]'
                                    : 'bg-[#FFFDF9] text-[#34443E] border-[#DBD3C5] hover:border-[#14231F]'
                            "
                            @click="filterMode = tab.id as typeof filterMode"
                        >
                            {{ tab.label }}
                        </button>
                    </div>
                </div>

                <!-- Per-Part Quick Filter Strip -->
                <div v-if="availableParts.length > 1" class="flex flex-wrap items-center gap-1.5">
                    <button
                        type="button"
                        class="px-2.5 py-1 rounded-[3px] text-xs font-bold border cursor-pointer"
                        :class="
                            selectedPartFilter === null
                                ? 'bg-[#11574A] text-[#FFFDF9] border-[#11574A]'
                                : 'bg-[#F7F4EE] text-[#34443E] border-[#DBD3C5] hover:border-[#14231F]'
                        "
                        @click="selectedPartFilter = null"
                    >
                        Tất cả Part
                    </button>
                    <button
                        v-for="p in availableParts"
                        :key="p"
                        type="button"
                        class="px-2.5 py-1 rounded-[3px] text-xs font-bold tabular-nums border cursor-pointer"
                        :class="
                            selectedPartFilter === p
                                ? 'bg-[#11574A] text-[#FFFDF9] border-[#11574A]'
                                : 'bg-[#F7F4EE] text-[#34443E] border-[#DBD3C5] hover:border-[#14231F]'
                        "
                        @click="selectedPartFilter = p"
                    >
                        Part {{ p }}
                    </button>
                </div>
            </div>

            <div
                v-if="!filteredQuestions.length"
                class="p-8 bg-[#FFFDF9] border border-dashed border-[#14231F] rounded-[5px] text-center text-sm font-semibold text-[#34443E]"
            >
                Không có câu nào khớp bộ lọc hiện tại.
            </div>

            <div class="space-y-5">
                <article
                    v-for="q in filteredQuestions"
                    :key="q.id"
                    class="bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] p-5 sm:p-6 space-y-4"
                >
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <div class="flex items-center gap-2.5">
                            <span class="px-2.5 py-0.5 rounded-[3px] bg-[#14231F] text-[#FFFDF9] text-xs font-extrabold tabular-nums">
                                Câu {{ String(q.question_number).padStart(3, '0') }} · Part {{ q.part }}
                            </span>
                            <span
                                v-if="answers[String(q.id)]?.is_correct"
                                class="inline-flex items-center gap-1 text-xs font-extrabold text-[#156153]"
                            >
                                <CheckCircle2 class="w-4 h-4" /> Chính xác
                            </span>
                            <span
                                v-else
                                class="inline-flex items-center gap-1 text-xs font-extrabold text-[#C84B28]"
                            >
                                <XCircle class="w-4 h-4" />
                                {{
                                    answers[String(q.id)]?.selected_option
                                        ? `Chọn (${answers[String(q.id)]?.selected_option}) · Đáp án (${q.correct_option})`
                                        : `Bỏ trống · Đáp án (${q.correct_option})`
                                }}
                            </span>
                            <Flag
                                v-if="answers[String(q.id)]?.is_flagged"
                                class="w-3.5 h-3.5 text-[#C98A1A] fill-current"
                            />
                        </div>

                        <div class="flex items-center gap-2">
                            <button
                                v-if="q.part <= 4 && (q.audio_url || test.full_audio_url)"
                                type="button"
                                class="px-2.5 py-1 rounded-[3px] border border-[#156153] bg-[#E3F1ED] text-[#156153] text-xs font-bold flex items-center gap-1 cursor-pointer"
                                @click="playCue(q)"
                            >
                                <Volume2 class="w-3.5 h-3.5" /> Nghe lại câu này
                            </button>
                            <span
                                v-if="reportedQuestions[q.id]"
                                class="inline-flex items-center gap-1 px-2.5 py-1 rounded-[3px] bg-[#E0F0EB] text-[#11574A] text-xs font-bold"
                            >
                                <Check class="w-3.5 h-3.5" /> Đã gửi báo lỗi
                            </span>
                            <button
                                v-else
                                type="button"
                                class="px-2.5 py-1 rounded-[3px] border border-[#DBD3C5] bg-[#F7F4EE] hover:border-[#C84B28] text-[#34443E] hover:text-[#C84B28] text-xs font-bold flex items-center gap-1 cursor-pointer transition-colors"
                                @click="openReportBox(q.id)"
                            >
                                <AlertTriangle class="w-3.5 h-3.5" /> Báo lỗi
                            </button>
                        </div>
                    </div>

                    <!-- Inline Question Report Form -->
                    <form
                        v-if="reportingQuestionId === q.id"
                        class="p-3.5 rounded-[4px] bg-[#FBF0D6] border border-[#C84B28]/60 space-y-2.5"
                        @submit.prevent="submitQuestionReport(q.id)"
                    >
                        <div class="text-xs font-extrabold text-[#111E1A]">
                            Góp ý / Báo lỗi Câu {{ q.question_number }}
                        </div>
                        <div class="grid grid-cols-1 sm:grid-cols-3 gap-2">
                            <select
                                v-model="reportReason"
                                class="px-2.5 py-1.5 text-xs font-bold bg-[#FFFDF9] border border-[#111E1A] rounded-[4px]"
                            >
                                <option value="wrong_answer">Sai đáp án</option>
                                <option value="audio_issue">Lỗi file nghe / transcript</option>
                                <option value="typo">Lỗi chính tả / hiển thị</option>
                                <option value="explanation">Giải thích chưa rõ</option>
                                <option value="other">Góp ý khác</option>
                            </select>
                            <input
                                v-model="reportMessage"
                                type="text"
                                maxlength="500"
                                placeholder="Mô tả ngắn vấn đề bạn thấy (tùy chọn)..."
                                class="sm:col-span-2 px-3 py-1.5 text-xs bg-[#FFFDF9] border border-[#CFC6B6] rounded-[4px]"
                            />
                        </div>
                        <div class="flex items-center gap-2">
                            <button
                                type="submit"
                                :disabled="reportSubmitting"
                                class="btn-stamp btn-stamp-primary px-3 py-1 text-xs"
                            >
                                <Send class="w-3 h-3" />
                                {{ reportSubmitting ? 'Đang gửi...' : 'Gửi báo lỗi' }}
                            </button>
                            <button
                                type="button"
                                class="px-2.5 py-1 text-xs font-bold text-[#34443E] cursor-pointer"
                                @click="reportingQuestionId = null"
                            >
                                Hủy
                            </button>
                        </div>
                    </form>

                    <!-- Group Passage Preview if present -->
                    <PassageRenderer
                        v-if="q.group_id && groupsById[q.group_id]?.passages?.length"
                        :passages="groupsById[q.group_id].passages"
                    />

                    <img
                        v-if="q.image_url"
                        :src="q.image_url"
                        :alt="`Tranh câu ${q.question_number}`"
                        class="max-h-64 rounded-[4px] border border-[#DBD3C5]"
                    />

                    <p v-if="q.content" class="font-semibold text-[15px] leading-relaxed">
                        <template v-for="(seg, idx) in splitBlanks(q.content)" :key="idx">
                            <span v-if="seg.isBlank" class="exam-blank" aria-label="chỗ trống" />
                            <template v-else>{{ seg.text }}</template>
                        </template>
                    </p>

                    <!-- Options Diff -->
                    <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
                        <div
                            v-for="key in q.part === 2 ? ['A', 'B', 'C'] : ['A', 'B', 'C', 'D']"
                            :key="key"
                            class="px-3 py-2 rounded-[4px] border flex items-center gap-2.5 text-sm"
                            :class="
                                key === q.correct_option
                                    ? 'bg-[#E3F1ED] border-[#156153] font-semibold'
                                    : answers[String(q.id)]?.selected_option === key
                                      ? 'bg-[#C84B28]/10 border-[#C84B28] text-[#A63A1B]'
                                      : 'bg-[#F7F4EE] border-[#DBD3C5] text-[#34443E]'
                            "
                        >
                            <span
                                class="omr-bubble !w-7 !h-7 !text-xs"
                                :class="
                                    key === q.correct_option
                                        ? 'omr-bubble-correct'
                                        : answers[String(q.id)]?.selected_option === key
                                          ? 'omr-bubble-wrong'
                                          : ''
                                "
                            >
                                {{ key }}
                            </span>
                            <span>{{ q.options?.[key] || `Phương án (${key})` }}</span>
                        </div>
                    </div>

                    <!-- Transcript Collapsible -->
                    <div
                        v-if="q.transcript || (q.group_id && groupsById[q.group_id]?.transcript)"
                        class="border border-[#DBD3C5] rounded-[4px] overflow-hidden"
                    >
                        <button
                            type="button"
                            class="w-full px-3.5 py-2 bg-[#EFEAE0] text-left text-xs font-extrabold flex items-center justify-between cursor-pointer"
                            @click="collapsedTranscripts[q.id] = !collapsedTranscripts[q.id]"
                        >
                            <span class="flex items-center gap-1.5">
                                <Headphones class="w-3.5 h-3.5 text-[#156153]" />
                                Transcript (Lời thoại tiếng Anh)
                            </span>
                            <ChevronUp v-if="!collapsedTranscripts[q.id]" class="w-4 h-4" />
                            <ChevronDown v-else class="w-4 h-4" />
                        </button>
                        <pre
                            v-if="!collapsedTranscripts[q.id]"
                            class="p-4 text-xs sm:text-sm font-sans font-medium whitespace-pre-wrap leading-relaxed bg-[#FFFDF9] text-[#14231F]"
                        >{{ q.transcript || groupsById[q.group_id!]?.transcript }}</pre>
                    </div>

                    <!-- Vietnamese Explanation -->
                    <div
                        v-if="q.explanation"
                        class="p-4 rounded-[4px] bg-[#F7F4EE] border-l-4 border-[#156153] text-sm leading-relaxed space-y-2"
                    >
                        <div class="text-xs font-extrabold text-[#156153] flex items-center gap-1.5">
                            <BookOpen class="w-3.5 h-3.5" /> Giải thích chi tiết
                        </div>
                        <p class="font-medium text-[#111E1A]">{{ parseExplanation(q.explanation).main }}</p>
                        <ul
                            v-if="parseExplanation(q.explanation).distractors.length"
                            class="space-y-1.5 pt-1 border-t border-[#DBD3C5]/80"
                        >
                            <li
                                v-for="(item, idx) in parseExplanation(q.explanation).distractors"
                                :key="idx"
                                class="flex items-start gap-2 text-xs sm:text-sm text-[#34443E]"
                            >
                                <span
                                    v-if="item.tag"
                                    class="shrink-0 mt-0.5 px-1.5 py-0.5 rounded-[3px] bg-[#C84B28]/10 border border-[#C84B28]/35 text-[#A63A1B] text-xs font-extrabold leading-none"
                                >
                                    {{ item.tag }}
                                </span>
                                <span>{{ item.detail }}</span>
                            </li>
                        </ul>
                    </div>
                </article>
            </div>
        </section>
    </PublicLayout>
</template>
