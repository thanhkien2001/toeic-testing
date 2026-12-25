<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import {
    Activity,
    ArrowUpRight,
    Award,
    BookOpen,
    Flag,
    TrendingUp,
    Users,
} from 'lucide-vue-next';
import { computed } from 'vue';
import AdminLayout from '@/layouts/AdminLayout.vue';

interface DailyActivityItem {
    date: string;
    label: string;
    started: number;
    completed: number;
}

interface TopTestItem {
    id: number;
    title: string;
    slug: string;
    difficulty: string;
    status: string;
    attempt_count: number;
    total_questions: number;
}

interface RecentAttemptItem {
    id: number;
    learner: string;
    test_title: string;
    mode: string;
    status: string;
    total_score: number | null;
    accuracy_percent: string | number | null;
    started_at: string;
}

interface RecentReportItem {
    id: number;
    reason: string;
    message: string | null;
    test_slug: string;
    test_title: string;
    question_number: number;
    part: number;
    created_at: string;
}

const props = defineProps<{
    kpis: {
        total_users: number;
        new_users_7d: number;
        total_tests: number;
        published_tests: number;
        total_questions: number;
        total_attempts: number;
        completed_attempts: number;
        completion_rate: number;
        avg_full_score: number | null;
        open_reports_count: number;
    };
    dailyActivity: DailyActivityItem[];
    topTests: TopTestItem[];
    recentAttempts: RecentAttemptItem[];
    recentReports: RecentReportItem[];
}>();

const maxDailyStarted = computed(() =>
    Math.max(1, ...props.dailyActivity.map((d) => d.started)),
);

const reasonLabels: Record<string, string> = {
    wrong_answer: 'Sai đáp án',
    audio_issue: 'Lỗi file nghe / transcript',
    typo: 'Lỗi chính tả / hiển thị',
    explanation: 'Giải thích chưa rõ',
    other: 'Góp ý khác',
};
</script>

