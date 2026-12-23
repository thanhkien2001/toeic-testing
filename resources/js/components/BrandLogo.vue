<script setup lang="ts">
import { computed } from 'vue';

const props = withDefaults(
    defineProps<{
        size?: 'sm' | 'md' | 'lg';
        variant?: 'light' | 'dark';
        compact?: boolean;
    }>(),
    {
        size: 'md',
        variant: 'light',
        compact: false,
    },
);

const iconSizeClass = computed(() => {
    if (props.size === 'sm') return 'w-8 h-8';
    if (props.size === 'lg') return 'w-12 h-12';
    return 'w-10 h-10';
});

const titleSizeClass = computed(() => {
    if (props.size === 'sm') return 'text-lg';
    if (props.size === 'lg') return 'text-2xl';
    return 'text-[1.35rem]';
});
</script>

<template>
    <span class="inline-flex items-center gap-2.5 select-none group">
        <!-- Custom Geometric SVG Brand Mark -->
        <span
            class="relative inline-flex items-center justify-center shrink-0 transition-transform duration-150 group-hover:-translate-x-0.5 group-hover:-translate-y-0.5"
            :class="iconSizeClass"
        >
            <svg viewBox="0 0 48 48" fill="none" class="w-full h-full drop-shadow-[2px_2px_0_rgba(17,30,26,0.28)]">
                <!-- Deep Ink Emblem Squircle -->
                <rect
                    x="2"
                    y="2"
                    width="44"
                    height="44"
                    rx="11"
                    :fill="variant === 'dark' ? '#FFFDF9' : '#111E1A'"
                    :stroke="variant === 'dark' ? '#111E1A' : '#111E1A'"
                    stroke-width="1.5"
                />
                <rect
                    x="5"
                    y="5"
                    width="38"
                    height="38"
                    rx="8"
                    :stroke="variant === 'dark' ? '#111E1A' : '#F7F4EE'"
                    stroke-opacity="0.16"
                    stroke-width="1.2"
                />

                <!-- Editorial L-Spine & Ledger Baseline -->
                <path
                    d="M14 13.5V31.5C14 33.1569 15.3431 34.5 17 34.5H34.5"
                    :stroke="variant === 'dark' ? '#111E1A' : '#F7F4EE'"
                    stroke-width="3.6"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                />

                <!-- Ascending Acoustic / Score Curve Bars -->
                <rect
                    x="19.5"
                    y="24"
                    width="3.6"
                    height="6.5"
                    rx="1.8"
                    fill="#24A98B"
                    class="transition-transform duration-200 origin-bottom group-hover:scale-y-110"
                />
                <rect
                    x="25.2"
                    y="19.5"
                    width="3.6"
                    height="11"
                    rx="1.8"
                    fill="#E5A93B"
                    class="transition-transform duration-200 delay-75 origin-bottom group-hover:scale-y-105"
                />
                <rect
                    x="30.9"
                    y="14.5"
                    width="3.6"
                    height="16"
                    rx="1.8"
                    fill="#E0532C"
                    class="transition-transform duration-200 delay-100 origin-bottom group-hover:scale-y-105"
                />

                <!-- Apex OMR 990 Dot -->
                <circle
                    cx="32.7"
                    cy="10.8"
                    r="2.2"
                    :fill="variant === 'dark' ? '#111E1A' : '#F7F4EE'"
                />
            </svg>
        </span>

        <!-- Dual-Tone Editorial Wordmark -->
        <span v-if="!compact" class="flex flex-col leading-none">
            <span class="flex items-baseline gap-1.5">
                <span
                    class="font-serif font-extrabold tracking-tight"
                    :class="[titleSizeClass, variant === 'dark' ? 'text-[#FFFDF9]' : 'text-[#111E1A]']"
                >
                    Lexis<span class="text-[#C84B28]">.</span>
                </span>
                <span
                    class="font-mono text-[10px] font-bold uppercase tracking-[0.12em] px-1.5 py-0.5 rounded-[3px] border"
                    :class="
                        variant === 'dark'
                            ? 'bg-white/10 text-[#FBF0D6] border-white/25'
                            : 'bg-[#E0F0EB] text-[#11574A] border-[#11574A]/40'
                    "
                >
                    TOEIC
                </span>
            </span>
            <span
                class="font-mono text-[10px] font-semibold uppercase tracking-[0.16em] mt-1"
                :class="variant === 'dark' ? 'text-[#C9C1B2]' : 'text-[#34443E]'"
            >
                990 Exam Studio
            </span>
        </span>
    </span>
</template>
