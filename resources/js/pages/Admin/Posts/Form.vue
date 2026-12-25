<script setup lang="ts">
import { Link, useForm, usePage } from '@inertiajs/vue3';
import { ArrowLeft, Check, ExternalLink, Eye, Globe, Sparkles } from 'lucide-vue-next';
import { computed, ref } from 'vue';
import AdminLayout from '@/layouts/AdminLayout.vue';
import type { SharedPageProps } from '@/types/toeic';

interface EditablePost {
    id: number;
    title: string;
    slug: string;
    category: string;
    excerpt: string | null;
    body: string;
    cover_image_url: string | null;
    meta_title: string | null;
    meta_description: string | null;
    cta_label: string | null;
    cta_url: string | null;
    status: 'draft' | 'published' | 'archived';
}

const props = defineProps<{
    mode: 'create' | 'edit';
    post: EditablePost | null;
}>();

const page = usePage<SharedPageProps>();
const appUrl = computed(() => (page.props.appUrl || 'https://lexistoeic.com').replace(/\/$/, ''));
const slugTouched = ref(props.mode === 'edit');
const bodyTextarea = ref<HTMLTextAreaElement | null>(null);

const form = useForm({
    title: props.post?.title ?? '',
    slug: props.post?.slug ?? '',
    category: props.post?.category ?? 'meo-thi',
    excerpt: props.post?.excerpt ?? '',
    body:
        props.post?.body ??
        `## Tổng quan ngắn gọn\n\nViết đoạn mở đầu giải quyết trực diện câu hỏi của người học TOEIC.\n\n## Các lưu ý quan trọng\n\n- Điểm số 1 kèm ví dụ cụ thể.\n- Điểm số 2 kèm mẹo tránh bẫy.\n\n> Mẹo thực chiến: Sau khi đọc xong, hãy làm ngay 1 lượt bài tập để ghi nhớ sâu.\n`,
    cover_image_url: props.post?.cover_image_url ?? '',
    meta_title: props.post?.meta_title ?? '',
    meta_description: props.post?.meta_description ?? '',
    cta_label: props.post?.cta_label ?? 'Thi thử TOEIC 200 câu miễn phí ngay',
    cta_url: props.post?.cta_url ?? '/de-thi-toeic',
    status: props.post?.status ?? 'published',
});

function slugifyVi(text: string): string {
    return text
        .normalize('NFD')
        .replace(/[\u0300-\u036f]/g, '')
        .replace(/đ/g, 'd')
        .replace(/Đ/g, 'D')
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-+|-+$/g, '');
}

function handleTitleInput() {
    if (!slugTouched.value) {
        form.slug = slugifyVi(form.title);
    }
}

const effectiveTitle = computed(() => (form.meta_title.trim() || form.title.trim() || 'Tiêu đề bài viết Cẩm nang TOEIC'));
const effectiveDesc = computed(
    () =>
        form.meta_description.trim() ||
        form.excerpt.trim() ||
        'Mô tả SEO hiển thị trên Google Search — nên dài khoảng 120 đến 158 ký tự và chứa từ khóa chính.',
);
const effectiveSlug = computed(() => form.slug.trim() || slugifyVi(form.title) || 'duong-dan-bai-viet');

const estimatedMinutes = computed(() => {
    const words = form.body.trim().split(/\s+/).filter(Boolean).length;
    return Math.max(1, Math.ceil(words / 210));
});

const ctaPresets = [
    { label: 'Kho đề Full Test', ctaLabel: 'Vào kho đề thi thử 200 câu miễn phí', ctaUrl: '/de-thi-toeic' },
    { label: 'Luyện Part 5', ctaLabel: 'Luyện ngay 30 câu Part 5 có giải thích', ctaUrl: '/luyen-tap/part-5' },
    { label: 'Luyện Part 2', ctaLabel: 'Luyện nghe 25 câu Part 2 ngay', ctaUrl: '/luyen-tap/part-2' },
    { label: 'Luyện Part 7', ctaLabel: 'Luyện đọc hiểu Part 7 ngay', ctaUrl: '/luyen-tap/part-7' },
    { label: 'Tính điểm 10–990', ctaLabel: 'Mở bảng quy đổi điểm TOEIC 10–990', ctaUrl: '/huong-dan/cach-tinh-diem-toeic' },
];

function applyCtaPreset(preset: { ctaLabel: string; ctaUrl: string }) {
    form.cta_label = preset.ctaLabel;
    form.cta_url = preset.ctaUrl;
}

