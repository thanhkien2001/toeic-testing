<script setup lang="ts">
import { Link, router, useForm, usePage } from '@inertiajs/vue3';
import { Bot, CheckCircle2, ExternalLink, Eye, Sparkles, Trash2 } from 'lucide-vue-next';
import { computed, ref } from 'vue';
import AdminLayout from '@/layouts/AdminLayout.vue';
import type { AiGenerationRun, SharedPageProps, ToeicTest } from '@/types/toeic';

defineProps<{
    tests: ToeicTest[];
    aiRuns: AiGenerationRun[];
}>();

const page = usePage<SharedPageProps>();
const isAdmin = computed(() => page.props.auth?.user?.role === 'admin');
const deletingTest = ref<ToeicTest | null>(null);

const generateForm = useForm({
    theme: 'Thương mại điện tử, logistics & hội nghị quốc tế',
    difficulty: 'standard',
    category: 'ets-style-2026',
});

function triggerAiGeneration() {
    generateForm.post('/admin/tests/generate');
}

function confirmDeleteTest() {
    if (!deletingTest.value) return;
    const slug = deletingTest.value.slug;
    deletingTest.value = null;
    router.delete(`/admin/tests/${slug}`, { preserveScroll: true });
}
</script>

<template>
    <AdminLayout>
        <section class="bg-paper-grid border-b-[1.5px] border-[#14231F]">
            <div class="mx-auto max-w-7xl px-4 sm:px-6 py-8 grid grid-cols-1 lg:grid-cols-12 gap-8 items-start">
                <div class="lg:col-span-7 space-y-2">
                    <span class="seal-tag text-[#156153] bg-[#E3F1ED]">
                        <Bot class="w-3.5 h-3.5" /> AI Test Studio
                    </span>
                    <h1 class="font-serif text-3xl sm:text-4xl font-bold">Quản trị Đề thi &amp; Pipeline AI</h1>
                    <p class="text-sm text-[#34443E]">
                        Quản lý toàn bộ bộ đề, sửa thông tin/SEO, sửa nóng từng câu hỏi, xuất bản hoặc khởi chạy AI Workflow
                        sinh bộ đề TOEIC mới kèm tự động cập nhật <code>sitemap.xml</code>.
                    </p>
                </div>

                <!-- AI Generation Trigger Box -->
                <form
                    class="lg:col-span-5 p-5 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] shadow-[5px_5px_0_#14231F] space-y-4"
                    @submit.prevent="triggerAiGeneration"
                >
                    <div class="text-xs font-bold text-[#C84B28] flex items-center gap-1.5">
                        <Sparkles class="w-4 h-4" /> Sinh bộ đề mới bằng AI Workflow
                    </div>
                    <div>
                        <label class="block text-xs font-bold mb-1">Chủ đề bối cảnh</label>
                        <input
                            v-model="generateForm.theme"
                            type="text"
                            required
                            class="w-full px-3 py-2 text-sm bg-[#F7F4EE] border border-[#14231F] rounded-[4px]"
                        />
                    </div>
                    <div class="grid grid-cols-2 gap-3">
                        <div>
                            <label class="block text-xs font-bold mb-1">Độ khó</label>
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
                            <label class="block text-xs font-bold mb-1">Nhóm đề</label>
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
                        class="btn-stamp btn-stamp-primary w-full py-2.5 text-xs"
                    >
                        {{ generateForm.processing ? 'Đang khởi chạy Workflow...' : 'Chạy AI Workflow sinh đề' }}
                    </button>
                </form>
            </div>
        </section>

        <section class="mx-auto max-w-7xl px-4 sm:px-6 pt-8 space-y-8">
            <div class="bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] overflow-x-auto">
                <table class="w-full text-sm">
                    <thead class="bg-[#14231F] text-[#FFFDF9] text-xs font-bold">
                        <tr>
                            <th class="py-3 px-4 text-left">Bộ đề</th>
                            <th class="py-3 px-4 text-left">Độ khó</th>
                            <th class="py-3 px-4 text-left">Trạng thái</th>
                            <th class="py-3 px-4 text-right">Số câu</th>
                            <th class="py-3 px-4 text-right">Lượt thi</th>
                            <th class="py-3 px-4 text-right">Thao tác</th>
                        </tr>
                    </thead>
                    <tbody class="divide-y divide-[#DBD3C5]">
                        <tr v-for="t in tests" :key="t.id" class="hover:bg-[#F7F4EE]">
                            <td class="py-3 px-4">
                                <div class="font-bold">{{ t.title }}</div>
                                <div class="text-xs font-semibold text-[#34443E]">/{{ t.slug }}</div>
                            </td>
                            <td class="py-3 px-4 text-xs font-bold text-[#34443E]">{{ t.difficulty }}</td>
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
                            <td class="py-3 px-4 text-right font-bold tabular-nums">{{ t.total_questions }}</td>
                            <td class="py-3 px-4 text-right font-bold tabular-nums">{{ t.attempt_count }}</td>
                            <td class="py-3 px-4 text-right">
                                <div class="inline-flex items-center gap-2.5">
                                    <Link
                                        v-if="t.status === 'published'"
                                        :href="`/de-thi-toeic/${t.slug}`"
                                        class="inline-flex items-center gap-1 text-xs font-bold text-[#11574A] hover:underline"
                                        title="Xem ngoài web"
                                    >
                                        <ExternalLink class="w-3.5 h-3.5" /> Xem
                                    </Link>
                                    <Link
                                        :href="`/admin/tests/${t.slug}/review`"
                                        class="inline-flex items-center gap-1 text-xs font-extrabold text-[#14231F] hover:text-[#C84B28]"
                                    >
                                        <Eye class="w-3.5 h-3.5" /> Sửa / Duyệt
                                    </Link>
                                    <button
                                        v-if="isAdmin"
                                        type="button"
                                        class="inline-flex items-center gap-1 text-xs font-bold text-[#C84B28] hover:underline cursor-pointer"
                                        @click="deletingTest = t"
                                    >
                                        <Trash2 class="w-3.5 h-3.5" /> Xóa
                                    </button>
                                </div>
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
                        class="p-4 bg-[#FFFDF9] border border-[#DBD3C5] rounded-[4px] text-xs font-semibold tabular-nums space-y-1.5"
                    >
                        <div class="flex justify-between">
                            <span class="font-extrabold">Run #{{ run.id }} · Đề #{{ run.test_id }}</span>
                            <span class="text-[#156153] font-extrabold">{{ run.status }}</span>
                        </div>
                        <div class="text-[#34443E]">Chi phí ước tính: ${{ run.total_cost_usd }}</div>
                    </div>
                </div>
            </div>
        </section>

        <!-- Delete Test Modal -->
        <div
            v-if="deletingTest"
            class="fixed inset-0 z-50 bg-[#111E1A]/70 flex items-center justify-center p-4"
            @click.self="deletingTest = null"
        >
            <div class="max-w-md w-full bg-[#FFFDF9] border-2 border-[#111E1A] rounded-[5px] shadow-[8px_8px_0_#111E1A] p-6 space-y-4">
                <h2 class="font-serif text-xl font-bold text-[#C84B28]">Xác nhận xóa bộ đề?</h2>
                <p class="text-sm text-[#34443E]">
                    Bộ đề <strong>{{ deletingTest.title }}</strong> cùng toàn bộ câu hỏi và lịch sử thi liên quan sẽ bị
                    xóa vĩnh viễn.
                </p>
                <div class="flex gap-3 pt-2">
                    <button type="button" class="btn-stamp btn-stamp-paper flex-1 py-2 text-sm" @click="deletingTest = null">
                        Hủy
                    </button>
                    <button type="button" class="btn-stamp btn-stamp-primary flex-1 py-2 text-sm" @click="confirmDeleteTest">
                        Xóa bộ đề
                    </button>
                </div>
            </div>
        </div>
    </AdminLayout>
</template>
