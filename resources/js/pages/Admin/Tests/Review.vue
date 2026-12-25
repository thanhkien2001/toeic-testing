<script setup lang="ts">
import { Link, router, useForm, usePage } from '@inertiajs/vue3';
import {
    AlertCircle,
    ArrowLeft,
    Check,
    CheckCircle2,
    Pencil,
    Rocket,
    Save,
    Settings2,
    Trash2,
    X,
} from 'lucide-vue-next';
import { computed, onMounted, ref } from 'vue';
import AdminLayout from '@/layouts/AdminLayout.vue';
import type {
    AiGenerationRun,
    AiGenerationStep,
    ReviewGroupDto,
    ReviewQuestionDto,
    SharedPageProps,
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

const page = usePage<SharedPageProps>();
const isAdmin = computed(() => page.props.auth?.user?.role === 'admin');

const showMetaEditor = ref(false);
const showDeleteModal = ref(false);
const selectedPart = ref<number | null>(null);
const editingQuestionId = ref<number | null>(null);

const publishForm = useForm({
    strict_200_mode: false,
});

const metaForm = useForm({
    title: props.test.title,
    difficulty: props.test.difficulty,
    category: props.test.category,
    status: props.test.status,
    duration_minutes: props.test.duration_minutes,
    summary: props.test.summary ?? '',
    meta_title: props.test.meta_title ?? '',
    meta_description: props.test.meta_description ?? '',
});

const questionForm = useForm({
    content: '',
    option_a: '',
    option_b: '',
    option_c: '',
    option_d: '',
    correct_option: 'A',
    transcript: '',
    explanation: '',
});

const filteredQuestions = computed(() => {
    if (selectedPart.value === null) return props.questions;
    return props.questions.filter((q) => q.part === selectedPart.value);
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

function saveTestMeta() {
    metaForm.patch(`/admin/tests/${props.test.slug}`, {
        preserveScroll: true,
        onSuccess: () => {
            showMetaEditor.value = false;
        },
    });
}

function deleteTestNow() {
    showDeleteModal.value = false;
    router.delete(`/admin/tests/${props.test.slug}`);
}

function openQuestionEditor(q: ReviewQuestionDto) {
    editingQuestionId.value = q.id;
    questionForm.content = q.content ?? '';
    questionForm.option_a = q.options?.A ?? '';
    questionForm.option_b = q.options?.B ?? '';
    questionForm.option_c = q.options?.C ?? '';
    questionForm.option_d = q.options?.D ?? '';
    questionForm.correct_option = q.correct_option;
    questionForm.transcript = q.transcript ?? '';
    questionForm.explanation = q.explanation ?? '';
}

function saveQuestion(qId: number) {
    questionForm.patch(`/admin/questions/${qId}`, {
        preserveScroll: true,
        onSuccess: () => {
            editingQuestionId.value = null;
        },
    });
}

onMounted(() => {
    if (typeof window === 'undefined') return;
    const params = new URLSearchParams(window.location.search);
    const p = Number(params.get('part'));
    if (p >= 1 && p <= 7) {
        selectedPart.value = p;
    }
    if (window.location.hash) {
        setTimeout(() => {
            const el = document.querySelector(window.location.hash);
            el?.scrollIntoView({ behavior: 'smooth', block: 'center' });
        }, 120);
    }
});
</script>

<template>
    <AdminLayout>
        <section class="bg-paper-grid border-b-[1.5px] border-[#14231F]">
            <div class="mx-auto max-w-6xl px-4 sm:px-6 py-8 space-y-5">
                <Link href="/admin/tests" class="inline-flex items-center gap-1.5 text-xs font-bold text-[#34443E] hover:text-[#C84B28]">
                    <ArrowLeft class="w-3.5 h-3.5" /> Quay lại danh sách đề
                </Link>

                <div class="flex flex-col lg:flex-row lg:items-center justify-between gap-4">
                    <div>
                        <span class="seal-tag text-[#C84B28] bg-[#FFFDF9]">{{ test.status }}</span>
                        <h1 class="font-serif text-3xl font-bold mt-2">{{ test.title }}</h1>
                        <p class="text-xs font-semibold tabular-nums text-[#34443E] mt-1">
                            {{ questions.length }} câu hỏi · {{ groups.length }} nhóm câu hỏi · /de-thi-toeic/{{ test.slug }}
                        </p>
                    </div>

                    <div class="flex flex-wrap gap-2">
                        <button
                            type="button"
                            class="btn-stamp btn-stamp-paper px-3.5 py-2 text-xs"
                            @click="showMetaEditor = !showMetaEditor"
                        >
                            <Settings2 class="w-4 h-4" />
                            {{ showMetaEditor ? 'Đóng form sửa đề' : 'Sửa thông tin & SEO' }}
                        </button>
                        <button
                            v-if="test.status !== 'published'"
                            type="button"
                            :disabled="publishForm.processing || !strictValidation.is_valid"
                            class="btn-stamp btn-stamp-primary px-3.5 py-2 text-xs"
                            @click="publishNow(true)"
                        >
                            <Rocket class="w-4 h-4" /> Xuất bản Full 200
                        </button>
                        <button
                            v-if="isAdmin"
                            type="button"
                            class="px-3 py-2 rounded-[4px] border-[1.5px] border-[#C84B28] bg-[#FFFDF9] text-[#C84B28] hover:bg-[#C84B28] hover:text-white text-xs font-bold flex items-center gap-1 cursor-pointer transition-colors"
                            @click="showDeleteModal = true"
                        >
                            <Trash2 class="w-3.5 h-3.5" /> Xóa đề
                        </button>
                    </div>
                </div>

                <!-- Test Metadata & SEO Editor -->
                <form
                    v-if="showMetaEditor"
                    class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] shadow-[5px_5px_0_#111E1A] space-y-4"
                    @submit.prevent="saveTestMeta"
                >
                    <h2 class="font-serif text-lg font-bold">Chỉnh sửa thông tin bộ đề &amp; Thẻ SEO</h2>
                    <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold mb-1">Tiêu đề bộ đề</label>
                            <input
                                v-model="metaForm.title"
                                type="text"
                                required
                                class="w-full px-3 py-2 text-sm bg-[#F7F4EE] border border-[#14231F] rounded-[4px]"
                            />
                        </div>
                        <div>
                            <label class="block text-xs font-bold mb-1">Độ khó</label>
                            <select v-model="metaForm.difficulty" class="w-full px-3 py-2 text-sm bg-[#F7F4EE] border border-[#14231F] rounded-[4px]">
                                <option value="easy">Cơ bản (450+)</option>
                                <option value="standard">Chuẩn ETS (650+)</option>
                                <option value="hard">Nâng cao (800+)</option>
                            </select>
                        </div>
                        <div>
                            <label class="block text-xs font-bold mb-1">Trạng thái hiển thị</label>
                            <select v-model="metaForm.status" class="w-full px-3 py-2 text-sm bg-[#F7F4EE] border border-[#14231F] rounded-[4px]">
                                <option value="draft">Nháp (Draft)</option>
                                <option value="reviewing">Đang duyệt (Reviewing)</option>
                                <option value="published" :disabled="!isAdmin">Xuất bản (Published)</option>
                                <option value="archived">Ẩn lưu trữ (Archived)</option>
                            </select>
                        </div>
                        <div>
                            <label class="block text-xs font-bold mb-1">Nhóm chuyên mục</label>
                            <input
                                v-model="metaForm.category"
                                type="text"
                                required
                                class="w-full px-3 py-2 text-sm bg-[#F7F4EE] border border-[#14231F] rounded-[4px]"
                            />
                        </div>
                        <div>
                            <label class="block text-xs font-bold mb-1">Thời lượng Full Test (phút)</label>
                            <input
                                v-model.number="metaForm.duration_minutes"
                                type="number"
                                min="5"
                                max="240"
                                required
                                class="w-full px-3 py-2 text-sm bg-[#F7F4EE] border border-[#14231F] rounded-[4px]"
                            />
                        </div>
                        <div class="md:col-span-2">
                            <label class="block text-xs font-bold mb-1">Mô tả ngắn (Summary hiển thị trên thẻ đề)</label>
                            <textarea
                                v-model="metaForm.summary"
                                rows="2"
                                class="w-full px-3 py-2 text-sm bg-[#F7F4EE] border border-[#14231F] rounded-[4px]"
                            />
                        </div>
                        <div>
                            <label class="block text-xs font-bold mb-1">SEO Meta Title</label>
                            <input
                                v-model="metaForm.meta_title"
                                type="text"
                                class="w-full px-3 py-2 text-sm bg-[#F7F4EE] border border-[#14231F] rounded-[4px]"
                            />
                        </div>
                        <div>
                            <label class="block text-xs font-bold mb-1">SEO Meta Description</label>
                            <input
                                v-model="metaForm.meta_description"
                                type="text"
                                class="w-full px-3 py-2 text-sm bg-[#F7F4EE] border border-[#14231F] rounded-[4px]"
                            />
                        </div>
                    </div>

                    <div class="flex items-center gap-3 pt-1">
                        <button type="submit" :disabled="metaForm.processing" class="btn-stamp btn-stamp-teal px-4 py-2 text-xs">
                            <Save class="w-4 h-4" />
                            {{ metaForm.processing ? 'Đang lưu...' : 'Lưu thông tin bộ đề' }}
                        </button>
                        <button
                            type="button"
                            class="px-3 py-2 text-xs font-bold text-[#34443E] hover:text-[#111E1A] cursor-pointer"
                            @click="showMetaEditor = false"
                        >
                            Đóng
                        </button>
                    </div>
                </form>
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
                    <p v-else class="text-xs text-[#34443E]">Đề thi này được import từ bộ dữ liệu chuẩn.</p>
                </div>
            </div>

            <!-- Question Inspection & Inline Hot-Edit List -->
            <div class="space-y-4">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <h2 class="font-serif text-2xl font-bold">
                        Danh sách câu hỏi ({{ filteredQuestions.length }}/{{ questions.length }})
                    </h2>
                    <div class="flex flex-wrap gap-1.5">
                        <button
                            type="button"
                            class="px-2.5 py-1 rounded-[3px] text-xs font-bold border cursor-pointer"
                            :class="
                                selectedPart === null
                                    ? 'bg-[#111E1A] text-[#FFFDF9] border-[#111E1A]'
                                    : 'bg-[#FFFDF9] text-[#34443E] border-[#DBD3C5]'
                            "
                            @click="selectedPart = null"
                        >
                            Tất cả
                        </button>
                        <button
                            v-for="p in [1, 2, 3, 4, 5, 6, 7]"
                            :key="p"
                            type="button"
                            class="px-2.5 py-1 rounded-[3px] text-xs font-bold tabular-nums border cursor-pointer"
                            :class="
                                selectedPart === p
                                    ? 'bg-[#11574A] text-[#FFFDF9] border-[#11574A]'
                                    : 'bg-[#FFFDF9] text-[#34443E] border-[#DBD3C5]'
                            "
                            @click="selectedPart = p"
                        >
                            Part {{ p }}
                        </button>
                    </div>
                </div>

                <div class="space-y-3">
                    <div
                        v-for="q in filteredQuestions"
                        :id="`q-${q.question_number}`"
                        :key="q.id"
                        class="p-4 bg-[#FFFDF9] border-[1.5px] rounded-[5px] space-y-2.5 text-sm"
                        :class="editingQuestionId === q.id ? 'border-[#C84B28] shadow-[4px_4px_0_#C84B28]' : 'border-[#DBD3C5]'"
                    >
                        <div class="flex flex-wrap items-center justify-between gap-2 text-xs tabular-nums">
                            <span class="font-extrabold">Câu {{ q.question_number }} · Part {{ q.part }}</span>
                            <div class="flex items-center gap-2">
                                <span class="px-2 py-0.5 bg-[#E3F1ED] text-[#156153] font-extrabold rounded-[3px]">
                                    Đáp án: {{ q.correct_option }}
                                </span>
                                <button
                                    v-if="editingQuestionId !== q.id"
                                    type="button"
                                    class="px-2.5 py-0.5 rounded-[3px] border border-[#CFC6B6] bg-[#F7F4EE] hover:border-[#111E1A] text-[#111E1A] font-bold flex items-center gap-1 cursor-pointer"
                                    @click="openQuestionEditor(q)"
                                >
                                    <Pencil class="w-3 h-3" /> Sửa câu này
                                </button>
                                <button
                                    v-else
                                    type="button"
                                    class="px-2 py-0.5 rounded-[3px] border border-[#DBD3C5] text-[#34443E] font-bold flex items-center gap-1 cursor-pointer"
                                    @click="editingQuestionId = null"
                                >
                                    <X class="w-3 h-3" /> Đóng
                                </button>
                            </div>
                        </div>

                        <!-- Read View -->
                        <template v-if="editingQuestionId !== q.id">
                            <p v-if="q.content" class="font-semibold leading-relaxed">
                                <template v-for="(seg, idx) in splitBlanks(q.content)" :key="idx">
                                    <span v-if="seg.isBlank" class="exam-blank" aria-label="chỗ trống" />
                                    <template v-else>{{ seg.text }}</template>
                                </template>
                            </p>
                            <div v-if="q.part >= 3" class="grid grid-cols-1 sm:grid-cols-2 gap-1.5 text-xs text-[#34443E]">
                                <div v-for="k in ['A', 'B', 'C', 'D']" :key="k">
                                    <strong :class="q.correct_option === k ? 'text-[#11574A]' : ''">({{ k }})</strong>
                                    {{ q.options?.[k] }}
                                </div>
                            </div>
                            <p v-if="q.explanation" class="text-xs text-[#34443E]">Giải thích: {{ q.explanation }}</p>
                        </template>

                        <!-- Inline Hot-Edit Form -->
                        <form v-else class="space-y-3 pt-2 border-t border-[#DBD3C5]" @submit.prevent="saveQuestion(q.id)">
                            <div v-if="q.part >= 3">
                                <label class="block text-xs font-bold mb-1">Nội dung câu hỏi</label>
                                <input
                                    v-model="questionForm.content"
                                    type="text"
                                    class="w-full px-3 py-1.5 text-sm bg-[#F7F4EE] border border-[#14231F] rounded-[4px]"
                                />
                            </div>

                            <div v-if="q.part >= 3" class="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
                                <div>
                                    <label class="block text-xs font-bold mb-1">Phương án A</label>
                                    <input v-model="questionForm.option_a" type="text" class="w-full px-2.5 py-1.5 text-xs bg-[#F7F4EE] border border-[#CFC6B6] rounded-[4px]" />
                                </div>
                                <div>
                                    <label class="block text-xs font-bold mb-1">Phương án B</label>
                                    <input v-model="questionForm.option_b" type="text" class="w-full px-2.5 py-1.5 text-xs bg-[#F7F4EE] border border-[#CFC6B6] rounded-[4px]" />
                                </div>
                                <div>
                                    <label class="block text-xs font-bold mb-1">Phương án C</label>
                                    <input v-model="questionForm.option_c" type="text" class="w-full px-2.5 py-1.5 text-xs bg-[#F7F4EE] border border-[#CFC6B6] rounded-[4px]" />
                                </div>
                                <div>
                                    <label class="block text-xs font-bold mb-1">Phương án D</label>
                                    <input v-model="questionForm.option_d" type="text" class="w-full px-2.5 py-1.5 text-xs bg-[#F7F4EE] border border-[#CFC6B6] rounded-[4px]" />
                                </div>
                            </div>

                            <div class="grid grid-cols-1 sm:grid-cols-3 gap-3 items-end">
                                <div>
                                    <label class="block text-xs font-bold mb-1">Đáp án đúng</label>
                                    <select
                                        v-model="questionForm.correct_option"
                                        class="w-full px-3 py-1.5 text-xs font-extrabold bg-[#E0F0EB] border border-[#11574A] rounded-[4px]"
                                    >
                                        <option value="A">A</option>
                                        <option value="B">B</option>
                                        <option value="C">C</option>
                                        <option v-if="q.part !== 2" value="D">D</option>
                                    </select>
                                </div>
                            </div>

                            <div v-if="q.part <= 2">
                                <label class="block text-xs font-bold mb-1">Transcript (Lời thoại tiếng Anh)</label>
                                <textarea
                                    v-model="questionForm.transcript"
                                    rows="4"
                                    class="w-full px-3 py-1.5 text-xs bg-[#F7F4EE] border border-[#CFC6B6] rounded-[4px]"
                                />
                            </div>

                            <div>
                                <label class="block text-xs font-bold mb-1">Giải thích chi tiết (Tiếng Việt)</label>
                                <textarea
                                    v-model="questionForm.explanation"
                                    rows="3"
                                    class="w-full px-3 py-1.5 text-xs bg-[#F7F4EE] border border-[#CFC6B6] rounded-[4px]"
                                />
                            </div>

                            <div class="flex items-center gap-2">
                                <button
                                    type="submit"
                                    :disabled="questionForm.processing"
                                    class="btn-stamp btn-stamp-teal px-3.5 py-1.5 text-xs"
                                >
                                    <Check class="w-3.5 h-3.5" />
                                    {{ questionForm.processing ? 'Đang lưu...' : 'Lưu Câu ' + q.question_number }}
                                </button>
                                <button
                                    type="button"
                                    class="px-3 py-1.5 text-xs font-bold text-[#34443E] cursor-pointer"
                                    @click="editingQuestionId = null"
                                >
                                    Hủy
                                </button>
                            </div>
                        </form>
                    </div>
                </div>
            </div>
        </section>

        <!-- Delete Test Modal -->
        <div
            v-if="showDeleteModal"
            class="fixed inset-0 z-50 bg-[#111E1A]/70 flex items-center justify-center p-4"
            @click.self="showDeleteModal = false"
        >
            <div class="max-w-md w-full bg-[#FFFDF9] border-2 border-[#111E1A] rounded-[5px] shadow-[8px_8px_0_#111E1A] p-6 space-y-4">
                <h2 class="font-serif text-xl font-bold text-[#C84B28]">Xác nhận xóa bộ đề?</h2>
                <p class="text-sm text-[#34443E]">
                    Bộ đề <strong>{{ test.title }}</strong> và toàn bộ câu hỏi bên trong sẽ bị xóa vĩnh viễn.
                </p>
                <div class="flex gap-3 pt-2">
                    <button type="button" class="btn-stamp btn-stamp-paper flex-1 py-2 text-sm" @click="showDeleteModal = false">
                        Hủy
                    </button>
                    <button type="button" class="btn-stamp btn-stamp-primary flex-1 py-2 text-sm" @click="deleteTestNow">
                        Xác nhận xóa
                    </button>
                </div>
            </div>
        </div>
    </AdminLayout>
</template>
