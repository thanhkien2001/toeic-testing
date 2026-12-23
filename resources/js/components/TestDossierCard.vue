<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { ArrowUpRight, Clock, Headphones, Users } from 'lucide-vue-next';
import { computed } from 'vue';
import type { ToeicTest } from '@/types/toeic';

const props = defineProps<{
    test: ToeicTest;
    issueNumber?: number;
}>();

const spineClass = computed(() => {
    if (props.test.difficulty === 'hard') return 'bg-[#C84B28]';
    if (props.test.difficulty === 'easy') return 'bg-[#C98A1A]';
    return 'bg-[#156153]';
});

const difficultyLabel = computed(() => {
    if (props.test.difficulty === 'hard') return 'Nâng cao 800+';
    if (props.test.difficulty === 'easy') return 'Cơ bản 450+';
    return 'Chuẩn ETS 650+';
});

const paddedIssue = computed(() => {
    const match = props.test.slug.match(/test-(\d+)$/);
    if (match) return match[1].padStart(2, '0');
    return String(props.issueNumber ?? props.test.id).padStart(2, '0');
});
</script>

<template>
    <article class="dossier-card flex overflow-hidden group">
        <!-- Left Archival Spine -->
        <div class="w-2.5 shrink-0" :class="spineClass" />

        <div class="flex-1 p-5 sm:p-6 flex flex-col justify-between gap-4">
            <div class="space-y-3">
                <div class="flex items-center justify-between gap-2">
                    <span class="text-xs font-extrabold tabular-nums text-[#34443E]">
                        Đề số {{ paddedIssue }}
                    </span>
                    <span
                        class="seal-tag"
                        :class="
                            test.difficulty === 'hard'
                                ? 'text-[#C84B28] bg-[#C84B28]/8'
                                : test.difficulty === 'easy'
                                  ? 'text-[#8F5D0A] bg-[#FBF0D6]'
                                  : 'text-[#11574A] bg-[#E0F0EB]'
                        "
                    >
                        {{ difficultyLabel }}
                    </span>
                </div>

                <!-- Editorial Title -->
                <Link :href="`/de-thi-toeic/${test.slug}`" prefetch class="block">
                    <h3
                        class="font-serif text-xl font-bold leading-snug text-[#14231F] group-hover:text-[#C84B28] transition-colors"
                    >
                        {{ test.title }}
                    </h3>
                </Link>

                <!-- Summary -->
                <p class="text-sm text-[#34443E] line-clamp-2 leading-relaxed">
                    {{
                        test.summary ||
                        'Bộ đề 200 câu chuẩn định dạng TOEIC mới nhất, đầy đủ 7 Part kèm phân tích kỹ năng và giải thích tiếng Việt.'
                    }}
                </p>

                <!-- Tags -->
                <div v-if="test.tags?.length" class="flex flex-wrap gap-1.5 pt-1">
                    <span
                        v-for="tag in test.tags.slice(0, 4)"
                        :key="tag"
                        class="px-2 py-0.5 text-xs font-semibold bg-[#F7F4EE] border border-[#DBD3C5] text-[#34443E] rounded-[3px]"
                    >
                        #{{ tag }}
                    </span>
                </div>
            </div>

            <!-- Metadata Ledger + CTA -->
            <div class="pt-4 border-t border-[#DBD3C5] flex items-center justify-between gap-3">
                <div class="flex items-center gap-3.5 text-xs font-bold tabular-nums text-[#34443E]">
                    <span class="inline-flex items-center gap-1">
                        <Clock class="w-3.5 h-3.5 text-[#14231F]" />
                        {{ test.duration_minutes }}p
                    </span>
                    <span class="inline-flex items-center gap-1">
                        <Headphones class="w-3.5 h-3.5 text-[#156153]" />
                        {{ test.total_questions }} câu
                    </span>
                    <span class="inline-flex items-center gap-1">
                        <Users class="w-3.5 h-3.5 text-[#C84B28]" />
                        {{ test.attempt_count }}
                    </span>
                </div>

                <Link
                    :href="`/de-thi-toeic/${test.slug}`"
                    prefetch
                    class="inline-flex items-center gap-1 text-xs font-extrabold text-[#111E1A] group-hover:text-[#C84B28] transition-colors"
                >
                    Làm đề
                    <ArrowUpRight class="w-4 h-4 transition-transform group-hover:translate-x-0.5 group-hover:-translate-y-0.5" />
                </Link>
            </div>
        </div>
    </article>
</template>
