<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { ArrowUpRight, CheckCircle2, Flag, XCircle } from 'lucide-vue-next';
import { reactive } from 'vue';
import AdminLayout from '@/layouts/AdminLayout.vue';

interface AdminReportRow {
    id: number;
    reason: string;
    message: string | null;
    status: 'open' | 'resolved' | 'dismissed';
    admin_note: string | null;
    test_slug: string;
    test_title: string;
    question_id: number;
    question_number: number;
    part: number;
    question_preview: string;
    reporter: string;
    created_at: string;
}

const props = defineProps<{
    reports: AdminReportRow[];
    counts: {
        open: number;
        resolved: number;
        dismissed: number;
    };
    activeStatus: string;
}>();

const notes = reactive<Record<number, string>>({});
for (const r of props.reports) {
    notes[r.id] = r.admin_note ?? '';
}

const reasonLabels: Record<string, string> = {
    wrong_answer: 'Sai đáp án',
    audio_issue: 'Lỗi file nghe / transcript',
    typo: 'Lỗi chính tả / hiển thị',
    explanation: 'Giải thích chưa rõ',
    other: 'Góp ý khác',
};

function switchTab(status: string) {
    router.get('/admin/reports', { status }, { preserveState: false });
}

function updateReport(id: number, status: 'open' | 'resolved' | 'dismissed') {
    router.patch(
        `/admin/reports/${id}`,
        {
            status,
            admin_note: notes[id] || null,
        },
        { preserveScroll: true },
    );
}
</script>

<template>
    <AdminLayout>
        <section class="bg-paper-grid border-b-[1.5px] border-[#111E1A]">
            <div class="mx-auto max-w-7xl px-4 sm:px-6 py-8 space-y-5">
                <div>
                    <h1 class="font-serif text-3xl font-extrabold text-[#111E1A] flex items-center gap-2.5">
                        <Flag class="w-7 h-7 text-[#C84B28]" /> Hộp thư Báo lỗi Câu hỏi
                    </h1>
                    <p class="text-sm font-medium text-[#34443E] mt-1">
                        Tiếp nhận phản hồi trực tiếp từ người học trên trang kết quả, mở nhanh câu hỏi để sửa và chốt trạng thái.
                    </p>
                </div>

                <div class="flex flex-wrap gap-2">
                    <button
                        v-for="tab in [
                            { id: 'open', label: `Đang mở (${counts.open})` },
                            { id: 'resolved', label: `Đã xử lý (${counts.resolved})` },
                            { id: 'dismissed', label: `Bỏ qua (${counts.dismissed})` },
                            { id: 'all', label: 'Tất cả' },
                        ]"
                        :key="tab.id"
                        type="button"
                        class="px-3.5 py-1.5 rounded-[4px] text-xs font-extrabold tabular-nums border cursor-pointer"
                        :class="
                            activeStatus === tab.id
                                ? 'bg-[#111E1A] text-[#FFFDF9] border-[#111E1A]'
                                : 'bg-[#FFFDF9] text-[#34443E] border-[#CFC6B6] hover:border-[#111E1A]'
                        "
                        @click="switchTab(tab.id)"
                    >
                        {{ tab.label }}
                    </button>
                </div>
            </div>
        </section>

        <section class="mx-auto max-w-7xl px-4 sm:px-6 pt-8">
            <div v-if="reports.length" class="space-y-4">
                <article
                    v-for="r in reports"
                    :key="r.id"
                    class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] space-y-3"
                >
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <div class="flex flex-wrap items-center gap-2">
                            <span class="px-2.5 py-0.5 rounded-[3px] bg-[#C84B28]/12 border border-[#C84B28]/40 text-[#A63A1B] text-xs font-extrabold">
                                {{ reasonLabels[r.reason] || r.reason }}
                            </span>
                            <span class="px-2.5 py-0.5 rounded-[3px] bg-[#111E1A] text-[#FFFDF9] text-xs font-extrabold tabular-nums">
                                Câu {{ r.question_number }} · Part {{ r.part }}
                            </span>
                            <span class="text-sm font-bold text-[#111E1A]">{{ r.test_title }}</span>
                        </div>
                        <span class="text-xs font-semibold tabular-nums text-[#34443E]">
                            {{ r.reporter }} · {{ r.created_at }}
                        </span>
                    </div>

                    <p v-if="r.question_preview" class="text-xs font-medium text-[#34443E] bg-[#F7F4EE] px-3 py-2 rounded-[3px] border border-[#DBD3C5]">
                        {{ r.question_preview }}
                    </p>

                    <p v-if="r.message" class="text-sm font-semibold text-[#111E1A]">
                        Nội dung góp ý: “{{ r.message }}”
                    </p>

                    <div class="pt-2 border-t border-[#DBD3C5] flex flex-col md:flex-row md:items-center gap-3">
                        <input
                            v-model="notes[r.id]"
                            type="text"
                            placeholder="Ghi chú xử lý nội bộ (tùy chọn)..."
                            class="flex-1 px-3 py-1.5 text-xs bg-[#F7F4EE] border border-[#CFC6B6] rounded-[4px]"
                        />
                        <div class="flex flex-wrap items-center gap-2">
                            <Link
                                :href="`/admin/tests/${r.test_slug}/review?part=${r.part}#q-${r.question_number}`"
                                class="btn-stamp btn-stamp-paper px-3 py-1.5 text-xs"
                            >
                                Mở Câu {{ r.question_number }} để sửa
                                <ArrowUpRight class="w-3.5 h-3.5" />
                            </Link>
                            <button
                                v-if="r.status !== 'resolved'"
                                type="button"
                                class="btn-stamp btn-stamp-teal px-3 py-1.5 text-xs"
                                @click="updateReport(r.id, 'resolved')"
                            >
                                <CheckCircle2 class="w-3.5 h-3.5" /> Đã xử lý
                            </button>
                            <button
                                v-if="r.status !== 'dismissed'"
                                type="button"
                                class="px-3 py-1.5 rounded-[4px] border border-[#CFC6B6] bg-[#F7F4EE] hover:border-[#C84B28] text-xs font-bold text-[#34443E] hover:text-[#C84B28] flex items-center gap-1 cursor-pointer"
                                @click="updateReport(r.id, 'dismissed')"
                            >
                                <XCircle class="w-3.5 h-3.5" /> Bỏ qua
                            </button>
                        </div>
                    </div>
                </article>
            </div>

            <div
                v-else
                class="p-12 bg-[#FFFDF9] border-[1.5px] border-dashed border-[#111E1A] rounded-[5px] text-center space-y-2"
            >
                <p class="font-serif text-xl font-bold">Không có báo lỗi nào ở mục này</p>
                <p class="text-sm text-[#34443E]">Khi người học bấm “Báo lỗi” trên trang kết quả, góp ý sẽ hiển thị ngay tại đây.</p>
            </div>
        </section>
    </AdminLayout>
</template>
