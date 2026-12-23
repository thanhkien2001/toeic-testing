<script setup lang="ts">
import { Lock, Pause, Play, RotateCcw, RotateCw, Volume2, VolumeX } from 'lucide-vue-next';
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';

const props = defineProps<{
    mode: 'full' | 'practice';
    src: string | null;
    initialPositionMs: number;
    durationMsHint: number | null;
    activeCueLabel?: string;
}>();

const emit = defineEmits<{
    positionChange: [ms: number];
}>();

const audioEl = ref<HTMLAudioElement | null>(null);
const isPlaying = ref(false);
const isMuted = ref(false);
const currentTimeSec = ref((props.initialPositionMs || 0) / 1000);
const durationSec = ref((props.durationMsHint || 2700000) / 1000);
const playbackRate = ref(1.0);
const activeUrl = ref<string | null>(props.src);
const segmentEndSec = ref<number | null>(null);

const progressPercent = computed(() => {
    if (!durationSec.value) return 0;
    return Math.min(100, (currentTimeSec.value / durationSec.value) * 100);
});

function formatTime(sec: number): string {
    const s = Math.max(0, Math.floor(sec));
    const mins = Math.floor(s / 60);
    const rem = s % 60;
    return `${String(mins).padStart(2, '0')}:${String(rem).padStart(2, '0')}`;
}

function togglePlay() {
    if (!audioEl.value || !activeUrl.value) return;
    if (props.mode === 'full' && isPlaying.value) return;
    if (isPlaying.value) {
        audioEl.value.pause();
    } else {
        void audioEl.value.play().catch(() => {});
    }
}

function seekBy(deltaSec: number) {
    if (props.mode === 'full' || !audioEl.value) return;
    audioEl.value.currentTime = Math.max(0, Math.min(durationSec.value, audioEl.value.currentTime + deltaSec));
}

function onScrub(event: Event) {
    if (props.mode === 'full' || !audioEl.value) return;
    const val = Number((event.target as HTMLInputElement).value);
    audioEl.value.currentTime = (val / 100) * durationSec.value;
}

function setRate(rate: number) {
    if (props.mode === 'full') return;
    playbackRate.value = rate;
    if (audioEl.value) {
        audioEl.value.playbackRate = rate;
    }
}

function toggleMute() {
    isMuted.value = !isMuted.value;
    if (audioEl.value) {
        audioEl.value.muted = isMuted.value;
    }
}

function startFromSavedPosition() {
    if (!audioEl.value || !activeUrl.value) return;
    if (props.initialPositionMs > 0) {
        audioEl.value.currentTime = props.initialPositionMs / 1000;
    }
    void audioEl.value.play().catch(() => {});
}

function playSegment(url: string | null, startMs?: number | null, endMs?: number | null) {
    if (props.mode === 'full') return;
    const isStandaloneClip = Boolean(url);
    const targetUrl = url || props.src;
    if (!targetUrl || !audioEl.value) return;

    const changed = activeUrl.value !== targetUrl;
    if (changed) {
        activeUrl.value = targetUrl;
        audioEl.value.src = targetUrl;
    }

    if (isStandaloneClip) {
        segmentEndSec.value = null;
        audioEl.value.currentTime = 0;
    } else {
        segmentEndSec.value = endMs ? endMs / 1000 : null;
        audioEl.value.currentTime = startMs ? startMs / 1000 : 0;
    }
    audioEl.value.playbackRate = playbackRate.value;
    void audioEl.value.play().catch(() => {});
}

function handleTimeUpdate() {
    if (!audioEl.value) return;
    currentTimeSec.value = audioEl.value.currentTime;
    if (segmentEndSec.value !== null && audioEl.value.currentTime >= segmentEndSec.value) {
        audioEl.value.pause();
        segmentEndSec.value = null;
    }
}

function handleLoadedMetadata() {
    if (!audioEl.value) return;
    if (Number.isFinite(audioEl.value.duration) && audioEl.value.duration > 0) {
        durationSec.value = audioEl.value.duration;
    }
}

let posTimer: ReturnType<typeof setInterval> | null = null;
onMounted(() => {
    posTimer = setInterval(() => {
        if (isPlaying.value && audioEl.value) {
            emit('positionChange', Math.floor(audioEl.value.currentTime * 1000));
        }
    }, 8000);
});

onBeforeUnmount(() => {
    if (posTimer) clearInterval(posTimer);
});

watch(
    () => props.src,
    (v) => {
        activeUrl.value = v;
    },
);

defineExpose({ startFromSavedPosition, playSegment });
</script>

