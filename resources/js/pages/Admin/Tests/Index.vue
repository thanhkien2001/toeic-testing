<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { Bot, CheckCircle2, Eye, Sparkles } from 'lucide-vue-next';
import PublicLayout from '@/layouts/PublicLayout.vue';
import type { AiGenerationRun, ToeicTest } from '@/types/toeic';

defineProps<{
    tests: ToeicTest[];
    aiRuns: AiGenerationRun[];
}>();

const generateForm = useForm({
    theme: 'Thương mại điện tử, logistics & hội nghị quốc tế',
    difficulty: 'standard',
    category: 'ets-style-2026',
});

function triggerAiGeneration() {
    generateForm.post('/admin/tests/generate');
}
</script>

<template>
    <PublicLayout>
        <section class="bg-paper-grid border-b-[1.5px] border-[#14231F]">
            <div class="mx-auto max-w-7xl px-4 sm:px-6 py-10 grid grid-cols-1 lg:grid-cols-12 gap-8 items-start">
                <div class="lg:col-span-7 space-y-2">
                    <span class="seal-tag text-[#156153] bg-[#E3F1ED]">
                        <Bot class="w-3.5 h-3.5" /> AI TEST GENERATION STUDIO
                    </span>
                    <h1 class="font-serif text-3xl sm:text-4xl font-bold">Quản trị Đề thi &amp; Pipeline AI</h1>
                    <p class="text-sm text-[#34443E]">
                        Khởi chạy Laravel Rust Durable Workflow sinh đề TOEIC mới 100%, kiểm duyệt AI Critic và xuất bản
                        kèm cập nhật <code>sitemap.xml</code> tự động.
                    </p>
                </div>

                <!-- AI Generation Trigger Box -->
                <form
                    class="lg:col-span-5 p-5 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] shadow-[5px_5px_0_#14231F] space-y-4"
                    @submit.prevent="triggerAiGeneration"
                >
                    <div class="font-mono text-xs font-bold uppercase text-[#C84B28] flex items-center gap-1.5">
                        <Sparkles class="w-4 h-4" /> Sinh bộ đề mới bằng AI Workflow
                    </div>
                    <div>
                        <label class="block font-mono text-xs font-semibold font-bold uppercase mb-1">Chủ đề bối cảnh</label>
                        <input
                            v-model="generateForm.theme"
                            type="text"
                            required
                            class="w-full px-3 py-2 text-sm bg-[#F7F4EE] border border-[#14231F] rounded-[4px]"
                        />
                    </div>
                    <div class="grid grid-cols-2 gap-3">
                        <div>
                            <label class="block font-mono text-xs font-semibold font-bold uppercase mb-1">Độ khó</label>
                            <select
                                v-model="generateForm.difficulty"
                                class="w-full px-3 py-2 text-sm bg-[#F7F4EE] border border-[#14231F] rounded-[4px]"
                            >
                                <option value="easy">Cơ bản (450+)</option>
                                <option value="standard">Chuẩn ETS (650+)</option>
                                <option value="hard">Nâng cao (800+)</option>
                            </select>
                        </div>
                        <div>
                            <label class="block font-mono text-xs font-semibold font-bold uppercase mb-1">Nhóm đề</label>
                            <input
                                v-model="generateForm.category"
                                type="text"
                                class="w-full px-3 py-2 text-sm bg-[#F7F4EE] border border-[#14231F] rounded-[4px]"
                            />
                        </div>
                    </div>
                    <button
                        type="submit"
                        :disabled="generateForm.processing"
                        class="btn-stamp btn-stamp-primary w-full py-2.5 text-xs font-mono uppercase"
                    >
                        {{ generateForm.processing ? 'Đang khởi chạy Workflow...' : 'Chạy AI Workflow sinh đề' }}
                    </button>
                </form>
            </div>
        </section>

        <section class="mx-auto max-w-7xl px-4 sm:px-6 pt-10 space-y-8">
            <div class="bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] overflow-x-auto">
                <table class="w-full text-sm">
                    <thead class="bg-[#14231F] text-[#FFFDF9] font-mono text-xs uppercase">
                        <tr>
                            <th class="py-3 px-4 text-left">Bộ đề</th>
                            <th class="py-3 px-4 text-left">Trạng thái</th>
                            <th class="py-3 px-4 text-right">Số câu</th>
                            <th class="py-3 px-4 text-right">Lượt thi</th>
                            <th class="py-3 px-4 text-right">Kiểm duyệt</th>
                        </tr>
                    </thead>
                    <tbody class="divide-y divide-[#DBD3C5]">
                        <tr v-for="t in tests" :key="t.id" class="hover:bg-[#F7F4EE]">
                            <td class="py-3 px-4">
                                <div class="font-semibold">{{ t.title }}</div>
                                <div class="font-mono text-xs font-semibold text-[#34443E]">/{{ t.slug }}</div>
                            </td>
                            <td class="py-3 px-4">
                                <span
                                    class="seal-tag"
                                    :class="
                                        t.status === 'published'
                                            ? 'text-[#156153] bg-[#E3F1ED]'
                                            : 'text-[#C84B28] bg-[#FBF2DE]'
                                    "
                                >
                                    <CheckCircle2 v-if="t.status === 'published'" class="w-3 h-3" />
                                    {{ t.status }}
                                </span>
                            </td>
                            <td class="py-3 px-4 text-right font-mono">{{ t.total_questions }}</td>
                            <td class="py-3 px-4 text-right font-mono">{{ t.attempt_count }}</td>
                            <td class="py-3 px-4 text-right">
                                <Link
                                    :href="`/admin/tests/${t.slug}/review`"
                                    class="inline-flex items-center gap-1 font-mono text-xs font-bold text-[#14231F] hover:text-[#C84B28]"
                                >
                                    <Eye class="w-3.5 h-3.5" /> Review
                                </Link>
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>

            <div v-if="aiRuns.length" class="space-y-3">
                <h2 class="font-serif text-xl font-bold">Lịch sử AI Generation Runs</h2>
                <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
                    <div
                        v-for="run in aiRuns"
                        :key="run.id"
                        class="p-4 bg-[#FFFDF9] border border-[#DBD3C5] rounded-[4px] font-mono text-xs space-y-1.5"
                    >
                        <div class="flex justify-between">
                            <span class="font-bold">RUN #{{ run.id }} · TEST #{{ run.test_id }}</span>
                            <span class="uppercase text-[#156153] font-bold">{{ run.status }}</span>
                        </div>
                        <div class="text-[#34443E]">Chi phí ước tính: ${{ run.total_cost_usd }}</div>
                    </div>
                </div>
            </div>
        </section>
    </PublicLayout>
</template>
