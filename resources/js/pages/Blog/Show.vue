<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { ArrowLeft, ArrowRight, BookOpen, Calendar, Clock, Eye, ListTree, Sparkles, User as UserIcon } from 'lucide-vue-next';
import PublicLayout from '@/layouts/PublicLayout.vue';
import type { TocItem, ToeicTest } from '@/types/toeic';

interface ArticleDetail {
    id: number;
    title: string;
    slug: string;
    category: string;
    category_label: string;
    excerpt: string | null;
    cover_image_url: string | null;
    cta_label: string | null;
    cta_url: string | null;
    reading_minutes: number;
    view_count: number;
    status: string;
    author_name: string;
    published_date: string;
    updated_date: string;
    html: string;
    toc: TocItem[];
}

interface RelatedPost {
    id: number;
    title: string;
    slug: string;
    category: string;
    category_label: string;
    reading_minutes: number;
    published_date: string;
}

const props = defineProps<{
    article: ArticleDetail;
    relatedPosts: RelatedPost[];
    recommendedTests: ToeicTest[];
}>();

const ctaHref = props.article.cta_url || '/de-thi-toeic';
const ctaText = props.article.cta_label || 'Thi thử TOEIC 200 câu miễn phí ngay';
</script>

<template>
    <PublicLayout>
        <!-- Breadcrumb + Article Hero -->
        <section class="bg-paper-grid border-b-[1.5px] border-[#111E1A]">
            <div class="mx-auto max-w-6xl px-4 sm:px-6 py-8 sm:py-10 space-y-5">
                <nav class="flex flex-wrap items-center gap-2 text-xs font-bold text-[#34443E]">
                    <Link href="/" class="hover:text-[#C84B28]">Trang chủ</Link>
                    <span>/</span>
                    <Link href="/cam-nang" class="hover:text-[#C84B28]">Cẩm nang TOEIC</Link>
                    <span>/</span>
                    <span class="text-[#11574A]">{{ article.category_label }}</span>
                </nav>

                <div
                    v-if="article.status !== 'published'"
                    class="inline-flex items-center gap-2 px-3 py-1.5 rounded-[4px] bg-[#FBF0D6] border border-[#B87A10] text-xs font-extrabold text-[#8F5D0A]"
                >
                    Chế độ xem trước Admin (Trạng thái: {{ article.status }} — đang ẩn với Google)
                </div>

                <div class="space-y-3 max-w-4xl">
                    <span class="seal-tag text-[#11574A] bg-[#E0F0EB]">
                        {{ article.category_label }}
                    </span>
                    <h1 class="font-serif text-3xl sm:text-4xl font-extrabold leading-tight">
                        {{ article.title }}
                    </h1>
                    <p v-if="article.excerpt" class="text-base sm:text-lg text-[#34443E] leading-relaxed">
                        {{ article.excerpt }}
                    </p>
                </div>

                <div class="flex flex-wrap items-center gap-4 text-xs font-bold text-[#34443E] pt-1">
                    <span class="flex items-center gap-1.5">
                        <UserIcon class="w-3.5 h-3.5 text-[#11574A]" /> {{ article.author_name }}
                    </span>
                    <span class="flex items-center gap-1.5 tabular-nums">
                        <Calendar class="w-3.5 h-3.5 text-[#11574A]" /> Đăng ngày {{ article.published_date }}
                    </span>
                    <span class="flex items-center gap-1.5 tabular-nums">
                        <Clock class="w-3.5 h-3.5 text-[#C84B28]" /> {{ article.reading_minutes }} phút đọc
                    </span>
                    <span class="flex items-center gap-1.5 tabular-nums">
                        <Eye class="w-3.5 h-3.5 text-[#34443E]" /> {{ article.view_count }} lượt xem
                    </span>
                </div>
            </div>
        </section>

        <!-- Main Reading Grid -->
        <section class="mx-auto max-w-6xl px-4 sm:px-6 py-10 grid grid-cols-1 lg:grid-cols-12 gap-8 items-start">
            <!-- Left Article Body -->
            <article class="lg:col-span-8 space-y-6">
                <div
                    v-if="article.cover_image_url"
                    class="rounded-[5px] border-[1.5px] border-[#111E1A] overflow-hidden bg-[#EFEAE0]"
                >
                    <img
                        :src="article.cover_image_url"
                        :alt="article.title"
                        class="w-full max-h-[420px] object-cover"
                    />
                </div>

                <!-- Mobile TOC -->
                <div
                    v-if="article.toc.length"
                    class="lg:hidden p-4 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] space-y-2.5"
                >
                    <div class="flex items-center gap-2 text-xs font-extrabold text-[#11574A]">
                        <ListTree class="w-4 h-4" /> Mục lục bài viết
                    </div>
                    <ul class="space-y-1.5 text-sm">
                        <li
                            v-for="item in article.toc"
                            :key="item.id"
                            :class="item.level === 3 ? 'pl-4 text-xs' : 'font-semibold'"
                        >
                            <a :href="`#${item.id}`" class="hover:text-[#C84B28] transition-colors">
                                {{ item.text }}
                            </a>
                        </li>
                    </ul>
                </div>

                <!-- Rendered Sanitized Prose -->
                <div class="p-6 sm:p-8 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] shadow-[4px_4px_0_rgba(17,30,26,0.08)]">
                    <div class="article-prose" v-html="article.html" />
                </div>

                <!-- End-of-article Action Box -->
                <div class="p-6 bg-[#111E1A] text-[#FFFDF9] rounded-[5px] border-[1.5px] border-[#111E1A] shadow-[5px_5px_0_#C84B28] flex flex-wrap items-center justify-between gap-4">
                    <div class="space-y-1 max-w-md">
                        <div class="text-xs font-extrabold text-[#FBF0D6] flex items-center gap-1.5">
                            <Sparkles class="w-3.5 h-3.5" /> Áp dụng ngay kiến thức vừa đọc
                        </div>
                        <h2 class="font-serif text-xl font-extrabold !text-[#FFFDF9]">
                            Sẵn sàng kiểm chứng bằng bài thi thực tế?
                        </h2>
                    </div>
                    <Link :href="ctaHref" class="btn-stamp btn-stamp-primary px-5 py-2.5 text-sm">
                        {{ ctaText }}
                        <ArrowRight class="w-4 h-4" />
                    </Link>
                </div>

                <div>
                    <Link href="/cam-nang" class="inline-flex items-center gap-1.5 text-sm font-bold text-[#11574A] hover:text-[#C84B28]">
                        <ArrowLeft class="w-4 h-4" /> Quay lại danh sách Cẩm nang TOEIC
                    </Link>
                </div>
            </article>

            <!-- Right Sticky Sidebar: TOC + CTA + Recommended Tests -->
            <aside class="lg:col-span-4 lg:sticky lg:top-20 space-y-5">
                <div
                    v-if="article.toc.length"
                    class="hidden lg:block p-5 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] space-y-3"
                >
                    <div class="flex items-center gap-2 text-xs font-extrabold text-[#11574A]">
                        <ListTree class="w-4 h-4" /> Mục lục bài viết
                    </div>
                    <ul class="space-y-2 text-sm border-l-2 border-[#EFEAE0] pl-3">
                        <li
                            v-for="item in article.toc"
                            :key="item.id"
                            :class="item.level === 3 ? 'pl-3 text-xs text-[#34443E]' : 'font-semibold text-[#111E1A]'"
                        >
                            <a :href="`#${item.id}`" class="hover:text-[#C84B28] transition-colors block">
                                {{ item.text }}
                            </a>
                        </li>
                    </ul>
                </div>

                <!-- Sticky Practice CTA Card -->
                <div class="p-5 bg-[#E0F0EB] border-[1.5px] border-[#11574A] rounded-[5px] space-y-3">
                    <div class="text-xs font-extrabold text-[#11574A]">Thực hành chuẩn ETS</div>
                    <p class="font-serif text-lg font-extrabold leading-snug">
                        Luyện đề 200 câu miễn phí, chấm điểm 10–990 tức thì
                    </p>
                    <p class="text-xs text-[#34443E] leading-relaxed">
                        Không cần đăng nhập để bắt đầu. Có đầy đủ Transcript và lời giải tiếng Việt chi tiết.
                    </p>
                    <Link :href="ctaHref" class="btn-stamp btn-stamp-primary w-full py-2.5 text-xs">
                        {{ ctaText }}
                    </Link>
                </div>

                <!-- Recommended Tests -->
                <div
                    v-if="recommendedTests.length"
                    class="p-5 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] space-y-3"
                >
                    <div class="flex items-center gap-2 text-xs font-extrabold text-[#111E1A]">
                        <BookOpen class="w-4 h-4 text-[#C84B28]" /> Đề thi được làm nhiều nhất
                    </div>
                    <div class="divide-y divide-[#CFC6B6]">
                        <Link
                            v-for="t in recommendedTests"
                            :key="t.id"
                            :href="`/de-thi-toeic/${t.slug}`"
                            class="py-2.5 block group"
                        >
                            <div class="text-sm font-bold leading-snug group-hover:text-[#C84B28]">
                                {{ t.title }}
                            </div>
                            <div class="text-xs font-semibold text-[#34443E] mt-0.5 tabular-nums">
                                {{ t.total_questions }} câu · {{ t.duration_minutes }} phút · {{ t.attempt_count }} lượt thi
                            </div>
                        </Link>
                    </div>
                </div>
            </aside>
        </section>

        <!-- Related Articles -->
        <section
            v-if="relatedPosts.length"
            class="border-t-[1.5px] border-[#111E1A] bg-[#EFEAE0]/60 py-10"
        >
            <div class="mx-auto max-w-6xl px-4 sm:px-6 space-y-5">
                <h2 class="font-serif text-2xl font-extrabold">Bài viết cùng chuyên mục &amp; hữu ích khác</h2>
                <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
                    <Link
                        v-for="p in relatedPosts"
                        :key="p.id"
                        :href="`/cam-nang/${p.slug}`"
                        class="dossier-card p-4 bg-[#FFFDF9] flex flex-col justify-between gap-3 group"
                    >
                        <div class="space-y-2">
                            <span class="inline-block px-2 py-0.5 rounded-[3px] bg-[#E0F0EB] text-[#11574A] text-[11px] font-bold">
                                {{ p.category_label }}
                            </span>
                            <h3 class="font-serif text-base font-bold leading-snug group-hover:text-[#C84B28]">
                                {{ p.title }}
                            </h3>
                        </div>
                        <div class="text-xs font-semibold text-[#34443E] flex items-center justify-between tabular-nums">
                            <span>{{ p.published_date }}</span>
                            <span>{{ p.reading_minutes }} phút</span>
                        </div>
                    </Link>
                </div>
            </div>
        </section>
    </PublicLayout>
</template>
