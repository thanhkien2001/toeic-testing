<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import {
    ArrowLeft,
    CheckSquare,
    Clock,
    FileText,
    Headphones,
    Play,
    SlidersHorizontal,
    Square,
    Trophy,
    Users,
} from 'lucide-vue-next';
import { computed, ref } from 'vue';
import PublicLayout from '@/layouts/PublicLayout.vue';
import type { AttemptRecord, ToeicTest } from '@/types/toeic';

const props = defineProps<{
    test: ToeicTest;
    partCounts: Record<string, number>;
    topSkills: Array<[string, number]>;
    recentAttempts: AttemptRecord[];
}>();

const activeMode = ref<'full' | 'practice'>('full');
const selectedParts = ref<number[]>([5, 6, 7]);
const customTimeMinutes = ref<number | null>(30);

const form = useForm({
    mode: 'full' as 'full' | 'practice',
    selected_parts: [1, 2, 3, 4, 5, 6, 7] as number[],
    time_limit_minutes: null as number | null,
});

const allParts = [
    { part: 1, label: 'Part 1 · Mô tả tranh', group: 'Listening' },
    { part: 2, label: 'Part 2 · Hỏi – Đáp', group: 'Listening' },
    { part: 3, label: 'Part 3 · Hội thoại ngắn', group: 'Listening' },
    { part: 4, label: 'Part 4 · Bài nói ngắn', group: 'Listening' },
    { part: 5, label: 'Part 5 · Hoàn thành câu', group: 'Reading' },
    { part: 6, label: 'Part 6 · Hoàn thành đoạn văn', group: 'Reading' },
    { part: 7, label: 'Part 7 · Đọc hiểu đơn/đôi/ba', group: 'Reading' },
];

const selectedQuestionTotal = computed(() => {
    const parts = activeMode.value === 'full' ? [1, 2, 3, 4, 5, 6, 7] : selectedParts.value;
    return parts.reduce((sum, p) => sum + (props.partCounts[String(p)] ?? 0), 0);
});

function togglePart(part: number) {
    if (selectedParts.value.includes(part)) {
        if (selectedParts.value.length > 1) {
            selectedParts.value = selectedParts.value.filter((p) => p !== part);
        }
    } else {
        selectedParts.value = [...selectedParts.value, part].sort((a, b) => a - b);
    }
}

function startTest() {
    form.mode = activeMode.value;
    form.selected_parts = activeMode.value === 'full' ? [1, 2, 3, 4, 5, 6, 7] : selectedParts.value;
    form.time_limit_minutes = activeMode.value === 'practice' ? customTimeMinutes.value : null;
    form.post(`/de-thi-toeic/${props.test.slug}/start`);
}

function formatTag(tag: string) {
    return tag.replaceAll('_', ' ');
}
</script>

