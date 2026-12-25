<script setup lang="ts">
import { Eraser, FileText, Highlighter, Image as ImageIcon, Mail, MessageSquare, Table2 } from 'lucide-vue-next';
import { computed, ref } from 'vue';
import type { PassageItem, SavedAnswerState } from '@/types/toeic';

const props = defineProps<{
    passages: PassageItem[];
    answersByNumber?: Record<number, SavedAnswerState | undefined>;
}>();

const emit = defineEmits<{
    focusQuestion: [questionNumber: number];
}>();

const activeDocIdx = ref(0);
const highlightEnabled = ref(false);
const containerRef = ref<HTMLElement | null>(null);
const hasHighlights = ref(false);

const currentPassage = computed(() => props.passages[activeDocIdx.value] ?? props.passages[0]);

function docBadgeIcon(docType?: string | null, kind?: string) {
    if (kind === 'image') return ImageIcon;
    if (kind === 'table' || docType === 'schedule') return Table2;
    if (docType === 'email') return Mail;
    if (docType === 'chat' || docType === 'text_chain') return MessageSquare;
    return FileText;
}

function decorateHtml(raw: string): string {
    // Transform Part 6 [[131]] blanks into interactive styled pills
    let html = raw.replace(/\[\[(\d{1,3})\]\]/g, (_match, numStr: string) => {
        const qNum = Number(numStr);
        const chosen = props.answersByNumber?.[qNum]?.selected_option;
        const cls = chosen ? 'part6-blank-pill answered' : 'part6-blank-pill';
        const label = chosen ? `[${qNum}: ${chosen}]` : `[${qNum}]`;
        return `<button type="button" data-jump-q="${qNum}" class="${cls}">${label}</button>`;
    });

    // Transform Part 7 sentence insertion markers [1]..[4]
    html = html.replace(/\[([1-4])\]/g, '<span class="part7-insert-tag">[$1]</span>');

    // Replace repeated ASCII underscores with a continuous solid underline
    html = html.replace(/_{3,}/g, '<span class="exam-blank" aria-label="chỗ trống"></span>');
    return html;
}

function handleClick(event: MouseEvent) {
    const target = event.target as HTMLElement | null;
    const jumpBtn = target?.closest('[data-jump-q]') as HTMLElement | null;
    if (jumpBtn) {
        const qNum = Number(jumpBtn.dataset.jumpQ);
        if (qNum > 0) emit('focusQuestion', qNum);
    }
}

function handleMouseUp() {
    if (!highlightEnabled.value || typeof window === 'undefined') return;
    const sel = window.getSelection();
    if (!sel || sel.isCollapsed || sel.rangeCount === 0) return;

    const range = sel.getRangeAt(0);
    if (!containerRef.value?.contains(range.commonAncestorContainer)) return;

    try {
        const mark = document.createElement('mark');
        mark.className = 'exam-highlight';
        range.surroundContents(mark);
        sel.removeAllRanges();
        hasHighlights.value = true;
    } catch {
        // Ignore cross-element selections safely
    }
}

function clearHighlights() {
    if (!containerRef.value) return;
    const marks = containerRef.value.querySelectorAll('mark.exam-highlight');
    marks.forEach((mark) => {
        const parent = mark.parentNode;
        if (!parent) return;
        while (mark.firstChild) {
            parent.insertBefore(mark.firstChild, mark);
        }
        parent.removeChild(mark);
    });
    hasHighlights.value = false;
}
</script>

<template>
    <div class="bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] overflow-hidden">
        <!-- Document Tabs + Highlight Toolbar -->
        <div
            class="px-3.5 py-2 bg-[#EFEAE0] border-b border-[#DBD3C5] flex flex-wrap items-center justify-between gap-2"
        >
            <div class="flex flex-wrap items-center gap-1.5">
                <button
                    v-for="(item, idx) in passages"
                    :key="idx"
                    type="button"
                    class="px-2.5 py-1 rounded-[3px] text-xs font-bold border flex items-center gap-1.5 cursor-pointer transition-colors"
                    :class="
                        activeDocIdx === idx
                            ? 'bg-[#14231F] text-[#FFFDF9] border-[#14231F]'
                            : 'bg-[#FFFDF9] text-[#34443E] border-[#DBD3C5] hover:border-[#14231F]'
                    "
                    @click="activeDocIdx = idx"
                >
                    <component :is="docBadgeIcon(item.doc_type, item.type)" class="w-3.5 h-3.5" />
                    <span>{{ item.title || `Văn bản ${idx + 1}` }}</span>
                </button>
            </div>

            <div class="flex items-center gap-1.5">
                <button
                    type="button"
                    class="px-2.5 py-1 rounded-[3px] text-xs font-bold border flex items-center gap-1 cursor-pointer transition-colors"
                    :class="
                        highlightEnabled
                            ? 'bg-[#FBF2DE] border-[#C98A1A] text-[#14231F] font-bold'
                            : 'bg-[#FFFDF9] border-[#DBD3C5] text-[#34443E] hover:border-[#14231F]'
                    "
                    title="Bật bút dạ quang để bôi đen từ khóa trong đoạn văn"
                    @click="highlightEnabled = !highlightEnabled"
                >
                    <Highlighter class="w-3.5 h-3.5 text-[#C98A1A]" />
                    <span>Highlight</span>
                </button>
                <button
                    v-if="hasHighlights"
                    type="button"
                    class="p-1 rounded-[3px] border border-[#DBD3C5] bg-[#FFFDF9] text-[#34443E] hover:text-[#C84B28] cursor-pointer"
                    title="Xóa toàn bộ highlight"
                    @click="clearHighlights"
                >
                    <Eraser class="w-3.5 h-3.5" />
                </button>
            </div>
        </div>

        <!-- Passage Body -->
        <div
            v-if="currentPassage"
            ref="containerRef"
            class="p-5 sm:p-6"
            :class="highlightEnabled ? 'cursor-text select-text' : ''"
            @click="handleClick"
            @mouseup="handleMouseUp"
        >
            <div v-if="currentPassage.type === 'image'" class="space-y-2">
                <img
                    :src="currentPassage.content"
                    :alt="currentPassage.title || 'Biểu đồ đề thi TOEIC'"
                    class="w-full rounded-[4px] border border-[#DBD3C5]"
                />
            </div>

            <div
                v-else
                class="toeic-prose"
                v-html="decorateHtml(currentPassage.content)"
            />
        </div>
    </div>
</template>
