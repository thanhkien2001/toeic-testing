<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { ArrowRight, BookOpen, Clock, Eye, FileText, Search, Sparkles } from 'lucide-vue-next';
import { computed, ref } from 'vue';
import PublicLayout from '@/layouts/PublicLayout.vue';
import type { SeoPostCard } from '@/types/toeic';

const props = defineProps<{
    posts: SeoPostCard[];
    filters: {
        category: string;
        q: string;
    };
    counts: {
        total: number;
        categories: Record<string, number>;
    };
}>();

const searchQuery = ref(props.filters.q || '');

const categories = [
    { key: 'all', label: 'Tất cả bài viết' },
    { key: 'meo-thi', label: 'Mẹo làm từng Part' },
    { key: 'lo-trinh', label: 'Lộ trình tự học' },
    { key: 'thang-diem', label: 'Thang điểm & Cấu trúc' },
    { key: 'tu-vung-ngu-phap', label: 'Từ vựng & Ngữ pháp' },
];

const featuredPost = computed(() => (props.posts.length > 0 ? props.posts[0] : null));
const remainingPosts = computed(() => (props.posts.length > 1 ? props.posts.slice(1) : []));

function applyFilter(category: string) {
    router.get(
        '/cam-nang',
        {
            category: category === 'all' ? undefined : category,
            q: searchQuery.value.trim() || undefined,
        },
        { preserveState: true, replace: true },
    );
}
</script>

