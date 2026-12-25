<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import {
    AlertTriangle,
    ArrowLeft,
    ArrowRight,
    Check,
    Clock,
    Cloud,
    CloudOff,
    Flag,
    Grid3X3,
    Headphones,
    Send,
    X,
} from 'lucide-vue-next';
import { computed, onBeforeUnmount, onMounted, reactive, ref } from 'vue';
import BrandLogo from '@/components/BrandLogo.vue';
import AudioPlayerBar from '@/components/exam/AudioPlayerBar.vue';
import PassageRenderer from '@/components/exam/PassageRenderer.vue';
import QuestionCard from '@/components/exam/QuestionCard.vue';
import type { ExamGroupDto, ExamQuestionDto, SavedAnswerState } from '@/types/toeic';

const props = defineProps<{
    attempt: {
        id: number;
        mode: 'full' | 'practice';
        selected_parts: number[];
        started_at: string;
        expires_at: string | null;
        server_now: string;
        audio_position_ms: number;
        time_limit_seconds: number | null;
    };
    test: {
        id: number;
        title: string;
        slug: string;
        full_audio_url: string | null;
        full_audio_duration_ms: number | null;
    };
    groups: ExamGroupDto[];
    questions: ExamQuestionDto[];
    savedAnswers: Record<string, SavedAnswerState>;
}>();

const audioRef = ref<InstanceType<typeof AudioPlayerBar> | null>(null);
const canvasRef = ref<HTMLElement | null>(null);
const activePart = ref<number>(props.attempt.selected_parts[0] ?? props.questions[0]?.part ?? 1);
const showStartGate = ref<boolean>(props.attempt.mode === 'full' && Boolean(props.test.full_audio_url));
const showSubmitModal = ref(false);
const showMobileNav = ref(false);
const isSubmitting = ref(false);

// Reactive answer state keyed by question_id
const answers = reactive<Record<number, SavedAnswerState>>({});
for (const q of props.questions) {
    const existing = props.savedAnswers[String(q.id)];
    answers[q.id] = {
        selected_option: existing?.selected_option ?? null,
        is_flagged: existing?.is_flagged ?? false,
    };
}

const dirtyIds = new Set<number>();
const latestAudioMs = ref(props.attempt.audio_position_ms || 0);
const saveState = ref<'idle' | 'saving' | 'saved' | 'offline'>('saved');
const lastSavedLabel = ref('Sẵn sàng');
const draftStorageKey = `banthi_draft_${props.attempt.id}`;

// Server-synced countdown clock
const remainingSeconds = ref<number | null>(null);
let clockOffsetMs = 0;
let timerInterval: ReturnType<typeof setInterval> | null = null;
let autosaveTimeout: ReturnType<typeof setTimeout> | null = null;

function readCsrfToken(): string {
    if (typeof document === 'undefined') return '';
    return document.querySelector<HTMLMetaElement>('meta[name="csrf-token"]')?.content ?? '';
}

const availableParts = computed(() => {
    const set = new Set<number>(props.questions.map((q) => q.part));
    return [1, 2, 3, 4, 5, 6, 7].filter((p) => set.has(p));
});

const currentPartIdx = computed(() => availableParts.value.indexOf(activePart.value));
const prevPart = computed(() =>
    currentPartIdx.value > 0 ? availableParts.value[currentPartIdx.value - 1] : null,
);
const nextPart = computed(() =>
    currentPartIdx.value >= 0 && currentPartIdx.value < availableParts.value.length - 1
        ? availableParts.value[currentPartIdx.value + 1]
        : null,
);

function switchPart(part: number) {
    activePart.value = part;
    canvasRef.value?.scrollTo({ top: 0, behavior: 'smooth' });
}

const questionsByPart = computed(() => {
    const map: Record<number, ExamQuestionDto[]> = {};
    for (const q of props.questions) {
        (map[q.part] ??= []).push(q);
    }
    return map;
});

const groupsByPart = computed(() => {
    const map: Record<number, ExamGroupDto[]> = {};
    for (const g of props.groups) {
        (map[g.part] ??= []).push(g);
    }
    return map;
});