function insertSnippet(snippet: string) {
    const el = bodyTextarea.value;
    if (!el) {
        form.body += `\n${snippet}`;
        return;
    }
    const start = el.selectionStart ?? form.body.length;
    const end = el.selectionEnd ?? form.body.length;
    form.body = form.body.slice(0, start) + snippet + form.body.slice(end);
}

function submit() {
    if (props.mode === 'edit' && props.post) {
        form.patch(`/admin/posts/${props.post.slug}`, { preserveScroll: true });
    } else {
        form.post('/admin/posts');
    }
}
</script>

<template>
    <AdminLayout>
        <section class="mx-auto max-w-7xl px-4 sm:px-6 py-8 space-y-6">
            <div class="flex flex-wrap items-center justify-between gap-4">
                <div class="space-y-1">
                    <Link
                        href="/admin/posts"
                        class="inline-flex items-center gap-1.5 text-xs font-bold text-[#11574A] hover:text-[#C84B28]"
                    >
                        <ArrowLeft class="w-3.5 h-3.5" /> Quay lại danh sách bài viết
                    </Link>
                    <h1 class="font-serif text-3xl font-extrabold">
                        {{ mode === 'edit' ? 'Chỉnh sửa bài viết SEO' : 'Viết bài Cẩm nang SEO mới' }}
                    </h1>
                </div>

                <div class="flex items-center gap-2.5">
                    <Link
                        v-if="mode === 'edit' && post"
                        :href="`/cam-nang/${post.slug}`"
                        class="btn-stamp btn-stamp-paper px-3.5 py-2 text-xs"
                    >
                        <ExternalLink class="w-3.5 h-3.5" /> Xem bài viết
                    </Link>
                    <button
                        type="button"
                        :disabled="form.processing"
                        class="btn-stamp btn-stamp-primary px-5 py-2 text-sm"
                        @click="submit"
                    >
                        <Check class="w-4 h-4" />
                        {{ form.processing ? 'Đang lưu...' : mode === 'edit' ? 'Lưu thay đổi' : 'Đăng bài viết' }}
                    </button>
                </div>
            </div>

            <form class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start" @submit.prevent="submit">
                <!-- Left Main Editor (8 cols) -->
                <div class="lg:col-span-8 space-y-5">
                    <div class="p-6 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] space-y-4">
                        <div>
                            <label class="block text-xs font-extrabold mb-1.5">Tiêu đề bài viết (H1)</label>
                            <input
                                v-model="form.title"
                                type="text"
                                required
                                placeholder="VD: Mẹo nghe Part 2 TOEIC không bị lừa câu trả lời gián tiếp"
                                class="w-full px-3.5 py-2.5 text-base font-bold bg-[#F7F4EE] border-[1.5px] border-[#111E1A] rounded-[4px]"
                                @input="handleTitleInput"
                            />
                            <p v-if="form.errors.title" class="text-xs font-bold text-[#C84B28] mt-1">
                                {{ form.errors.title }}
                            </p>
                        </div>

                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                            <div>
                                <label class="block text-xs font-extrabold mb-1.5">Đường dẫn (Slug URL)</label>
                                <input
                                    v-model="form.slug"
                                    type="text"
                                    placeholder="tu-dong-tao-tu-tieu-de"
                                    class="w-full px-3 py-2 text-xs font-semibold bg-[#F7F4EE] border border-[#CFC6B6] rounded-[4px]"
                                    @input="slugTouched = true"
                                />
                                <p class="text-[11px] text-[#34443E] mt-1 truncate">
                                    {{ appUrl }}/cam-nang/{{ effectiveSlug }}
                                </p>
                            </div>
                            <div>
                                <label class="block text-xs font-extrabold mb-1.5">Ảnh bìa / OG Image (URL tùy chọn)</label>
                                <input
                                    v-model="form.cover_image_url"
                                    type="text"
                                    placeholder="/brand/og-default.png hoặc https://..."
                                    class="w-full px-3 py-2 text-xs bg-[#F7F4EE] border border-[#CFC6B6] rounded-[4px]"
                                />
                            </div>
                        </div>

                        <div>
                            <label class="block text-xs font-extrabold mb-1.5">Đoạn Sapo / Tóm tắt ngắn</label>
                            <textarea
                                v-model="form.excerpt"
                                rows="2"
                                placeholder="Tóm tắt 1–2 câu hấp dẫn hiển thị ở trang danh sách Cẩm nang và phần đầu bài viết..."
                                class="w-full px-3 py-2 text-sm bg-[#F7F4EE] border border-[#CFC6B6] rounded-[4px]"
                            />
                        </div>

                        <div>
                            <div class="flex flex-wrap items-center justify-between gap-2 mb-1.5">
                                <label class="text-xs font-extrabold">
                                    Nội dung bài viết (Hỗ trợ Markdown: ## H2, ### H3, **đậm**, bảng, liên kết)
                                </label>
                                <span class="text-xs font-bold text-[#11574A] tabular-nums">
                                    Ước tính ~{{ estimatedMinutes }} phút đọc
                                </span>
                            </div>

                            <!-- Quick Markdown Formatting Helpers -->
                            <div class="flex flex-wrap items-center gap-1.5 mb-2">
                                <button
                                    type="button"
                                    class="px-2 py-1 text-xs font-bold bg-[#EFEAE0] border border-[#CFC6B6] rounded-[3px] hover:border-[#111E1A] cursor-pointer"
                                    @click="insertSnippet('\n## Tiêu đề mục chính\n\n')"
                                >
                                    + H2 (Mục lục)
                                </button>
                                <button
                                    type="button"
                                    class="px-2 py-1 text-xs font-bold bg-[#EFEAE0] border border-[#CFC6B6] rounded-[3px] hover:border-[#111E1A] cursor-pointer"
                                    @click="insertSnippet('\n### Tiêu đề mục con\n\n')"
                                >
                                    + H3
                                </button>
                                <button
                                    type="button"
                                    class="px-2 py-1 text-xs font-bold bg-[#EFEAE0] border border-[#CFC6B6] rounded-[3px] hover:border-[#111E1A] cursor-pointer"
                                    @click="insertSnippet('**chữ đậm**')"
                                >
                                    **Đậm**
                                </button>
                                <button
                                    type="button"
                                    class="px-2 py-1 text-xs font-bold bg-[#EFEAE0] border border-[#CFC6B6] rounded-[3px] hover:border-[#111E1A] cursor-pointer"
                                    @click="insertSnippet('\n> Mẹo thực chiến: ...\n')"
                                >
                                    + Hộp Mẹo
                                </button>
                                <button
                                    type="button"
                                    class="px-2 py-1 text-xs font-bold bg-[#EFEAE0] border border-[#CFC6B6] rounded-[3px] hover:border-[#111E1A] cursor-pointer"
                                    @click="insertSnippet('\n| Cột 1 | Cột 2 |\n| --- | --- |\n| Giá trị A | Giá trị B |\n')"
                                >
                                    + Bảng
                                </button>
                                <button
                                    type="button"
                                    class="px-2 py-1 text-xs font-bold bg-[#E0F0EB] text-[#11574A] border border-[#11574A]/40 rounded-[3px] cursor-pointer"
                                    @click="insertSnippet('[Luyện ngay Part 5 TOEIC](/luyen-tap/part-5)')"
                                >
                                    + Link nội bộ
                                </button>
                            </div>

                            <textarea
                                ref="bodyTextarea"
                                v-model="form.body"
                                rows="18"
                                required
                                class="w-full px-3.5 py-3 text-sm leading-relaxed bg-[#F7F4EE] border-[1.5px] border-[#111E1A] rounded-[4px]"
                            />
                            <p v-if="form.errors.body" class="text-xs font-bold text-[#C84B28] mt-1">
                                {{ form.errors.body }}
                            </p>
                        </div>
                    </div>
                </div>

                <!-- Right Sidebar: Publish, CTA & Google SERP SEO Panel (4 cols) -->
                <div class="lg:col-span-4 space-y-5">
                    <!-- Publish & Category -->
                    <div class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] space-y-4">
                        <h2 class="font-serif text-lg font-extrabold">Xuất bản &amp; Phân loại</h2>

                        <div>
                            <label class="block text-xs font-extrabold mb-1.5">Trạng thái</label>
                            <select
                                v-model="form.status"
                                class="w-full px-3 py-2 text-sm font-bold bg-[#F7F4EE] border-[1.5px] border-[#111E1A] rounded-[4px]"
                            >
                                <option value="published">Xuất bản công khai (Index Google)</option>
                                <option value="draft">Bản nháp (Chỉ Admin xem trước)</option>
                                <option value="archived">Lưu trữ (Ẩn khỏi Cẩm nang)</option>
                            </select>
                        </div>

                        <div>
                            <label class="block text-xs font-extrabold mb-1.5">Chuyên mục</label>
                            <select
                                v-model="form.category"
                                class="w-full px-3 py-2 text-sm font-bold bg-[#F7F4EE] border border-[#CFC6B6] rounded-[4px]"
                            >
                                <option value="meo-thi">Mẹo làm từng Part</option>
                                <option value="lo-trinh">Lộ trình tự học</option>
                                <option value="thang-diem">Thang điểm &amp; Cấu trúc</option>
                                <option value="tu-vung-ngu-phap">Từ vựng &amp; Ngữ pháp</option>
                            </select>
                        </div>
                    </div>

                    <!-- Conversion CTA Config -->
                    <div class="p-5 bg-[#E0F0EB] border-[1.5px] border-[#11574A] rounded-[5px] space-y-3.5">
                        <div class="flex items-center gap-1.5 text-sm font-extrabold text-[#11574A]">
                            <Sparkles class="w-4 h-4" /> Nút CTA kéo user vào làm đề
                        </div>
                        <div class="flex flex-wrap gap-1.5">
                            <button
                                v-for="preset in ctaPresets"
                                :key="preset.ctaUrl"
                                type="button"
                                class="px-2 py-1 text-[11px] font-bold bg-[#FFFDF9] border border-[#11574A]/40 rounded-[3px] hover:bg-[#11574A] hover:text-white transition-colors cursor-pointer"
                                @click="applyCtaPreset(preset)"
                            >
                                {{ preset.label }}
                            </button>
                        </div>
                        <div>
                            <label class="block text-xs font-bold mb-1">Nhãn nút CTA</label>
                            <input
                                v-model="form.cta_label"
                                type="text"
                                class="w-full px-3 py-1.5 text-xs font-semibold bg-[#FFFDF9] border border-[#11574A]/40 rounded-[4px]"
                            />
                        </div>
                        <div>
                            <label class="block text-xs font-bold mb-1">Đường dẫn đích</label>
                            <input
                                v-model="form.cta_url"
                                type="text"
                                class="w-full px-3 py-1.5 text-xs font-semibold bg-[#FFFDF9] border border-[#11574A]/40 rounded-[4px]"
                            />
                        </div>
                    </div>

                    <!-- SEO Metadata + Google SERP Preview -->
                    <div class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] space-y-4">
                        <div class="flex items-center gap-1.5 text-sm font-extrabold">
                            <Globe class="w-4 h-4 text-[#C84B28]" /> Tối ưu SEO &amp; Google SERP
                        </div>

                        <div>
                            <div class="flex justify-between text-xs font-bold mb-1">
                                <label>SEO Meta Title</label>
                                <span
                                    class="tabular-nums"
                                    :class="effectiveTitle.length > 65 ? 'text-[#C84B28]' : 'text-[#11574A]'"
                                >
                                    {{ effectiveTitle.length }}/60
                                </span>
                            </div>
                            <input
                                v-model="form.meta_title"
                                type="text"
                                placeholder="Để trống sẽ lấy Tiêu đề bài viết"
                                class="w-full px-3 py-1.5 text-xs bg-[#F7F4EE] border border-[#CFC6B6] rounded-[4px]"
                            />
                        </div>

                        <div>
                            <div class="flex justify-between text-xs font-bold mb-1">
                                <label>SEO Meta Description</label>
                                <span
                                    class="tabular-nums"
                                    :class="effectiveDesc.length > 165 ? 'text-[#C84B28]' : 'text-[#11574A]'"
                                >
                                    {{ effectiveDesc.length }}/160
                                </span>
                            </div>
                            <textarea
                                v-model="form.meta_description"
                                rows="3"
                                placeholder="Để trống sẽ lấy đoạn Sapo tóm tắt"
                                class="w-full px-3 py-1.5 text-xs bg-[#F7F4EE] border border-[#CFC6B6] rounded-[4px]"
                            />
                        </div>

                        <!-- Live Google SERP Preview Card -->
                        <div class="p-3.5 rounded-[4px] bg-[#F7F4EE] border border-[#CFC6B6] space-y-1">
                            <div class="flex items-center gap-1.5 text-[11px] font-bold text-[#34443E]">
                                <Eye class="w-3.5 h-3.5" /> Xem trước kết quả Google
                            </div>
                            <div class="text-[11px] text-[#11574A] truncate">
                                {{ appUrl }}/cam-nang/{{ effectiveSlug }}
                            </div>
                            <div class="text-sm font-bold text-[#1a0dab] leading-snug line-clamp-2">
                                {{ effectiveTitle }}
                            </div>
                            <div class="text-xs text-[#34443E] leading-relaxed line-clamp-2">
                                {{ effectiveDesc }}
                            </div>
                        </div>
                    </div>
                </div>
            </form>
        </section>
    </AdminLayout>
</template>