<template>
    <div class="bg-[#14231F] text-[#F7F4EE] border-b border-[#253A34] px-4 py-2 flex flex-wrap items-center gap-3">
        <audio
            ref="audioEl"
            :src="activeUrl ?? undefined"
            preload="metadata"
            @play="isPlaying = true"
            @pause="isPlaying = false"
            @timeupdate="handleTimeUpdate"
            @loadedmetadata="handleLoadedMetadata"
        />

        <!-- Left Play / Lock Controls -->
        <div class="flex items-center gap-2">
            <button
                type="button"
                :disabled="!activeUrl || (mode === 'full' && isPlaying)"
                class="w-8 h-8 rounded-[3px] border border-[#F7F4EE]/30 flex items-center justify-center transition-colors cursor-pointer disabled:opacity-45"
                :class="isPlaying ? 'bg-[#156153] text-white' : 'bg-[#C84B28] text-white hover:bg-[#A63A1B]'"
                :title="mode === 'full' ? 'Audio Full Test phát liên tục' : 'Phát / Tạm dừng'"
                @click="togglePlay"
            >
                <Pause v-if="isPlaying && mode === 'practice'" class="w-4 h-4" />
                <Play v-else class="w-4 h-4 fill-current" />
            </button>

            <template v-if="mode === 'practice'">
                <button
                    type="button"
                    class="px-2 py-1 rounded-[3px] bg-white/10 hover:bg-white/20 font-mono text-xs font-semibold flex items-center gap-1 cursor-pointer"
                    @click="seekBy(-5)"
                >
                    <RotateCcw class="w-3 h-3" /> 5s
                </button>
                <button
                    type="button"
                    class="px-2 py-1 rounded-[3px] bg-white/10 hover:bg-white/20 font-mono text-xs font-semibold flex items-center gap-1 cursor-pointer"
                    @click="seekBy(5)"
                >
                    5s <RotateCw class="w-3 h-3" />
                </button>
            </template>

            <span
                v-else
                class="inline-flex items-center gap-1 px-2 py-0.5 rounded-[2px] bg-[#C84B28]/20 border border-[#C84B28]/60 text-[#FBF2DE] font-mono text-xs font-semibold font-bold uppercase tracking-wider"
            >
                <Lock class="w-3 h-3" />
                Full Lock
            </span>
        </div>

        <!-- Center Progress Track -->
        <div class="flex-1 min-w-[180px] flex items-center gap-3">
            <span class="font-mono text-xs tabular-nums text-[#FBF2DE] w-11">
                {{ formatTime(currentTimeSec) }}
            </span>

            <div class="relative flex-1 flex items-center">
                <div class="w-full h-1.5 rounded-full bg-white/15 overflow-hidden">
                    <div
                        class="h-full bg-[#22C55E] transition-[width] duration-150"
                        :style="{ width: `${progressPercent}%` }"
                    />
                </div>
                <input
                    v-if="mode === 'practice' && activeUrl"
                    type="range"
                    min="0"
                    max="100"
                    step="0.2"
                    :value="progressPercent"
                    class="absolute inset-0 w-full opacity-0 cursor-pointer"
                    @input="onScrub"
                />
            </div>

            <span class="font-mono text-xs tabular-nums text-[#A6B3AD] w-11 text-right">
                {{ formatTime(durationSec) }}
            </span>
        </div>

        <!-- Right Status, Speed & Volume -->
        <div class="flex items-center gap-2.5">
            <span v-if="!activeUrl" class="font-mono text-xs font-semibold text-[#C98A1A]">
                Chưa gắn MP3 (Demo Text Mode)
            </span>
            <span v-else-if="activeCueLabel" class="hidden xl:inline font-mono text-xs font-semibold text-[#C9C1B2]">
                {{ activeCueLabel }}
            </span>

            <div v-if="mode === 'practice'" class="hidden sm:flex items-center border border-white/20 rounded-[3px] overflow-hidden">
                <button
                    v-for="r in [0.75, 1, 1.25, 1.5]"
                    :key="r"
                    type="button"
                    class="px-1.5 py-0.5 font-mono text-xs font-semibold font-bold cursor-pointer"
                    :class="playbackRate === r ? 'bg-[#C84B28] text-white font-bold' : 'text-[#C9C1B2] hover:bg-white/10'"
                    @click="setRate(r)"
                >
                    {{ r }}×
                </button>
            </div>

            <button
                type="button"
                class="p-1.5 rounded-[3px] hover:bg-white/10 text-[#F7F4EE] cursor-pointer"
                @click="toggleMute"
                title="Bật / Tắt tiếng"
            >
                <VolumeX v-if="isMuted" class="w-4 h-4 text-[#C84B28]" />
                <Volume2 v-else class="w-4 h-4" />
            </button>
        </div>
    </div>
</template>
