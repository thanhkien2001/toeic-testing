<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { AlertCircle, ArrowLeft, CheckCircle2, Rocket } from 'lucide-vue-next';
import PublicLayout from '@/layouts/PublicLayout.vue';
import type {
    AiGenerationRun,
    AiGenerationStep,
    ReviewGroupDto,
    ReviewQuestionDto,
    ToeicTest,
    ValidationReport,
} from '@/types/toeic';

const props = defineProps<{
    test: ToeicTest;
    groups: ReviewGroupDto[];
    questions: ReviewQuestionDto[];
    validation: ValidationReport;
    strictValidation: ValidationReport;
    latestRun: AiGenerationRun | null;
    steps: AiGenerationStep[];
}>();

const publishForm = useForm({
    strict_200_mode: false,
});

function splitBlanks(text: string): Array<{ isBlank: boolean; text: string }> {
    return text.split(/(_{3,})/).map((part) => ({
        isBlank: /^_{3,}$/.test(part),
        text: part,
    }));
}

function publishNow(strict: boolean) {
    publishForm.strict_200_mode = strict;
    publishForm.post(`/admin/tests/${props.test.slug}/publish`);
}
</script>

<template>
    <PublicLayout>
        <section class="bg-paper-grid border-b-[1.5px] border-[#14231F]">
            <div class="mx-auto max-w-6xl px-4 sm:px-6 py-10 space-y-5">
                <Link href="/admin/tests" class="inline-flex items-center gap-1.5 text-xs font-bold text-[#34443E] hover:text-[#C84B28]">
                    <ArrowLeft class="w-3.5 h-3.5" /> Quay lại AI Studio
                </Link>

                <div class="flex flex-col lg:flex-row lg:items-center justify-between gap-4">
                    <div>
                        <span class="seal-tag text-[#C84B28] bg-[#FFFDF9]">{{ test.status }}</span>
                        <h1 class="font-serif text-3xl font-bold mt-2">{{ test.title }}</h1>
                        <p class="text-xs font-semibold tabular-nums text-[#34443E] mt-1">
                            {{ questions.length }} câu hỏi · {{ groups.length }} nhóm câu hỏi · /de-thi-toeic/{{ test.slug }}
                        </p>
                    </div>

                    <div class="flex flex-wrap gap-2.5">
                        <button
                            type="button"
                            :disabled="publishForm.processing || !validation.is_valid"
                            class="btn-stamp btn-stamp-teal px-4 py-2 text-xs"
                            @click="publishNow(false)"
                        >
                            <Rocket class="w-4 h-4" /> Xuất bản (Demo / Partial)
                        </button>
                        <button
                            type="button"
                            :disabled="publishForm.processing || !strictValidation.is_valid"
                            class="btn-stamp btn-stamp-primary px-4 py-2 text-xs"
                            @click="publishNow(true)"
                        >
                            <Rocket class="w-4 h-4" /> Xuất bản Full 200 chuẩn ETS
                        </button>
                    </div>
                </div>
            </div>
        </section>

        <section class="mx-auto max-w-6xl px-4 sm:px-6 pt-8 space-y-8">
            <!-- Validation & AI Steps -->
            <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
                <div class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] space-y-3">
                    <h2 class="text-xs font-extrabold tracking-normal">Báo cáo Validator 200 câu</h2>
                    <div v-if="strictValidation.is_valid" class="flex items-center gap-2 text-sm font-semibold text-[#156153]">
                        <CheckCircle2 class="w-5 h-5" /> Đạt 100% chuẩn TOEIC 200 câu!
                    </div>
                    <ul v-else class="space-y-1.5 text-xs text-[#C84B28]">
                        <li v-for="(err, idx) in strictValidation.errors" :key="idx" class="flex items-start gap-1.5">
                            <AlertCircle class="w-3.5 h-3.5 shrink-0 mt-0.5" />
                            <span>{{ err }}</span>
                        </li>
                    </ul>
                    <ul v-if="validation.warnings.length" class="pt-3 border-t border-[#DBD3C5] space-y-1 text-xs text-[#A06A0C]">
                        <li v-for="(w, idx) in validation.warnings.slice(0, 6)" :key="idx">• {{ w }}</li>
                    </ul>
                </div>

                <div class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] space-y-3">
                    <h2 class="text-xs font-extrabold tracking-normal">
                        Tiến trình AI Workflow {{ latestRun ? `(Run #${latestRun.id})` : '' }}
                    </h2>
                    <div v-if="steps.length" class="space-y-2">
                        <div
                            v-for="s in steps"
                            :key="s.id"
                            class="px-3 py-2 bg-[#F7F4EE] border border-[#DBD3C5] rounded-[3px] flex items-center justify-between text-xs font-semibold"
                        >
                            <span>{{ s.step_key }}</span>
                            <span class="font-extrabold text-[#156153]">{{ s.status }}</span>
                        </div>
                    </div>
                    <p v-else class="text-xs text-[#34443E]">Đề thi này được import thủ công / từ seeder.</p>
                </div>
            </div>

            <!-- Question Inspection List -->
            <div class="space-y-3">
                <h2 class="font-serif text-2xl font-bold">Danh sách câu hỏi hiện có ({{ questions.length }})</h2>
                <div class="space-y-3">
                    <div
                        v-for="q in questions"
                        :key="q.id"
                        class="p-4 bg-[#FFFDF9] border border-[#DBD3C5] rounded-[4px] space-y-2 text-sm"
                    >
                        <div class="flex items-center justify-between text-xs tabular-nums">
                            <span class="font-extrabold">Câu {{ q.question_number }} · Part {{ q.part }}</span>
                            <span class="px-2 py-0.5 bg-[#E3F1ED] text-[#156153] font-extrabold rounded-[3px]">
                                Đáp án: {{ q.correct_option }}
                            </span>
                        </div>
                        <p v-if="q.content" class="font-medium leading-relaxed">
                            <template v-for="(seg, idx) in splitBlanks(q.content)" :key="idx">
                                <span v-if="seg.isBlank" class="exam-blank" aria-label="chỗ trống" />
                                <template v-else>{{ seg.text }}</template>
                            </template>
                        </p>
                        <p v-if="q.explanation" class="text-xs text-[#34443E]">Giải thích: {{ q.explanation }}</p>
                    </div>
                </div>
            </div>
        </section>
    </PublicLayout>
</template>
