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
    if (props.size === 'lg') return 'w-11 h-11';
    return 'w-9 h-9';
});

const titleSizeClass = computed(() => {
    if (props.size === 'sm') return 'text-lg';
    if (props.size === 'lg') return 'text-2xl';
    return 'text-[1.4rem]';
});
</script>

<template>
    <span class="inline-flex items-center gap-2.5 select-none group">
        <span
            class="relative inline-flex items-center justify-center shrink-0 transition-transform duration-150 group-hover:-translate-x-0.5 group-hover:-translate-y-0.5"
            :class="iconSizeClass"
        >
            <svg viewBox="0 0 48 48" fill="none" class="w-full h-full drop-shadow-[2px_2px_0_rgba(17,30,26,0.28)]">
                <rect
                    x="2"
                    y="2"
                    width="44"
                    height="44"
                    rx="11"
                    :fill="variant === 'dark' ? '#FFFDF9' : '#111E1A'"
                    stroke="#111E1A"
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
                <path
                    d="M14 13.5V31.5C14 33.1569 15.3431 34.5 17 34.5H34.5"
                    :stroke="variant === 'dark' ? '#111E1A' : '#F7F4EE'"
                    stroke-width="3.8"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                />
                <rect
                    x="19.5"
                    y="24"
                    width="3.8"
                    height="6.5"
                    rx="1.9"
                    fill="#24A98B"
                    class="transition-transform duration-200 origin-bottom group-hover:scale-y-110"
                />
                <rect
                    x="25.2"
                    y="19.5"
                    width="3.8"
                    height="11"
                    rx="1.9"
                    fill="#E5A93B"
                    class="transition-transform duration-200 delay-75 origin-bottom group-hover:scale-y-105"
                />
                <rect
                    x="30.9"
                    y="14.5"
                    width="3.8"
                    height="16"
                    rx="1.9"
                    fill="#E0532C"
                    class="transition-transform duration-200 delay-100 origin-bottom group-hover:scale-y-105"
                />
                <circle
                    cx="32.8"
                    cy="10.6"
                    r="2.3"
                    :fill="variant === 'dark' ? '#111E1A' : '#F7F4EE'"
                />
            </svg>
        </span>

        <span v-if="!compact" class="inline-flex items-center gap-2 leading-none">
            <span
                class="font-serif font-extrabold tracking-tight"
                :class="[titleSizeClass, variant === 'dark' ? 'text-[#FFFDF9]' : 'text-[#111E1A]']"
            >
                Lexis<span class="text-[#C84B28]">.</span>
            </span>
            <span
                class="font-sans text-[11px] font-extrabold tracking-normal px-2 py-0.5 rounded-[4px] border-[1.5px]"
                :class="
                    variant === 'dark'
                        ? 'bg-white/12 text-[#FBF0D6] border-white/30'
                        : 'bg-[#E0F0EB] text-[#11574A] border-[#11574A]'
                "
            >
                TOEIC
            </span>
        </span>
    </span>
</template>
