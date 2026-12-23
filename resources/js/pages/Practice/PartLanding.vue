<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { Lightbulb, Play } from 'lucide-vue-next';
import PublicLayout from '@/layouts/PublicLayout.vue';
import type { ToeicTest } from '@/types/toeic';

const props = defineProps<{
    part: number;
    partInfo: {
        part: number;
        title: string;
        subtitle: string;
        skill_group: string;
        question_range: string;
        tips: string[];
    };
    tests: ToeicTest[];
}>();

function startPartPractice(slug: string) {
    router.post(`/de-thi-toeic/${slug}/start`, {
        mode: 'practice',
        selected_parts: [props.part],
        time_limit_minutes: props.part >= 5 ? 25 : 20,
    });
}
</script>

<template>
    <PublicLayout>
        <section class="bg-paper-grid border-b-[1.5px] border-[#14231F]">
            <div class="mx-auto max-w-6xl px-4 sm:px-6 py-12 space-y-6">
                <!-- Part Switcher Bar -->
                <div class="flex flex-wrap gap-1.5">
                    <Link
                        v-for="p in [1, 2, 3, 4, 5, 6, 7]"
                        :key="p"
                        :href="`/luyen-tap/part-${p}`"
                        prefetch
                        class="px-3.5 py-1.5 font-mono text-xs font-bold rounded-[3px] border transition-colors"
                        :class="
                            p === part
                                ? 'bg-[#C84B28] text-[#FFFDF9] border-[#14231F] shadow-[2px_2px_0_#14231F]'
                                : 'bg-[#FFFDF9] text-[#34443E] border-[#DBD3C5] hover:border-[#14231F]'
                        "
                    >
                        PART {{ p }}
                    </Link>
                </div>

                <div class="grid grid-cols-1 lg:grid-cols-12 gap-8 items-start">
                    <div class="lg:col-span-7 space-y-3">
                        <div class="flex items-center gap-2">
                            <span class="seal-tag text-[#156153] bg-[#E3F1ED]">{{ partInfo.skill_group }}</span>
                            <span class="seal-tag text-[#14231F] bg-[#FFFDF9]">{{ partInfo.question_range }}</span>
                        </div>
                        <h1 class="font-serif text-3xl sm:text-4xl font-bold text-[#14231F]">
                            {{ partInfo.title }}
                        </h1>
                        <p class="text-[#34443E] leading-relaxed">{{ partInfo.subtitle }}</p>
                    </div>

                    <div class="lg:col-span-5 p-5 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] shadow-[4px_4px_0_#14231F] space-y-3">
                        <div class="flex items-center gap-2 font-mono text-xs font-bold uppercase text-[#C84B28]">
                            <Lightbulb class="w-4 h-4" />
                            Chiến thuật làm nhanh Part {{ part }}
                        </div>
                        <ul class="space-y-2 text-sm text-[#14231F] leading-relaxed">
                            <li v-for="(tip, idx) in partInfo.tips" :key="idx" class="flex gap-2.5">
                                <span class="font-mono text-xs font-bold text-[#156153] mt-0.5">0{{ idx + 1 }}.</span>
                                <span>{{ tip }}</span>
                            </li>
                        </ul>
                    </div>
                </div>
            </div>
        </section>

        <section class="mx-auto max-w-6xl px-4 sm:px-6 pt-10">
            <h2 class="font-serif text-2xl font-bold mb-6">
                Chọn đề để luyện ngay Part {{ part }}
            </h2>

            <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                <div
                    v-for="test in tests"
                    :key="test.id"
                    class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[4px] flex items-center justify-between gap-4"
                >
                    <div class="space-y-1">
                        <Link :href="`/de-thi-toeic/${test.slug}`" class="font-serif text-lg font-bold hover:text-[#C84B28]">
                            {{ test.title }}
                        </Link>
                        <p class="text-xs font-mono text-[#34443E]">
                            Độ khó: {{ test.difficulty }} · {{ test.attempt_count }} lượt làm
                        </p>
                    </div>
                    <button
                        type="button"
                        class="btn-stamp btn-stamp-teal px-4 py-2 text-xs font-mono uppercase shrink-0"
                        @click="startPartPractice(test.slug)"
                    >
                        <Play class="w-3.5 h-3.5 fill-current" />
                        Luyện P{{ part }}
                    </button>
                </div>
            </div>
        </section>
    </PublicLayout>
</template>