<template>
    <PublicLayout>
        <!-- Header Band -->
        <section class="bg-paper-grid border-b-[1.5px] border-[#111E1A]">
            <div class="mx-auto max-w-7xl px-4 sm:px-6 py-10 space-y-6">
                <div class="flex flex-wrap items-end justify-between gap-4">
                    <div class="space-y-2 max-w-2xl">
                        <span class="seal-tag text-[#11574A] bg-[#E0F0EB]">
                            <FileText class="w-3.5 h-3.5" />
                            Cẩm nang tự học TOEIC 2026
                        </span>
                        <h1 class="font-serif text-3xl sm:text-4xl font-extrabold leading-tight">
                            Mẹo làm từng Part, lộ trình &amp; chiến thuật tăng điểm thực tế
                        </h1>
                        <p class="text-sm sm:text-base text-[#34443E]">
                            Mỗi bài viết đều bám sát cấu trúc đề mới và gắn trực tiếp bài luyện tập tương ứng để bạn áp
                            dụng ngay lập tức.
                        </p>
                    </div>

                    <form
                        class="w-full sm:w-80 flex items-center gap-2"
                        @submit.prevent="applyFilter(filters.category)"
                    >
                        <div class="relative flex-1">
                            <Search class="w-4 h-4 text-[#34443E] absolute left-3 top-1/2 -translate-y-1/2" />
                            <input
                                v-model="searchQuery"
                                type="text"
                                placeholder="Tìm mẹo Part 5, thang điểm..."
                                class="w-full pl-9 pr-3 py-2 text-sm bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[4px]"
                            />
                        </div>
                        <button type="submit" class="btn-stamp btn-stamp-ink px-3.5 py-2 text-sm">Tìm</button>
                    </form>
                </div>

                <!-- Category Filter Pills -->
                <div class="flex flex-wrap items-center gap-2">
                    <button
                        v-for="cat in categories"
                        :key="cat.key"
                        type="button"
                        class="px-3.5 py-1.5 rounded-[4px] text-xs font-bold border-[1.5px] transition-colors cursor-pointer"
                        :class="
                            filters.category === cat.key
                                ? 'bg-[#111E1A] text-[#FFFDF9] border-[#111E1A]'
                                : 'bg-[#FFFDF9] text-[#34443E] border-[#CFC6B6] hover:border-[#111E1A] hover:text-[#111E1A]'
                        "
                        @click="applyFilter(cat.key)"
                    >
                        {{ cat.label }}
                        <span class="ml-1 opacity-75 tabular-nums">
                            ({{ cat.key === 'all' ? counts.total : counts.categories[cat.key] || 0 }})
                        </span>
                    </button>
                </div>
            </div>
        </section>

        <!-- Articles Content -->
        <section class="mx-auto max-w-7xl px-4 sm:px-6 py-10 space-y-8">
            <template v-if="featuredPost">
                <!-- Featured Lead Article -->
                <Link
                    :href="`/cam-nang/${featuredPost.slug}`"
                    class="dossier-card block p-6 sm:p-8 bg-[#FFFDF9] group"
                >
                    <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-center">
                        <div class="lg:col-span-8 space-y-3">
                            <div class="flex flex-wrap items-center gap-2.5 text-xs font-bold">
                                <span class="px-2.5 py-0.5 rounded-[3px] bg-[#C84B28] text-white">Bài nổi bật</span>
                                <span class="px-2.5 py-0.5 rounded-[3px] bg-[#E0F0EB] text-[#11574A] border border-[#11574A]/30">
                                    {{ featuredPost.category_label }}
                                </span>
                                <span class="text-[#34443E] flex items-center gap-1 tabular-nums">
                                    <Clock class="w-3.5 h-3.5" /> {{ featuredPost.reading_minutes }} phút đọc
                                </span>
                                <span class="text-[#34443E] tabular-nums">{{ featuredPost.published_date }}</span>
                            </div>

                            <h2 class="font-serif text-2xl sm:text-3xl font-extrabold leading-snug group-hover:text-[#C84B28] transition-colors">
                                {{ featuredPost.title }}
                            </h2>

                            <p v-if="featuredPost.excerpt" class="text-sm sm:text-base text-[#34443E] leading-relaxed">
                                {{ featuredPost.excerpt }}
                            </p>

                            <div class="pt-1 inline-flex items-center gap-1.5 text-sm font-extrabold text-[#11574A] group-hover:text-[#C84B28]">
                                Đọc bài viết chi tiết
                                <ArrowRight class="w-4 h-4 transition-transform group-hover:translate-x-1" />
                            </div>
                        </div>

                        <div class="lg:col-span-4">
                            <div
                                v-if="featuredPost.cover_image_url"
                                class="aspect-[16/10] rounded-[4px] border-[1.5px] border-[#111E1A] overflow-hidden bg-[#EFEAE0]"
                            >
                                <img
                                    :src="featuredPost.cover_image_url"
                                    :alt="featuredPost.title"
                                    class="w-full h-full object-cover"
                                />
                            </div>
                            <div
                                v-else
                                class="p-6 rounded-[4px] border-[1.5px] border-[#111E1A] bg-[#EFEAE0] space-y-2"
                            >
                                <div class="text-xs font-extrabold text-[#11574A]">Tác giả biên soạn</div>
                                <div class="font-serif text-lg font-bold">{{ featuredPost.author_name }}</div>
                                <div class="text-xs font-semibold text-[#34443E] flex items-center gap-3 pt-1 tabular-nums">
                                    <span class="flex items-center gap-1">
                                        <Eye class="w-3.5 h-3.5" /> {{ featuredPost.view_count }} lượt xem
                                    </span>
                                    <span>{{ featuredPost.published_date }}</span>
                                </div>
                            </div>
                        </div>
                    </div>
                </Link>

                <!-- Article Grid -->
                <div v-if="remainingPosts.length" class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-5">
                    <Link
                        v-for="post in remainingPosts"
                        :key="post.id"
                        :href="`/cam-nang/${post.slug}`"
                        class="dossier-card p-5 bg-[#FFFDF9] flex flex-col justify-between gap-4 group"
                    >
                        <div class="space-y-3">
                            <div
                                v-if="post.cover_image_url"
                                class="aspect-[16/9] rounded-[4px] border border-[#111E1A] overflow-hidden bg-[#EFEAE0]"
                            >
                                <img
                                    :src="post.cover_image_url"
                                    :alt="post.title"
                                    class="w-full h-full object-cover"
                                    loading="lazy"
                                />
                            </div>

                            <div class="flex flex-wrap items-center justify-between gap-2 text-xs font-bold">
                                <span class="px-2 py-0.5 rounded-[3px] bg-[#E0F0EB] text-[#11574A]">
                                    {{ post.category_label }}
                                </span>
                                <span class="text-[#34443E] flex items-center gap-1 tabular-nums">
                                    <Clock class="w-3.5 h-3.5" /> {{ post.reading_minutes }} phút
                                </span>
                            </div>

                            <h3 class="font-serif text-lg font-extrabold leading-snug group-hover:text-[#C84B28] transition-colors">
                                {{ post.title }}
                            </h3>

                            <p v-if="post.excerpt" class="text-sm text-[#34443E] leading-relaxed line-clamp-3">
                                {{ post.excerpt }}
                            </p>
                        </div>

                        <div class="pt-3 border-t border-[#CFC6B6] flex items-center justify-between text-xs font-bold text-[#34443E]">
                            <span class="tabular-nums">{{ post.published_date }}</span>
                            <span class="text-[#11574A] group-hover:text-[#C84B28] flex items-center gap-1">
                                Đọc ngay <ArrowRight class="w-3.5 h-3.5" />
                            </span>
                        </div>
                    </Link>
                </div>
            </template>

            <div
                v-else
                class="p-12 bg-[#FFFDF9] border-[1.5px] border-dashed border-[#111E1A] rounded-[5px] text-center space-y-3"
            >
                <p class="font-serif text-xl font-bold">Chưa tìm thấy bài viết phù hợp</p>
                <p class="text-sm text-[#34443E]">Thử xóa bộ lọc hoặc chuyển sang chuyên mục khác.</p>
                <button
                    type="button"
                    class="btn-stamp btn-stamp-paper px-4 py-2 text-sm"
                    @click="
                        searchQuery = '';
                        applyFilter('all');
                    "
                >
                    Xem tất cả bài viết
                </button>
            </div>

            <!-- Conversion Banner to Exam Library -->
            <div class="p-6 sm:p-8 bg-[#111E1A] text-[#FFFDF9] rounded-[5px] border-[1.5px] border-[#111E1A] shadow-[5px_5px_0_#C84B28] flex flex-wrap items-center justify-between gap-5">
                <div class="space-y-1.5 max-w-xl">
                    <div class="inline-flex items-center gap-1.5 text-xs font-extrabold text-[#FBF0D6]">
                        <Sparkles class="w-4 h-4" /> Thực hành ngay không cần đăng nhập
                    </div>
                    <h2 class="font-serif text-2xl font-extrabold !text-[#FFFDF9]">
                        Học mẹo xong — Kiểm chứng ngay trên đề thi thử 200 câu
                    </h2>
                    <p class="text-sm text-[#EFEAE0]/85">
                        Đầy đủ âm thanh 4 giọng Anh–Mỹ–Úc–Canada, chấm điểm tự động thang 10–990 và giải thích chi tiết từng câu.
                    </p>
                </div>
                <div class="flex flex-wrap gap-3">
                    <Link href="/de-thi-toeic" class="btn-stamp btn-stamp-primary px-5 py-2.5 text-sm">
                        <BookOpen class="w-4 h-4" /> Vào kho đề thi
                    </Link>
                    <Link href="/huong-dan/cach-tinh-diem-toeic" class="btn-stamp btn-stamp-paper px-4 py-2.5 text-sm">
                        Tính điểm 10–990
                    </Link>
                </div>
            </div>
        </section>
    </PublicLayout>
</template>
