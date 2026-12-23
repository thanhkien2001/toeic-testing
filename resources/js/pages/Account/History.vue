<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { ArrowUpRight, Target, Trophy } from 'lucide-vue-next';
import { computed } from 'vue';
import PublicLayout from '@/layouts/PublicLayout.vue';
import type { AttemptRecord, ToeicTest } from '@/types/toeic';

const props = defineProps<{
    attempts: AttemptRecord[];
    recommendedTests: ToeicTest[];
    targetScore: number;
}>();

const bestScore = computed(() => {
    const scores = props.attempts.map((a) => a.total_score ?? 0).filter((s) => s > 0);
    return scores.length ? Math.max(...scores) : null;
});

const progressToTarget = computed(() => {
    if (!bestScore.value || !props.targetScore) return 0;
    return Math.min(100, Math.round((bestScore.value / props.targetScore) * 100));
});
</script>

<template>
    <PublicLayout>
        <section class="bg-paper-grid border-b-[1.5px] border-[#14231F]">
            <div class="mx-auto max-w-6xl px-4 sm:px-6 py-10">
                <span class="text-xs font-extrabold text-[#156153]">Theo dõi tiến độ</span>
                <h1 class="font-serif text-3xl font-bold mt-1">Lịch sử thi thử &amp; Điểm số</h1>

                <div class="grid grid-cols-1 md:grid-cols-3 gap-5 mt-6">
                    <div class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[4px]">
                        <div class="text-xs font-bold text-[#34443E] flex items-center gap-1.5">
                            <Trophy class="w-4 h-4 text-[#C84B28]" /> Điểm Full Test cao nhất
                        </div>
                        <div class="font-serif text-4xl font-extrabold tabular-nums mt-2">
                            {{ bestScore ?? '—' }} <span class="text-sm font-sans text-[#34443E] font-semibold">/ 990</span>
                        </div>
                    </div>

                    <div class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[4px] md:col-span-2 space-y-3">
                        <div class="flex items-center justify-between text-xs tabular-nums">
                            <span class="flex items-center gap-1.5 font-bold">
                                <Target class="w-4 h-4 text-[#156153]" /> Mục tiêu cá nhân: {{ targetScore }} điểm
                            </span>
                            <span class="font-extrabold text-[#156153]">{{ progressToTarget }}%</span>
                        </div>
                        <div class="h-3 bg-[#EFEAE0] border border-[#14231F] rounded-[2px] overflow-hidden">
                            <div class="h-full bg-[#156153] transition-all" :style="{ width: `${progressToTarget}%` }" />
                        </div>
                        <p class="text-xs font-medium text-[#34443E]">
                            Tổng số lượt làm bài đã lưu: <strong class="font-extrabold tabular-nums text-[#14231F]">{{ attempts.length }}</strong>
                        </p>
                    </div>
                </div>
            </div>
        </section>

        <section class="mx-auto max-w-6xl px-4 sm:px-6 pt-10 space-y-6">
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
        </section>
    </PublicLayout>
</template>