<template>
    <PublicLayout>
        <section class="bg-paper-grid border-b-[1.5px] border-[#14231F]">
            <div class="mx-auto max-w-6xl px-4 sm:px-6 py-10">
                <Link
                    href="/de-thi-toeic"
                    class="inline-flex items-center gap-1.5 font-mono text-xs text-[#34443E] hover:text-[#C84B28] mb-5"
                >
                    <ArrowLeft class="w-3.5 h-3.5" />
                    QUAY LẠI KHO ĐỀ THI
                </Link>

                <div class="grid grid-cols-1 lg:grid-cols-12 gap-8 items-start">
                    <!-- Dossier Overview -->
                    <div class="lg:col-span-7 space-y-5">
                        <div class="flex flex-wrap items-center gap-2">
                            <span class="seal-tag text-[#156153] bg-[#E3F1ED]">
                                {{ test.category }}
                            </span>
                            <span class="seal-tag text-[#C84B28] bg-[#FFFDF9]">
                                {{ test.difficulty }}
                            </span>
                        </div>

                        <h1 class="font-serif text-3xl sm:text-4xl font-bold leading-tight text-[#14231F]">
                            {{ test.title }}
                        </h1>

                        <p class="text-[#34443E] leading-relaxed">
                            {{ test.summary || test.meta_description }}
                        </p>

                        <!-- Metadata Strip -->
                        <div
                            class="grid grid-cols-3 border-[1.5px] border-[#14231F] bg-[#FFFDF9] rounded-[4px] divide-x divide-[#DBD3C5]"
                        >
                            <div class="p-3.5">
                                <div class="flex items-center gap-1.5 font-mono text-lg font-bold">
                                    <Clock class="w-4 h-4 text-[#C84B28]" />
                                    {{ test.duration_minutes }}p
                                </div>
                                <div class="font-mono text-xs font-semibold font-bold uppercase text-[#34443E]">Thời lượng Full</div>
                            </div>
                            <div class="p-3.5">
                                <div class="flex items-center gap-1.5 font-mono text-lg font-bold">
                                    <FileText class="w-4 h-4 text-[#156153]" />
                                    {{ test.total_questions }}
                                </div>
                                <div class="font-mono text-xs font-semibold font-bold uppercase text-[#34443E]">Câu hỏi</div>
                            </div>
                            <div class="p-3.5">
                                <div class="flex items-center gap-1.5 font-mono text-lg font-bold">
                                    <Users class="w-4 h-4 text-[#14231F]" />
                                    {{ test.attempt_count }}
                                </div>
                                <div class="font-mono text-xs font-semibold font-bold uppercase text-[#34443E]">Lượt đã nộp</div>
                            </div>
                        </div>

                        <!-- Skill Distribution (Unique SEO content per test) -->
                        <div
                            v-if="topSkills.length"
                            class="p-5 bg-[#FFFDF9] border border-[#DBD3C5] rounded-[4px] space-y-3"
                        >
                            <h2 class="font-mono text-xs font-bold uppercase tracking-wider text-[#14231F]">
                                Trọng tâm kiến thức xuất hiện trong đề
                            </h2>
                            <div class="flex flex-wrap gap-2">
                                <span
                                    v-for="[tag, count] in topSkills"
                                    :key="tag"
                                    class="inline-flex items-center gap-1.5 px-2.5 py-1 bg-[#F7F4EE] border border-[#DBD3C5] rounded-[3px] text-xs font-mono"
                                >
                                    <span>{{ formatTag(tag) }}</span>
                                    <strong class="text-[#C84B28]">×{{ count }}</strong>
                                </span>
                            </div>
                        </div>

                        <!-- Recent Attempts for this User/Guest -->
                        <div
                            v-if="recentAttempts.length"
                            class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[4px] space-y-3"
                        >
                            <h2 class="font-mono text-xs font-bold uppercase tracking-wider text-[#14231F]">
                                Lượt thi gần đây của bạn trên đề này
                            </h2>
                            <div class="divide-y divide-[#DBD3C5]">
                                <div
                                    v-for="att in recentAttempts"
                                    :key="att.id"
                                    class="py-2.5 flex items-center justify-between gap-3 text-sm"
                                >
                                    <div class="flex items-center gap-2.5">
                                        <span class="font-mono text-xs px-2 py-0.5 bg-[#EFEAE0] rounded-[2px] uppercase">
                                            {{ att.mode }}
                                        </span>
                                        <span v-if="att.total_score" class="font-mono font-bold text-[#156153]">
                                            {{ att.total_score }} / 990
                                        </span>
                                        <span v-else-if="att.accuracy_percent" class="font-mono font-bold text-[#156153]">
                                            {{ att.accuracy_percent }}% đúng
                                        </span>
                                        <span v-else class="font-mono text-xs text-[#C84B28]">Đang làm dở</span>
                                    </div>
                                    <Link
                                        :href="att.status === 'completed' ? `/ket-qua/${att.id}` : `/attempts/${att.id}`"
                                        class="font-mono text-xs font-bold underline hover:text-[#C84B28]"
                                    >
                                        {{ att.status === 'completed' ? 'Xem kết quả' : 'Tiếp tục làm →' }}
                                    </Link>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- Right Mode Launcher Panel -->
                    <div
                        class="lg:col-span-5 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] shadow-[6px_6px_0_#14231F] overflow-hidden"
                    >
                        <!-- Mode Tabs -->
                        <div class="grid grid-cols-2 border-b-[1.5px] border-[#14231F]">
                            <button
                                type="button"
                                class="py-3.5 px-4 font-mono text-xs font-bold uppercase tracking-wider flex items-center justify-center gap-2 cursor-pointer transition-colors"
                                :class="
                                    activeMode === 'full'
                                        ? 'bg-[#14231F] text-[#FFFDF9]'
                                        : 'bg-[#EFEAE0] text-[#34443E] hover:text-[#14231F]'
                                "
                                @click="activeMode = 'full'"
                            >
                                <Trophy class="w-4 h-4" />
                                Full Test
                            </button>
                            <button
                                type="button"
                                class="py-3.5 px-4 font-mono text-xs font-bold uppercase tracking-wider flex items-center justify-center gap-2 border-l-[1.5px] border-[#14231F] cursor-pointer transition-colors"
                                :class="
                                    activeMode === 'practice'
                                        ? 'bg-[#14231F] text-[#FFFDF9]'
                                        : 'bg-[#EFEAE0] text-[#34443E] hover:text-[#14231F]'
                                "
                                @click="activeMode = 'practice'"
                            >
                                <SlidersHorizontal class="w-4 h-4" />
                                Practice Mode
                            </button>
                        </div>

                        <div class="p-6 space-y-5">
                            <template v-if="activeMode === 'full'">
                                <div class="space-y-2.5 text-sm text-[#34443E]">
                                    <p class="font-serif text-lg font-bold text-[#14231F]">
                                        Thi thử trọn bộ chuẩn phòng thi thật
                                    </p>
                                    <ul class="space-y-2">
                                        <li class="flex items-start gap-2">
                                            <Headphones class="w-4 h-4 text-[#156153] shrink-0 mt-0.5" />
                                            <span>Audio chạy liên tục không tua/tạm dừng giống thi thật.</span>
                                        </li>
                                        <li class="flex items-start gap-2">
                                            <Clock class="w-4 h-4 text-[#C84B28] shrink-0 mt-0.5" />
                                            <span>Đếm ngược {{ test.duration_minutes }} phút đồng bộ thời gian máy chủ.</span>
                                        </li>
                                        <li class="flex items-start gap-2">
                                            <Trophy class="w-4 h-4 text-[#C98A1A] shrink-0 mt-0.5" />
                                            <span>Quy đổi điểm thang 10–990 ngay khi nộp bài.</span>
                                        </li>
                                    </ul>
                                </div>
                            </template>

                            <template v-else>
                                <div class="space-y-4">
                                    <div>
                                        <label class="block font-mono text-xs font-bold uppercase text-[#14231F] mb-2">
                                            Chọn Part muốn luyện
                                        </label>
                                        <div class="space-y-1.5">
                                            <button
                                                v-for="p in allParts"
                                                :key="p.part"
                                                type="button"
                                                class="w-full px-3 py-2 rounded-[4px] border flex items-center justify-between text-xs transition-colors cursor-pointer"
                                                :class="
                                                    selectedParts.includes(p.part)
                                                        ? 'bg-[#E3F1ED] border-[#156153] text-[#14231F] font-semibold'
                                                        : 'bg-[#F7F4EE] border-[#DBD3C5] text-[#34443E] hover:border-[#14231F]'
                                                "
                                                @click="togglePart(p.part)"
                                            >
                                                <span class="flex items-center gap-2">
                                                    <CheckSquare
                                                        v-if="selectedParts.includes(p.part)"
                                                        class="w-4 h-4 text-[#156153]"
                                                    />
                                                    <Square v-else class="w-4 h-4 text-[#9A9284]" />
                                                    {{ p.label }}
                                                </span>
                                                <span class="font-mono text-xs font-semibold">
                                                    {{ partCounts[String(p.part)] ?? 0 }} câu
                                                </span>
                                            </button>
                                        </div>
                                    </div>

                                    <div>
                                        <label class="block font-mono text-xs font-bold uppercase text-[#14231F] mb-2">
                                            Giới hạn thời gian (tùy chọn)
                                        </label>
                                        <div class="grid grid-cols-5 gap-1.5">
                                            <button
                                                v-for="opt in [null, 15, 30, 45, 60]"
                                                :key="String(opt)"
                                                type="button"
                                                class="py-1.5 font-mono text-xs rounded-[3px] border cursor-pointer"
                                                :class="
                                                    customTimeMinutes === opt
                                                        ? 'bg-[#14231F] text-[#FFFDF9] border-[#14231F]'
                                                        : 'bg-[#F7F4EE] text-[#34443E] border-[#DBD3C5]'
                                                "
                                                @click="customTimeMinutes = opt"
                                            >
                                                {{ opt === null ? 'Tự do' : `${opt}p` }}
                                            </button>
                                        </div>
                                    </div>
                                </div>
                            </template>

                            <div class="pt-4 border-t border-[#DBD3C5] space-y-3">
                                <div class="flex items-center justify-between font-mono text-xs text-[#34443E]">
                                    <span>Số câu sẽ nạp vào phòng thi:</span>
                                    <strong class="text-[#14231F] text-sm">{{ selectedQuestionTotal }} câu</strong>
                                </div>
                                <button
                                    type="button"
                                    :disabled="form.processing || selectedQuestionTotal === 0"
                                    class="btn-stamp btn-stamp-primary w-full py-3 text-sm"
                                    @click="startTest"
                                >
                                    <Play class="w-4 h-4 fill-current" />
                                    {{
                                        form.processing
                                            ? 'Đang khởi tạo phòng thi...'
                                            : activeMode === 'full'
                                              ? 'Bắt đầu Full Test ngay'
                                              : 'Vào phòng luyện tập'
                                    }}
                                </button>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    </PublicLayout>
</template>