<template>
    <AdminLayout>
        <section class="bg-paper-grid border-b-[1.5px] border-[#111E1A]">
            <div class="mx-auto max-w-7xl px-4 sm:px-6 py-8 space-y-6">
                <div>
                    <h1 class="font-serif text-3xl font-extrabold text-[#111E1A]">Tổng quan hệ thống</h1>
                    <p class="text-sm font-medium text-[#34443E] mt-1">
                        Theo dõi thành viên, lượt làm bài, kho đề và các báo lỗi câu hỏi mới nhất.
                    </p>
                </div>

                <!-- 4 KPI Cards -->
                <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
                    <Link
                        href="/admin/users"
                        class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] shadow-[3px_3px_0_rgba(17,30,26,0.12)] hover:-translate-y-0.5 transition-transform"
                    >
                        <div class="flex items-center justify-between text-xs font-bold text-[#34443E]">
                            <span>Thành viên</span>
                            <Users class="w-4 h-4 text-[#11574A]" />
                        </div>
                        <div class="font-serif text-4xl font-extrabold tabular-nums mt-2">
                            {{ kpis.total_users }}
                        </div>
                        <div class="text-xs font-bold text-[#11574A] mt-1 tabular-nums">
                            +{{ kpis.new_users_7d }} trong 7 ngày qua
                        </div>
                    </Link>

                    <div class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] shadow-[3px_3px_0_rgba(17,30,26,0.12)]">
                        <div class="flex items-center justify-between text-xs font-bold text-[#34443E]">
                            <span>Lượt làm bài</span>
                            <Activity class="w-4 h-4 text-[#C84B28]" />
                        </div>
                        <div class="font-serif text-4xl font-extrabold tabular-nums mt-2">
                            {{ kpis.total_attempts }}
                        </div>
                        <div class="text-xs font-bold text-[#34443E] mt-1 tabular-nums">
                            {{ kpis.completed_attempts }} đã nộp ({{ kpis.completion_rate }}%)
                        </div>
                    </div>

                    <Link
                        href="/admin/tests"
                        class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] shadow-[3px_3px_0_rgba(17,30,26,0.12)] hover:-translate-y-0.5 transition-transform"
                    >
                        <div class="flex items-center justify-between text-xs font-bold text-[#34443E]">
                            <span>Kho đề &amp; Điểm TB</span>
                            <Award class="w-4 h-4 text-[#B87A10]" />
                        </div>
                        <div class="font-serif text-4xl font-extrabold tabular-nums mt-2">
                            {{ kpis.published_tests }}<span class="text-lg font-sans text-[#34443E]">/{{ kpis.total_tests }} đề</span>
                        </div>
                        <div class="text-xs font-bold text-[#34443E] mt-1 tabular-nums">
                            {{ kpis.total_questions }} câu · Điểm TB: {{ kpis.avg_full_score ?? '—' }}
                        </div>
                    </Link>

                    <Link
                        href="/admin/reports"
                        class="p-5 border-[1.5px] rounded-[5px] shadow-[3px_3px_0_rgba(17,30,26,0.12)] hover:-translate-y-0.5 transition-transform"
                        :class="
                            kpis.open_reports_count > 0
                                ? 'bg-[#FBF0D6] border-[#C84B28]'
                                : 'bg-[#FFFDF9] border-[#111E1A]'
                        "
                    >
                        <div class="flex items-center justify-between text-xs font-bold text-[#34443E]">
                            <span>Báo lỗi chờ xử lý</span>
                            <Flag class="w-4 h-4 text-[#C84B28]" />
                        </div>
                        <div
                            class="font-serif text-4xl font-extrabold tabular-nums mt-2"
                            :class="kpis.open_reports_count > 0 ? 'text-[#C84B28]' : 'text-[#11574A]'"
                        >
                            {{ kpis.open_reports_count }}
                        </div>
                        <div class="text-xs font-bold text-[#34443E] mt-1">
                            {{ kpis.open_reports_count > 0 ? 'Nhấn để mở hộp thư báo lỗi →' : 'Không có báo lỗi tồn đọng' }}
                        </div>
                    </Link>
                </div>
            </div>
        </section>

        <section class="mx-auto max-w-7xl px-4 sm:px-6 pt-8 space-y-8">
            <!-- 7-Day Activity Chart + Top Tests -->
            <div class="grid grid-cols-1 lg:grid-cols-12 gap-6">
                <div class="lg:col-span-7 p-6 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] space-y-4">
                    <div class="flex items-center justify-between">
                        <h2 class="font-serif text-xl font-bold flex items-center gap-2">
                            <TrendingUp class="w-5 h-5 text-[#11574A]" /> Lượt làm bài 7 ngày gần nhất
                        </h2>
                        <div class="flex items-center gap-3 text-xs font-bold text-[#34443E]">
                            <span class="flex items-center gap-1"><i class="w-2.5 h-2.5 bg-[#CFC6B6] inline-block rounded-[2px]" /> Bắt đầu</span>
                            <span class="flex items-center gap-1"><i class="w-2.5 h-2.5 bg-[#11574A] inline-block rounded-[2px]" /> Đã nộp</span>
                        </div>
                    </div>

                    <div class="grid grid-cols-7 gap-2.5 items-end h-44 pt-4">
                        <div
                            v-for="day in dailyActivity"
                            :key="day.date"
                            class="flex flex-col items-center gap-1.5 h-full justify-end"
                        >
                            <span class="text-xs font-extrabold tabular-nums text-[#111E1A]">
                                {{ day.started }}
                            </span>
                            <div class="w-full max-w-[38px] h-28 bg-[#F7F4EE] border border-[#DBD3C5] rounded-[3px] flex flex-col justify-end overflow-hidden relative">
                                <div
                                    class="w-full bg-[#CFC6B6] transition-all"
                                    :style="{ height: `${Math.round((day.started / maxDailyStarted) * 100)}%` }"
                                />
                                <div
                                    class="w-full bg-[#11574A] absolute bottom-0 left-0 right-0 transition-all"
                                    :style="{ height: `${Math.round((day.completed / maxDailyStarted) * 100)}%` }"
                                />
                            </div>
                            <span class="text-xs font-bold tabular-nums text-[#34443E]">{{ day.label }}</span>
                        </div>
                    </div>
                </div>

                <!-- Top Tests -->
                <div class="lg:col-span-5 p-6 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] space-y-4">
                    <div class="flex items-center justify-between">
                        <h2 class="font-serif text-xl font-bold flex items-center gap-2">
                            <BookOpen class="w-5 h-5 text-[#C84B28]" /> Đề thi phổ biến nhất
                        </h2>
                        <Link href="/admin/tests" class="text-xs font-extrabold text-[#C84B28] hover:underline">
                            Quản lý →
                        </Link>
                    </div>
                    <div class="divide-y divide-[#DBD3C5]">
                        <div
                            v-for="t in topTests"
                            :key="t.id"
                            class="py-2.5 flex items-center justify-between gap-3"
                        >
                            <div class="min-w-0">
                                <Link
                                    :href="`/admin/tests/${t.slug}/review`"
                                    class="text-sm font-bold text-[#111E1A] hover:text-[#C84B28] truncate block"
                                >
                                    {{ t.title }}
                                </Link>
                                <span class="text-xs font-semibold text-[#34443E]">
                                    {{ t.difficulty }} · {{ t.total_questions }} câu
                                </span>
                            </div>
                            <span class="shrink-0 px-2.5 py-0.5 rounded-[3px] bg-[#E0F0EB] text-[#11574A] text-xs font-extrabold tabular-nums">
                                {{ t.attempt_count }} lượt
                            </span>
                        </div>
                    </div>
                </div>
            </div>

            <!-- Open Reports + Recent Attempts -->
            <div class="grid grid-cols-1 lg:grid-cols-12 gap-6">
                <div class="lg:col-span-5 p-6 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] space-y-4">
                    <div class="flex items-center justify-between">
                        <h2 class="font-serif text-xl font-bold">Báo lỗi câu hỏi mới nhất</h2>
                        <Link href="/admin/reports" class="text-xs font-extrabold text-[#C84B28] hover:underline">
                            Tất cả →
                        </Link>
                    </div>

                    <div v-if="recentReports.length" class="space-y-3">
                        <div
                            v-for="r in recentReports"
                            :key="r.id"
                            class="p-3.5 rounded-[4px] bg-[#F7F4EE] border border-[#DBD3C5] space-y-1.5"
                        >
                            <div class="flex items-center justify-between gap-2 text-xs">
                                <span class="px-2 py-0.5 rounded-[3px] bg-[#C84B28]/12 text-[#A63A1B] font-extrabold">
                                    {{ reasonLabels[r.reason] || r.reason }}
                                </span>
                                <span class="font-bold text-[#34443E] tabular-nums">{{ r.created_at }}</span>
                            </div>
                            <div class="text-xs font-extrabold text-[#111E1A]">
                                {{ r.test_title }} · Câu {{ r.question_number }} (Part {{ r.part }})
                            </div>
                            <p v-if="r.message" class="text-xs text-[#34443E] line-clamp-2">{{ r.message }}</p>
                            <Link
                                :href="`/admin/tests/${r.test_slug}/review?part=${r.part}#q-${r.question_number}`"
                                class="inline-flex items-center gap-1 text-xs font-extrabold text-[#11574A] hover:underline"
                            >
                                Mở câu hỏi để sửa <ArrowUpRight class="w-3.5 h-3.5" />
                            </Link>
                        </div>
                    </div>
                    <p v-else class="text-sm font-medium text-[#34443E] py-4">
                        Hiện chưa có báo lỗi câu hỏi nào chờ xử lý.
                    </p>
                </div>

                <div class="lg:col-span-7 p-6 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] space-y-4">
                    <h2 class="font-serif text-xl font-bold">Lượt làm bài gần đây</h2>
                    <div v-if="recentAttempts.length" class="overflow-x-auto">
                        <table class="w-full text-xs sm:text-sm">
                            <thead class="border-b-[1.5px] border-[#111E1A] text-xs font-extrabold text-[#34443E]">
                                <tr>
                                    <th class="py-2 text-left">Học viên</th>
                                    <th class="py-2 text-left">Bộ đề</th>
                                    <th class="py-2 text-right">Kết quả</th>
                                    <th class="py-2 text-right">Thời gian</th>
                                </tr>
                            </thead>
                            <tbody class="divide-y divide-[#DBD3C5]">
                                <tr v-for="att in recentAttempts" :key="att.id">
                                    <td class="py-2.5 font-bold">{{ att.learner }}</td>
                                    <td class="py-2.5 text-[#34443E] truncate max-w-[220px]">{{ att.test_title }}</td>
                                    <td class="py-2.5 text-right font-extrabold tabular-nums text-[#11574A]">
                                        <span v-if="att.total_score !== null">{{ att.total_score }}/990</span>
                                        <span v-else-if="att.accuracy_percent !== null">{{ att.accuracy_percent }}%</span>
                                        <span v-else class="text-[#C84B28]">Đang làm</span>
                                    </td>
                                    <td class="py-2.5 text-right font-semibold tabular-nums text-[#34443E]">
                                        {{ att.started_at }}
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                    <p v-else class="text-sm font-medium text-[#34443E] py-4">Chưa có lượt làm bài nào.</p>
                </div>
            </div>
        </section>
    </AdminLayout>
</template>