const currentPartQuestions = computed(() => questionsByPart.value[activePart.value] ?? []);
const currentPartGroups = computed(() => groupsByPart.value[activePart.value] ?? []);
const isSplitPart = computed(() => [3, 4, 6, 7].includes(activePart.value) && currentPartGroups.value.length > 0);

const answersByNumber = computed(() => {
    const map: Record<number, SavedAnswerState | undefined> = {};
    for (const q of props.questions) {
        map[q.question_number] = answers[q.id];
    }
    return map;
});

const answeredCount = computed(() =>
    props.questions.reduce((acc, q) => acc + (answers[q.id]?.selected_option ? 1 : 0), 0),
);
const flaggedCount = computed(() =>
    props.questions.reduce((acc, q) => acc + (answers[q.id]?.is_flagged ? 1 : 0), 0),
);
const unansweredCount = computed(() => props.questions.length - answeredCount.value);

const formattedClock = computed(() => {
    if (remainingSeconds.value === null) return 'Tự do';
    const total = Math.max(0, remainingSeconds.value);
    const h = Math.floor(total / 3600);
    const m = Math.floor((total % 3600) / 60);
    const s = total % 60;
    if (h > 0) {
        return `${String(h).padStart(2, '0')}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
    }
    return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
});

const isTimeLow = computed(() => remainingSeconds.value !== null && remainingSeconds.value <= 300);

function groupQuestions(groupId: number): ExamQuestionDto[] {
    return currentPartQuestions.value.filter((q) => q.group_id === groupId);
}

function partAnsweredCount(part: number): number {
    return (questionsByPart.value[part] ?? []).filter((q) => Boolean(answers[q.id]?.selected_option)).length;
}

function writeLocalDraft() {
    if (typeof window === 'undefined') return;
    try {
        window.localStorage.setItem(
            draftStorageKey,
            JSON.stringify({
                updated_at: Date.now(),
                audio_position_ms: latestAudioMs.value,
                answers,
            }),
        );
    } catch {
        // Ignore storage quota errors
    }
}

function scheduleAutosave() {
    writeLocalDraft();
    if (autosaveTimeout) clearTimeout(autosaveTimeout);
    autosaveTimeout = setTimeout(() => {
        void flushProgress(false);
    }, 1500);
}

async function flushProgress(keepalive: boolean) {
    if (dirtyIds.size === 0 && !keepalive) return;
    const batchIds = Array.from(dirtyIds);
    const payload = {
        answers: batchIds.map((qid) => ({
            question_id: qid,
            selected_option: answers[qid]?.selected_option ?? null,
            is_flagged: answers[qid]?.is_flagged ?? false,
        })),
        audio_position_ms: latestAudioMs.value,
    };

    if (batchIds.length === 0 && latestAudioMs.value === props.attempt.audio_position_ms) return;

    saveState.value = 'saving';
    try {
        const res = await fetch(`/attempts/${props.attempt.id}/progress`, {
            method: 'PATCH',
            keepalive,
            headers: {
                'Content-Type': 'application/json',
                Accept: 'application/json',
                'X-CSRF-TOKEN': readCsrfToken(),
            },
            body: JSON.stringify(payload),
        });
        if (res.ok) {
            batchIds.forEach((id) => dirtyIds.delete(id));
            saveState.value = 'saved';
            const now = new Date();
            lastSavedLabel.value = `${String(now.getHours()).padStart(2, '0')}:${String(now.getMinutes()).padStart(2, '0')}`;
        } else {
            saveState.value = 'offline';
        }
    } catch {
        saveState.value = 'offline';
    }
}

function handleSelectOption(questionId: number, opt: 'A' | 'B' | 'C' | 'D') {
    answers[questionId].selected_option = opt;
    dirtyIds.add(questionId);
    scheduleAutosave();
}

function handleToggleFlag(questionId: number) {
    answers[questionId].is_flagged = !answers[questionId].is_flagged;
    dirtyIds.add(questionId);
    scheduleAutosave();
}

function handleAudioPosition(ms: number) {
    latestAudioMs.value = ms;
    writeLocalDraft();
    void flushProgress(false);
}

function handlePlayQuestionAudio(q: ExamQuestionDto) {
    audioRef.value?.playSegment(q.audio_url, q.audio_start_ms, q.audio_end_ms);
}

function jumpToQuestion(q: ExamQuestionDto) {
    activePart.value = q.part;
    showMobileNav.value = false;
    setTimeout(() => {
        document.getElementById(`q-card-${q.question_number}`)?.scrollIntoView({
            behavior: 'smooth',
            block: 'center',
        });
    }, 60);
}

function jumpByNumber(qNum: number) {
    const found = props.questions.find((q) => q.question_number === qNum);
    if (found) jumpToQuestion(found);
}

function unlockAndBegin() {
    showStartGate.value = false;
    audioRef.value?.startFromSavedPosition();
}

function confirmSubmit() {
    if (isSubmitting.value) return;
    isSubmitting.value = true;
    showSubmitModal.value = false;

    const allAnswers = props.questions.map((q) => ({
        question_id: q.id,
        selected_option: answers[q.id]?.selected_option ?? null,
        is_flagged: answers[q.id]?.is_flagged ?? false,
    }));

    if (typeof window !== 'undefined') {
        window.localStorage.removeItem(draftStorageKey);
    }

    router.post(
        `/attempts/${props.attempt.id}/submit`,
        {
            answers: allAnswers,
            audio_position_ms: latestAudioMs.value,
        },
        {
            onFinish: () => {
                isSubmitting.value = false;
            },
        },
    );
}

function handlePageHide() {
    if (dirtyIds.size > 0) {
        void flushProgress(true);
    }
}

function handleBeforeUnload(event: BeforeUnloadEvent) {
    if (!isSubmitting.value && dirtyIds.size > 0) {
        event.preventDefault();
        event.returnValue = '';
    }
}

onMounted(() => {
    // Restore any fresher offline localStorage draft
    try {
        const raw = window.localStorage.getItem(draftStorageKey);
        if (raw) {
            const parsed = JSON.parse(raw) as { answers?: Record<string, SavedAnswerState> };
            if (parsed.answers) {
                for (const q of props.questions) {
                    const local = parsed.answers[String(q.id)];
                    if (local && !answers[q.id].selected_option && local.selected_option) {
                        answers[q.id] = { ...local };
                        dirtyIds.add(q.id);
                    }
                }
                if (dirtyIds.size > 0) void flushProgress(false);
            }
        }
    } catch {
        // Ignore corrupt draft
    }

    // Initialize server-synced countdown timer
    if (props.attempt.expires_at) {
        clockOffsetMs = Date.parse(props.attempt.server_now) - Date.now();
        const tick = () => {
            const remMs = Date.parse(props.attempt.expires_at!) - (Date.now() + clockOffsetMs);
            remainingSeconds.value = Math.max(0, Math.floor(remMs / 1000));
            if (remMs <= 0 && !isSubmitting.value) {
                if (timerInterval) clearInterval(timerInterval);
                confirmSubmit();
            }
        };
        tick();
        timerInterval = setInterval(tick, 1000);
    }

    window.addEventListener('pagehide', handlePageHide);
    window.addEventListener('beforeunload', handleBeforeUnload);
});

onBeforeUnmount(() => {
    if (timerInterval) clearInterval(timerInterval);
    if (autosaveTimeout) clearTimeout(autosaveTimeout);
    window.removeEventListener('pagehide', handlePageHide);
    window.removeEventListener('beforeunload', handleBeforeUnload);
});
</script>

<template>
    <div class="h-screen flex flex-col bg-[#F7F4EE] text-[#14231F] overflow-hidden">
        <!-- Fixed Exam Top Bar -->
        <header class="shrink-0 bg-[#FFFDF9] border-b-[1.5px] border-[#14231F] px-3 sm:px-5 h-14 flex items-center justify-between gap-3">
            <div class="flex items-center gap-3 min-w-0">
                <Link
                    :href="`/de-thi-toeic/${test.slug}`"
                    class="shrink-0"
                    title="Về trang đề thi"
                >
                    <BrandLogo size="sm" compact />
                </Link>
                <div class="min-w-0 hidden sm:block">
                    <div class="font-serif text-sm font-bold truncate max-w-[240px] lg:max-w-[340px]">
                        {{ test.title }}
                    </div>
                    <div class="text-xs font-bold tabular-nums text-[#34443E]">
                        {{ attempt.mode === 'full' ? 'Full Test chuẩn 120p' : 'Chế độ luyện tập' }} · {{ answeredCount }}/{{ questions.length }} câu
                    </div>
                </div>
            </div>

            <!-- Part Switcher Tabs -->
            <div class="hidden xl:flex items-center gap-1">
                <button
                    v-for="p in availableParts"
                    :key="p"
                    type="button"
                    class="px-2.5 py-1 rounded-[3px] text-xs font-bold tabular-nums border transition-colors cursor-pointer"
                    :class="
                        activePart === p
                            ? 'bg-[#14231F] text-[#FFFDF9] border-[#14231F]'
                            : 'bg-[#F7F4EE] text-[#34443E] border-[#DBD3C5] hover:border-[#14231F]'
                    "
                    @click="activePart = p"
                >
                    P{{ p }}
                    <span class="opacity-75 ml-0.5">
                        {{ partAnsweredCount(p) }}/{{ (questionsByPart[p] ?? []).length }}
                    </span>
                </button>
            </div>

            <!-- Right Telemetry: Auto-save + Timer + Submit -->
            <div class="flex items-center gap-2 sm:gap-3 shrink-0">
                <span
                    class="hidden md:inline-flex items-center gap-1.5 text-xs font-bold tabular-nums px-2.5 py-1 rounded-[3px] border"
                    :class="
                        saveState === 'offline'
                            ? 'bg-[#FBF2DE] border-[#C98A1A] text-[#A06A0C]'
                            : 'bg-[#F7F4EE] border-[#DBD3C5] text-[#34443E]'
                    "
                >
                    <CloudOff v-if="saveState === 'offline'" class="w-3.5 h-3.5" />
                    <Cloud v-else class="w-3.5 h-3.5 text-[#156153]" />
                    {{
                        saveState === 'saving'
                            ? 'Đang lưu...'
                            : saveState === 'offline'
                              ? 'Lưu tạm máy'
                              : `Đã lưu ${lastSavedLabel}`
                    }}
                </span>

                <div
                    class="px-3 py-1 rounded-[3px] border-[1.5px] text-sm font-extrabold tabular-nums flex items-center gap-1.5"
                    :class="
                        isTimeLow
                            ? 'bg-[#C84B28] text-white border-[#14231F] animate-pulse'
                            : 'bg-[#EFEAE0] text-[#14231F] border-[#14231F]'
                    "
                >
                    <Clock class="w-4 h-4" />
                    {{ formattedClock }}
                </div>

                <button
                    type="button"
                    class="lg:hidden p-2 rounded-[3px] border border-[#14231F] bg-[#FFFDF9]"
                    @click="showMobileNav = !showMobileNav"
                    aria-label="Mở bảng 200 câu"
                >
                    <Grid3X3 class="w-4 h-4" />
                </button>

                <button
                    type="button"
                    class="btn-stamp btn-stamp-primary px-3.5 py-1.5 text-xs"
                    @click="showSubmitModal = true"
                >
                    <Send class="w-3.5 h-3.5" />
                    Nộp bài
                </button>
            </div>
        </header>

        <!-- Persistent Acoustic Field Recorder Bar (NEVER unmounts on Part switch) -->
        <AudioPlayerBar
            ref="audioRef"
            :mode="attempt.mode"
            :src="test.full_audio_url"
            :initial-position-ms="attempt.audio_position_ms"
            :duration-ms-hint="test.full_audio_duration_ms"
            :active-cue-label="`Đang mở Part ${activePart}`"
            @position-change="handleAudioPosition"
        />

        <!-- Compact Mobile/Tablet Part Strip -->
        <div class="xl:hidden shrink-0 bg-[#EFEAE0] border-b border-[#DBD3C5] px-3 py-1.5 flex items-center gap-1.5 overflow-x-auto">
            <button
                v-for="p in availableParts"
                :key="p"
                type="button"
                class="px-2.5 py-1 rounded-[3px] text-xs font-bold tabular-nums border shrink-0 cursor-pointer"
                :class="
                    activePart === p
                        ? 'bg-[#14231F] text-[#FFFDF9] border-[#14231F]'
                        : 'bg-[#FFFDF9] text-[#34443E] border-[#DBD3C5]'
                "
                @click="activePart = p"
            >
                Part {{ p }} ({{ partAnsweredCount(p) }}/{{ (questionsByPart[p] ?? []).length }})
            </button>
        </div>

        <!-- Main Workspace + Right OMR Navigator -->
        <div class="flex-1 flex min-h-0 overflow-hidden">
            <!-- Question Canvas -->
            <div ref="canvasRef" class="flex-1 min-w-0 overflow-y-auto exam-scroll p-4 sm:p-6">
                <!-- Split-Screen Groups (Part 3/4 with passages, Part 6, Part 7) -->
                <div v-if="isSplitPart" class="space-y-8 max-w-6xl mx-auto">
                    <section
                        v-for="group in currentPartGroups"
                        :key="group.id"
                        class="grid grid-cols-1 lg:grid-cols-12 gap-5 items-start"
                    >
                        <!-- Left Passage Pane (Sticky on desktop) -->
                        <div class="lg:col-span-7 lg:sticky lg:top-0">
                            <PassageRenderer
                                v-if="group.passages.length"
                                :passages="group.passages"
                                :answers-by-number="answersByNumber"
                                @focus-question="jumpByNumber"
                            />
                            <div
                                v-else
                                class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] flex items-center justify-between"
                            >
                                <div class="flex items-center gap-2.5 text-sm font-medium">
                                    <Headphones class="w-5 h-5 text-[#156153]" />
                                    <span>Đoạn hội thoại / bài nói nhóm #{{ group.order_index }} (Part {{ group.part }})</span>
                                </div>
                                <button
                                    v-if="attempt.mode === 'practice'"
                                    type="button"
                                    class="btn-stamp btn-stamp-teal px-3 py-1 text-xs"
                                    @click="audioRef?.playSegment(group.audio_url, group.audio_start_ms, group.audio_end_ms)"
                                >
                                    Nghe đoạn này
                                </button>
                            </div>
                        </div>

                        <!-- Right Questions Column -->
                        <div class="lg:col-span-5 space-y-4">
                            <QuestionCard
                                v-for="q in groupQuestions(group.id)"
                                :key="q.id"
                                :question="q"
                                :answer="answers[q.id]"
                                :can-play-audio="attempt.mode === 'practice'"
                                @select="handleSelectOption"
                                @toggle-flag="handleToggleFlag"
                                @play-audio="handlePlayQuestionAudio"
                            />
                        </div>
                    </section>
                </div>

                <!-- Single-Column Questions (Part 1, 2, 5) -->
                <div v-else class="max-w-3xl mx-auto space-y-5">
                    <QuestionCard
                        v-for="q in currentPartQuestions"
                        :key="q.id"
                        :question="q"
                        :answer="answers[q.id]"
                        :can-play-audio="attempt.mode === 'practice'"
                        @select="handleSelectOption"
                        @toggle-flag="handleToggleFlag"
                        @play-audio="handlePlayQuestionAudio"
                    />
                </div>

                <!-- Bottom Part-to-Part Progression Bar -->
                <div
                    class="mt-8 pt-5 border-t-[1.5px] border-[#DBD3C5] flex items-center justify-between gap-3"
                    :class="isSplitPart ? 'max-w-6xl mx-auto' : 'max-w-3xl mx-auto'"
                >
                    <button
                        v-if="prevPart !== null"
                        type="button"
                        class="btn-stamp btn-stamp-paper px-4 py-2 text-xs sm:text-sm"
                        @click="switchPart(prevPart)"
                    >
                        <ArrowLeft class="w-4 h-4" />
                        Part {{ prevPart }}
                    </button>
                    <div v-else />

                    <span class="text-xs font-bold tabular-nums text-[#34443E]">
                        Part {{ activePart }} · {{ partAnsweredCount(activePart) }}/{{ currentPartQuestions.length }} câu
                    </span>

                    <button
                        v-if="nextPart !== null"
                        type="button"
                        class="btn-stamp btn-stamp-ink px-4 py-2 text-xs sm:text-sm"
                        @click="switchPart(nextPart)"
                    >
                        Sang Part {{ nextPart }}
                        <ArrowRight class="w-4 h-4" />
                    </button>
                    <button
                        v-else
                        type="button"
                        class="btn-stamp btn-stamp-primary px-4 py-2 text-xs sm:text-sm"
                        @click="showSubmitModal = true"
                    >
                        <Send class="w-4 h-4" />
                        Hoàn tất &amp; Nộp bài
                    </button>
                </div>
            </div>

            <!-- Right Desktop OMR 200-Question Navigator -->
            <aside
                class="hidden lg:flex w-64 shrink-0 flex-col bg-[#FFFDF9] border-l-[1.5px] border-[#14231F]"
            >
                <div class="p-4 border-b border-[#DBD3C5] space-y-2">
                    <div class="text-xs font-extrabold tabular-nums text-[#14231F]">
                        Phiếu điều hướng ({{ answeredCount }}/{{ questions.length }})
                    </div>
                    <div class="grid grid-cols-3 gap-1.5 text-xs font-bold">
                        <span class="flex items-center gap-1"><i class="w-2.5 h-2.5 rounded-[2px] bg-[#156153] inline-block" /> Đã tô</span>
                        <span class="flex items-center gap-1"><i class="w-2.5 h-2.5 rounded-[2px] bg-[#C98A1A] inline-block" /> Cắm cờ</span>
                        <span class="flex items-center gap-1"><i class="w-2.5 h-2.5 rounded-[2px] border border-[#14231F] inline-block" /> Trống</span>
                    </div>
                </div>

                <div class="flex-1 overflow-y-auto exam-scroll p-3.5 space-y-4">
                    <div v-for="p in availableParts" :key="p" class="space-y-1.5">
                        <div class="text-xs font-extrabold tabular-nums text-[#34443E] flex justify-between">
                            <span>Part {{ p }}</span>
                            <span>{{ partAnsweredCount(p) }}/{{ (questionsByPart[p] ?? []).length }}</span>
                        </div>
                        <div class="grid grid-cols-5 gap-1.5">
                            <button
                                v-for="q in questionsByPart[p] ?? []"
                                :key="q.id"
                                type="button"
                                class="h-8 rounded-[3px] text-xs font-extrabold tabular-nums border transition-colors cursor-pointer relative"
                                :class="[
                                    answers[q.id]?.is_flagged
                                        ? 'bg-[#FBF2DE] border-[#C98A1A] text-[#14231F]'
                                        : answers[q.id]?.selected_option
                                          ? 'bg-[#156153] border-[#156153] text-white'
                                          : 'bg-[#F7F4EE] border-[#DBD3C5] text-[#34443E] hover:border-[#14231F]',
                                ]"
                                @click="jumpToQuestion(q)"
                            >
                                {{ q.question_number }}
                                <span
                                    v-if="answers[q.id]?.is_flagged"
                                    class="w-1.5 h-1.5 rounded-full bg-[#C84B28] absolute top-0.5 right-0.5"
                                />
                            </button>
                        </div>
                    </div>
                </div>
            </aside>
        </div>

        <!-- Mobile Navigator Drawer -->
        <div
            v-if="showMobileNav"
            class="lg:hidden fixed inset-0 z-50 bg-[#14231F]/60 flex justify-end"
            @click.self="showMobileNav = false"
        >
            <div class="w-72 max-w-[85vw] bg-[#FFFDF9] h-full flex flex-col border-l-[1.5px] border-[#14231F]">
                <div class="p-4 border-b border-[#DBD3C5] flex items-center justify-between">
                    <span class="text-xs font-extrabold">Phiếu điều hướng</span>
                    <button type="button" @click="showMobileNav = false"><X class="w-4 h-4" /></button>
                </div>
                <div class="flex-1 overflow-y-auto p-3.5 space-y-4">
                    <div v-for="p in availableParts" :key="p" class="space-y-1.5">
                        <div class="text-xs font-extrabold text-[#34443E]">Part {{ p }}</div>
                        <div class="grid grid-cols-5 gap-1.5">
                            <button
                                v-for="q in questionsByPart[p] ?? []"
                                :key="q.id"
                                type="button"
                                class="h-8 rounded-[3px] text-xs font-extrabold tabular-nums border"
                                :class="
                                    answers[q.id]?.is_flagged
                                        ? 'bg-[#FBF2DE] border-[#C98A1A]'
                                        : answers[q.id]?.selected_option
                                          ? 'bg-[#156153] text-white border-[#156153]'
                                          : 'bg-[#F7F4EE] border-[#DBD3C5]'
                                "
                                @click="jumpToQuestion(q)"
                            >
                                {{ q.question_number }}
                            </button>
                        </div>
                    </div>
                </div>
            </div>
        </div>

        <!-- Browser Audio Autoplay Unlock Gate (Full Test) -->
        <div
            v-if="showStartGate"
            class="fixed inset-0 z-50 bg-[#14231F]/80 backdrop-blur-xs flex items-center justify-center p-4"
        >
            <div class="max-w-md w-full bg-[#FFFDF9] border-2 border-[#14231F] rounded-[5px] shadow-[8px_8px_0_#C84B28] p-6 space-y-4">
                <div class="w-11 h-11 rounded-[4px] bg-[#E3F1ED] border border-[#156153] text-[#156153] flex items-center justify-center">
                    <Headphones class="w-6 h-6" />
                </div>
                <h2 class="font-serif text-2xl font-bold">Sẵn sàng bật âm thanh phòng thi</h2>
                <p class="text-sm text-[#34443E] leading-relaxed">
                    Ở chế độ <strong>Full Test</strong>, file nghe sẽ chạy xuyên suốt 45 phút không tua lại. Nhấn nút
                    bên dưới để mở khóa loa trình duyệt và bắt đầu ngay.
                </p>
                <button type="button" class="btn-stamp btn-stamp-primary w-full py-3 text-sm" @click="unlockAndBegin">
                    Bật âm thanh &amp; Làm bài ngay
                </button>
            </div>
        </div>

        <!-- Submit Confirmation Modal -->
        <div
            v-if="showSubmitModal"
            class="fixed inset-0 z-50 bg-[#14231F]/70 backdrop-blur-xs flex items-center justify-center p-4"
            @click.self="showSubmitModal = false"
        >
            <div class="max-w-md w-full bg-[#FFFDF9] border-2 border-[#14231F] rounded-[5px] shadow-[8px_8px_0_#14231F] p-6 space-y-5">
                <div class="flex items-start gap-3">
                    <AlertTriangle class="w-6 h-6 text-[#C84B28] shrink-0 mt-0.5" />
                    <div>
                        <h2 class="font-serif text-xl font-bold">Xác nhận nộp bài thi?</h2>
                        <p class="text-sm text-[#34443E] mt-1">
                            Sau khi nộp, hệ thống sẽ chấm điểm ngay và mở toàn bộ đáp án, transcript cùng giải thích.
                        </p>
                    </div>
                </div>

                <div class="grid grid-cols-3 gap-2 text-center text-xs font-bold tabular-nums">
                    <div class="p-3 bg-[#E3F1ED] border border-[#156153]/30 rounded-[4px]">
                        <div class="text-lg font-bold text-[#156153]">{{ answeredCount }}</div>
                        <div>Đã làm</div>
                    </div>
                    <div class="p-3 bg-[#F7F4EE] border border-[#DBD3C5] rounded-[4px]">
                        <div class="text-lg font-bold text-[#C84B28]">{{ unansweredCount }}</div>
                        <div>Bỏ trống</div>
                    </div>
                    <div class="p-3 bg-[#FBF2DE] border border-[#C98A1A]/40 rounded-[4px]">
                        <div class="text-lg font-bold text-[#A06A0C]">{{ flaggedCount }}</div>
                        <div>Cắm cờ</div>
                    </div>
                </div>

                <div class="flex gap-3">
                    <button
                        type="button"
                        class="btn-stamp btn-stamp-paper flex-1 py-2.5 text-sm"
                        @click="showSubmitModal = false"
                    >
                        Kiểm tra lại
                    </button>
                    <button
                        type="button"
                        :disabled="isSubmitting"
                        class="btn-stamp btn-stamp-primary flex-1 py-2.5 text-sm"
                        @click="confirmSubmit"
                    >
                        <Check class="w-4 h-4" />
                        {{ isSubmitting ? 'Đang chấm...' : 'Chốt nộp bài' }}
                    </button>
                </div>
            </div>
        </div>
    </div>
</template>
