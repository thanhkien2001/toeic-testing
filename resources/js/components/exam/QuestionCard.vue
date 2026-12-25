<script setup lang="ts">
import { Flag, Strikethrough, Volume2 } from 'lucide-vue-next';
import { computed, ref } from 'vue';
import type { ExamQuestionDto, SavedAnswerState } from '@/types/toeic';

const props = defineProps<{
    question: ExamQuestionDto;
    answer: SavedAnswerState;
    canPlayAudio: boolean;
}>();

const emit = defineEmits<{
    select: [questionId: number, option: 'A' | 'B' | 'C' | 'D'];
    toggleFlag: [questionId: number];
    playAudio: [question: ExamQuestionDto];
}>();

const eliminated = ref<Record<string, boolean>>({});
const imageZoomed = ref(false);

const optionEntries = computed(() => {
    const keys: Array<'A' | 'B' | 'C' | 'D'> = props.question.part === 2 ? ['A', 'B', 'C'] : ['A', 'B', 'C', 'D'];
    return keys.map((key) => ({
        key,
        text: props.question.options?.[key] ?? '',
    }));
});

const contentSegments = computed(() => {
    if (!props.question.content) return [];
    return props.question.content.split(/(_{3,})/).map((part) => ({
        isBlank: /^_{3,}$/.test(part),
        text: part,
    }));
});

function toggleEliminate(key: string) {
    eliminated.value[key] = !eliminated.value[key];
}
</script>

<template>
    <article
        :id="`q-card-${question.question_number}`"
        class="p-5 bg-[#FFFDF9] border-[1.5px] rounded-[5px] transition-colors space-y-4"
        :class="
            answer.is_flagged
                ? 'border-[#C98A1A] bg-[#FFFDF9]'
                : answer.selected_option
                  ? 'border-[#156153]/60'
                  : 'border-[#DBD3C5]'
        "
    >
        <!-- Question Header -->
        <div class="flex items-center justify-between gap-2">
            <div class="flex items-center gap-2.5">
                <span
                    class="px-2.5 py-0.5 rounded-[3px] text-xs font-extrabold tabular-nums border"
                    :class="
                        answer.selected_option
                            ? 'bg-[#156153] text-[#FFFDF9] border-[#156153]'
                            : 'bg-[#EFEAE0] text-[#14231F] border-[#14231F]'
                    "
                >
                    Câu {{ String(question.question_number).padStart(3, '0') }}
                </span>
                <span class="text-xs font-bold text-[#34443E]">Part {{ question.part }}</span>
            </div>

            <div class="flex items-center gap-1.5">
                <button
                    v-if="canPlayAudio && question.part <= 4"
                    type="button"
                    class="px-2.5 py-1 rounded-[3px] border border-[#DBD3C5] bg-[#F7F4EE] hover:border-[#156153] text-[#156153] text-xs font-bold flex items-center gap-1 cursor-pointer"
                    @click="emit('playAudio', question)"
                >
                    <Volume2 class="w-3.5 h-3.5" />
                    Nghe
                </button>
                <button
                    type="button"
                    class="px-2.5 py-1 rounded-[3px] border text-xs font-bold flex items-center gap-1 cursor-pointer transition-colors"
                    :class="
                        answer.is_flagged
                            ? 'bg-[#FBF2DE] border-[#C98A1A] text-[#A06A0C] font-bold'
                            : 'bg-[#F7F4EE] border-[#DBD3C5] text-[#34443E] hover:border-[#14231F]'
                    "
                    @click="emit('toggleFlag', question.id)"
                >
                    <Flag class="w-3.5 h-3.5" :class="answer.is_flagged ? 'fill-current' : ''" />
                    <span>{{ answer.is_flagged ? 'Đã cắm cờ' : 'Xem lại' }}</span>
                </button>
            </div>
        </div>

        <!-- Part 1 Image -->
        <div v-if="question.image_url" class="space-y-2">
            <img
                :src="question.image_url"
                :alt="`Tranh minh họa câu ${question.question_number}`"
                class="w-full max-h-80 object-cover rounded-[4px] border border-[#14231F] cursor-zoom-in"
                @click="imageZoomed = true"
            />
        </div>

        <!-- Question Stem -->
        <p v-if="question.content" class="text-[15px] font-semibold leading-relaxed text-[#14231F]">
            <template v-for="(seg, idx) in contentSegments" :key="idx">
                <span v-if="seg.isBlank" class="exam-blank" aria-label="chỗ trống" />
                <template v-else>{{ seg.text }}</template>
            </template>
        </p>
        <p v-else class="text-sm font-medium text-[#34443E]">
            Nghe audio và chọn đáp án đúng bên dưới.
        </p>

        <!-- OMR Option Rows with Pencil Strike-out -->
        <div class="space-y-2">
            <div
                v-for="opt in optionEntries"
                :key="opt.key"
                class="group flex items-stretch gap-1.5"
            >
                <button
                    type="button"
                    class="flex-1 px-3.5 py-2.5 rounded-[4px] border text-left flex items-center gap-3 transition-all cursor-pointer"
                    :class="[
                        answer.selected_option === opt.key
                            ? 'bg-[#E3F1ED] border-[#156153] shadow-[2px_2px_0_#156153]'
                            : 'bg-[#F7F4EE]/75 border-[#DBD3C5] hover:border-[#14231F] hover:bg-[#FFFDF9]',
                        eliminated[opt.key] && answer.selected_option !== opt.key ? 'opacity-45' : '',
                    ]"
                    @click="emit('select', question.id, opt.key)"
                >
                    <span
                        class="omr-bubble"
                        :class="answer.selected_option === opt.key ? 'omr-bubble-selected' : ''"
                    >
                        {{ opt.key }}
                    </span>
                    <span
                        class="text-sm leading-snug"
                        :class="eliminated[opt.key] && answer.selected_option !== opt.key ? 'line-through' : ''"
                    >
                        {{ opt.text || `Phương án (${opt.key})` }}
                    </span>
                </button>

                <!-- Pencil Elimination Toggle -->
                <button
                    type="button"
                    class="px-2 rounded-[4px] border border-transparent text-[#9A9284] hover:border-[#DBD3C5] hover:text-[#C84B28] opacity-60 group-hover:opacity-100 transition-opacity cursor-pointer"
                    :class="eliminated[opt.key] ? '!opacity-100 text-[#C84B28] bg-[#C84B28]/8 border-[#C84B28]/30' : ''"
                    title="Gạch loại trừ phương án này"
                    @click="toggleEliminate(opt.key)"
                >
                    <Strikethrough class="w-3.5 h-3.5" />
                </button>
            </div>
        </div>

        <!-- Lightbox Modal for Part 1 Image -->
        <div
            v-if="imageZoomed && question.image_url"
            class="fixed inset-0 z-50 bg-[#14231F]/85 backdrop-blur-xs flex items-center justify-center p-4 cursor-zoom-out"
            @click="imageZoomed = false"
        >
            <img
                :src="question.image_url"
                :alt="`Phóng to câu ${question.question_number}`"
                class="max-w-4xl max-h-[85vh] rounded-[5px] border-2 border-[#FFFDF9]"
            />
        </div>
    </article>
</template>
