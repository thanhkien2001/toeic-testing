<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { Filter, Play, Search, X } from 'lucide-vue-next';
import { ref } from 'vue';
import TestDossierCard from '@/components/TestDossierCard.vue';
import PublicLayout from '@/layouts/PublicLayout.vue';
import type { AttemptRecord, ToeicTest } from '@/types/toeic';

const props = defineProps<{
    tests: ToeicTest[];
    activeAttempt?: AttemptRecord | null;
    filters: {
        q: string | null;
        category: string | null;
        difficulty: string | null;
    };
}>();

const searchText = ref(props.filters.q ?? '');
const selectedDifficulty = ref(props.filters.difficulty ?? '');

const difficulties = [
    { value: '', label: 'Tất cả độ khó' },
    { value: 'easy', label: 'Cơ bản 450+' },
    { value: 'standard', label: 'Chuẩn ETS 650+' },
    { value: 'hard', label: 'Nâng cao 800+' },
];

function applyFilters() {
    router.get(
        '/de-thi-toeic',
        {
            q: searchText.value.trim() || undefined,
            difficulty: selectedDifficulty.value || undefined,
        },
        { preserveState: true, replace: true },
    );
}

function selectDifficulty(val: string) {
    selectedDifficulty.value = val;
    applyFilters();
}

function resetFilters() {
    searchText.value = '';
    selectedDifficulty.value = '';
    applyFilters();
}
</script>

<template>
    <PublicLayout>
        <div v-if="activeAttempt" class="border-b-[1.5px] border-[#111E1A] bg-[#FBF0D6]">
            <div class="mx-auto max-w-7xl px-4 sm:px-6 py-3 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div class="flex items-center gap-2.5 text-sm font-bold text-[#111E1A]">
                    <span class="w-2.5 h-2.5 rounded-full bg-[#C84B28] shrink-0 animate-pulse" />
                    <span>
                        Đang làm dở: <strong class="text-[#C84B28]">{{ activeAttempt.test?.title }}</strong>
                        (<span class="tabular-nums">{{ activeAttempt.answered_count }}/{{ activeAttempt.total_questions_assigned }}</span> câu)
                    </span>
                </div>
                <Link :href="`/attempts/${activeAttempt.id}`" class="btn-stamp btn-stamp-primary px-4 py-1.5 text-xs shrink-0">
                    <Play class="w-3.5 h-3.5 fill-current" />
                    Quay lại phòng thi
                </Link>
            </div>
        </div>

        <section class="bg-paper-grid border-b-[1.5px] border-[#14231F]">
            <div class="mx-auto max-w-7xl px-4 sm:px-6 py-12">
                <span class="text-xs font-extrabold text-[#C84B28]">
                    Thư viện đề thi
                </span>
                <h1 class="font-serif text-3xl sm:text-4xl font-bold text-[#14231F] mt-2">
                    Kho Đề Thi Thử TOEIC 2026
                </h1>
                <p class="text-[#34443E] mt-2 max-w-2xl">
                    Chọn Full Test 120 phút để đo điểm chuẩn 10–990 hoặc mở chế độ Practice Mode luyện riêng từng Part
                    bạn cần cải thiện.
                </p>

                <!-- Filter Bar -->
                <div
                    class="mt-8 p-4 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] shadow-[4px_4px_0_rgba(20,35,31,0.12)] flex flex-col lg:flex-row gap-4 items-stretch lg:items-center justify-between"
                >
                    <form class="flex-1 flex gap-2" @submit.prevent="applyFilters">
                        <div class="relative flex-1">
                            <Search class="w-4 h-4 text-[#34443E] absolute left-3 top-1/2 -translate-y-1/2" />
                            <input
                                v-model="searchText"
                                type="text"
                                placeholder="Tìm theo tên đề, chủ đề (văn phòng, logistics...)"
                                class="w-full pl-9 pr-3 py-2 text-sm bg-[#F7F4EE] border border-[#DBD3C5] rounded-[4px] focus:outline-none focus:border-[#14231F]"
                            />
                        </div>
                        <button type="submit" class="btn-stamp btn-stamp-ink px-4 py-2 text-xs">
                            Lọc
                        </button>
                    </form>

                    <div class="flex flex-wrap items-center gap-1.5">
                        <Filter class="w-4 h-4 text-[#34443E] mr-1 hidden sm:inline" />
                        <button
                            v-for="diff in difficulties"
                            :key="diff.value"
                            type="button"
                            class="px-3 py-1.5 text-xs font-bold rounded-[3px] border transition-colors cursor-pointer"
                            :class="
                                selectedDifficulty === diff.value
                                    ? 'bg-[#14231F] text-[#FFFDF9] border-[#14231F]'
                                    : 'bg-[#F7F4EE] text-[#34443E] border-[#DBD3C5] hover:border-[#14231F]'
                            "
                            @click="selectDifficulty(diff.value)"
                        >
                            {{ diff.label }}
                        </button>
                        <button
                            v-if="searchText || selectedDifficulty"
                            type="button"
                            class="p-1.5 text-[#C84B28] hover:bg-[#C84B28]/10 rounded-[3px] cursor-pointer"
                            title="Xóa bộ lọc"
                            @click="resetFilters"
                        >
                            <X class="w-4 h-4" />
                        </button>
                    </div>
                </div>
            </div>
        </section>

        <section class="mx-auto max-w-7xl px-4 sm:px-6 pt-10">
            <div class="flex items-center justify-between mb-6 text-xs font-bold text-[#34443E]">
                <span class="tabular-nums">Hiển thị {{ tests.length }} bộ đề</span>
                <span>Sắp xếp: Mới nhất</span>
            </div>

            <div v-if="tests.length" class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
                <TestDossierCard
                    v-for="(test, idx) in tests"
                    :key="test.id"
                    :test="test"
                    :issue-number="idx + 1"
                />
            </div>

            <div
                v-else
                class="p-12 border-[1.5px] border-dashed border-[#14231F] rounded-[5px] bg-[#FFFDF9] text-center space-y-3"
            >
                <p class="font-serif text-xl font-bold">Không tìm thấy bộ đề phù hợp</p>
                <p class="text-sm text-[#34443E]">Thử đổi từ khóa tìm kiếm hoặc chọn lại mức độ khó.</p>
                <button type="button" class="btn-stamp btn-stamp-paper px-4 py-2 text-xs" @click="resetFilters">
                    Đặt lại bộ lọc
                </button>
            </div>
        </section>
    </PublicLayout>
</template>
