<script setup lang="ts">
import { Link, router, usePage } from '@inertiajs/vue3';
import { ExternalLink, Eye, FileText, Pencil, Plus, Search, Trash2 } from 'lucide-vue-next';
import { computed, ref } from 'vue';
import AdminLayout from '@/layouts/AdminLayout.vue';
import type { SharedPageProps } from '@/types/toeic';

interface AdminPostRow {
    id: number;
    title: string;
    slug: string;
    category: string;
    category_label: string;
    status: 'draft' | 'published' | 'archived';
    reading_minutes: number;
    view_count: number;
    author_name: string;
    updated_at: string;
    published_at: string | null;
}

const props = defineProps<{
    posts: AdminPostRow[];
    filters: { status: string; q: string };
    summary: {
        total: number;
        published: number;
        draft: number;
        total_views: number;
    };
}>();

const page = usePage<SharedPageProps>();
const isAdmin = computed(() => page.props.auth?.user?.role === 'admin');
const search = ref(props.filters.q || '');
const deleteTarget = ref<AdminPostRow | null>(null);

function applyFilter(status: string) {
    router.get(
        '/admin/posts',
        {
            status: status === 'all' ? undefined : status,
            q: search.value.trim() || undefined,
        },
        { preserveState: true, replace: true },
    );
}

function confirmDelete() {
    if (!deleteTarget.value) return;
    router.delete(`/admin/posts/${deleteTarget.value.slug}`, {
        onFinish: () => {
            deleteTarget.value = null;
        },
    });
}

function statusBadge(status: string): string {
    if (status === 'published') return 'bg-[#E0F0EB] text-[#11574A] border-[#11574A]/30';
    if (status === 'archived') return 'bg-[#EFEAE0] text-[#34443E] border-[#CFC6B6]';
    return 'bg-[#FBF0D6] text-[#8F5D0A] border-[#B87A10]/40';
}

function statusLabel(status: string): string {
    if (status === 'published') return 'Đã xuất bản';
    if (status === 'archived') return 'Lưu trữ';
    return 'Bản nháp';
}
</script>

<template>
    <AdminLayout>
        <section class="mx-auto max-w-7xl px-4 sm:px-6 py-8 space-y-6">
            <div class="flex flex-wrap items-end justify-between gap-4">
                <div>
                    <h1 class="font-serif text-3xl font-extrabold">Quản lý Bài viết Cẩm nang SEO</h1>
                    <p class="text-sm text-[#34443E] mt-1">
                        Mọi bài viết xuất bản sẽ tự động hiển thị tại <code>/cam-nang</code> và cập nhật ngay vào
                        <code>/sitemap.xml</code>.
                    </p>
                </div>

                <div class="flex flex-wrap items-center gap-2.5">
                    <Link href="/cam-nang" class="btn-stamp btn-stamp-paper px-4 py-2 text-sm">
                        <ExternalLink class="w-4 h-4" /> Xem trang Cẩm nang
                    </Link>
                    <Link href="/admin/posts/create" class="btn-stamp btn-stamp-primary px-4 py-2 text-sm">
                        <Plus class="w-4 h-4" /> Viết bài SEO mới
                    </Link>
                </div>
            </div>

            <!-- Summary Strip -->
            <div class="grid grid-cols-2 sm:grid-cols-4 gap-4">
                <div class="p-4 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px]">
                    <div class="text-xs font-bold text-[#34443E]">Tổng số bài</div>
                    <div class="font-serif text-2xl font-extrabold tabular-nums mt-1">{{ summary.total }}</div>
                </div>
                <div class="p-4 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px]">
                    <div class="text-xs font-bold text-[#11574A]">Đã xuất bản (Index)</div>
                    <div class="font-serif text-2xl font-extrabold text-[#11574A] tabular-nums mt-1">
                        {{ summary.published }}
                    </div>
                </div>
                <div class="p-4 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px]">
                    <div class="text-xs font-bold text-[#8F5D0A]">Bản nháp</div>
                    <div class="font-serif text-2xl font-extrabold text-[#B87A10] tabular-nums mt-1">
                        {{ summary.draft }}
                    </div>
                </div>
                <div class="p-4 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px]">
                    <div class="text-xs font-bold text-[#34443E]">Tổng lượt đọc</div>
                    <div class="font-serif text-2xl font-extrabold text-[#C84B28] tabular-nums mt-1">
                        {{ summary.total_views }}
                    </div>
                </div>
            </div>

            <!-- Filter Bar -->
            <div class="flex flex-wrap items-center justify-between gap-3">
                <div class="flex flex-wrap items-center gap-1.5">
                    <button
                        v-for="tab in [
                            { key: 'all', label: 'Tất cả' },
                            { key: 'published', label: 'Đã xuất bản' },
                            { key: 'draft', label: 'Bản nháp' },
                            { key: 'archived', label: 'Lưu trữ' },
                        ]"
                        :key="tab.key"
                        type="button"
                        class="px-3 py-1.5 rounded-[4px] text-xs font-bold border cursor-pointer"
                        :class="
                            filters.status === tab.key
                                ? 'bg-[#111E1A] text-[#FFFDF9] border-[#111E1A]'
                                : 'bg-[#FFFDF9] text-[#34443E] border-[#CFC6B6] hover:border-[#111E1A]'
                        "
                        @click="applyFilter(tab.key)"
                    >
                        {{ tab.label }}
                    </button>
                </div>

                <form class="flex items-center gap-2" @submit.prevent="applyFilter(filters.status)">
                    <div class="relative">
                        <Search class="w-4 h-4 text-[#34443E] absolute left-3 top-1/2 -translate-y-1/2" />
                        <input
                            v-model="search"
                            type="text"
                            placeholder="Tìm tiêu đề, slug..."
                            class="pl-9 pr-3 py-1.5 text-sm bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[4px] w-60"
                        />
                    </div>
                    <button type="submit" class="btn-stamp btn-stamp-ink px-3 py-1.5 text-xs">Lọc</button>
                </form>
            </div>

            <!-- Posts Table -->
            <div class="bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] overflow-x-auto">
                <table class="w-full text-left border-collapse text-sm">
                    <thead>
                        <tr class="border-b-[1.5px] border-[#111E1A] bg-[#EFEAE0] text-xs font-extrabold">
                            <th class="px-4 py-3">Tiêu đề &amp; Đường dẫn</th>
                            <th class="px-4 py-3">Chuyên mục</th>
                            <th class="px-4 py-3">Trạng thái</th>
                            <th class="px-4 py-3 text-right">Lượt xem</th>
                            <th class="px-4 py-3">Cập nhật</th>
                            <th class="px-4 py-3 text-right">Thao tác</th>
                        </tr>
                    </thead>
                    <tbody class="divide-y divide-[#CFC6B6]">
                        <tr v-for="p in posts" :key="p.id" class="hover:bg-[#F7F4EE]/80">
                            <td class="px-4 py-3.5 max-w-md">
                                <div class="font-bold text-[#111E1A] leading-snug">{{ p.title }}</div>
                                <div class="text-xs text-[#34443E] mt-0.5 truncate">/cam-nang/{{ p.slug }}</div>
                            </td>
                            <td class="px-4 py-3.5 text-xs font-bold text-[#11574A]">
                                {{ p.category_label }}
                            </td>
                            <td class="px-4 py-3.5">
                                <span
                                    class="inline-block px-2 py-0.5 rounded-[3px] border text-xs font-bold"
                                    :class="statusBadge(p.status)"
                                >
                                    {{ statusLabel(p.status) }}
                                </span>
                            </td>
                            <td class="px-4 py-3.5 text-right font-bold tabular-nums">
                                <span class="inline-flex items-center gap-1">
                                    <Eye class="w-3.5 h-3.5 text-[#34443E]" /> {{ p.view_count }}
                                </span>
                            </td>
                            <td class="px-4 py-3.5 text-xs font-semibold text-[#34443E] tabular-nums">
                                {{ p.updated_at }}
                            </td>
                            <td class="px-4 py-3.5">
                                <div class="flex items-center justify-end gap-1.5">
                                    <Link
                                        :href="`/cam-nang/${p.slug}`"
                                        class="px-2.5 py-1.5 rounded-[4px] border border-[#CFC6B6] bg-[#F7F4EE] hover:border-[#111E1A] text-xs font-bold flex items-center gap-1"
                                        title="Xem bài viết"
                                    >
                                        <ExternalLink class="w-3.5 h-3.5" /> Xem
                                    </Link>
                                    <Link
                                        :href="`/admin/posts/${p.slug}/edit`"
                                        class="px-2.5 py-1.5 rounded-[4px] border border-[#111E1A] bg-[#FFFDF9] hover:bg-[#EFEAE0] text-xs font-bold flex items-center gap-1"
                                    >
                                        <Pencil class="w-3.5 h-3.5" /> Sửa
                                    </Link>
                                    <button
                                        v-if="isAdmin"
                                        type="button"
                                        class="p-1.5 rounded-[4px] border border-[#CFC6B6] hover:border-[#C84B28] text-[#34443E] hover:text-[#C84B28] cursor-pointer"
                                        title="Xóa bài viết"
                                        @click="deleteTarget = p"
                                    >
                                        <Trash2 class="w-3.5 h-3.5" />
                                    </button>
                                </div>
                            </td>
                        </tr>

                        <tr v-if="!posts.length">
                            <td colspan="6" class="px-4 py-10 text-center text-sm text-[#34443E]">
                                <FileText class="w-6 h-6 mx-auto mb-2 opacity-50" />
                                Chưa có bài viết nào ở mục này.
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>
        </section>

        <!-- Delete Confirmation Modal -->
        <div
            v-if="deleteTarget"
            class="fixed inset-0 z-50 bg-[#111E1A]/70 flex items-center justify-center p-4"
            @click.self="deleteTarget = null"
        >
            <div class="max-w-md w-full bg-[#FFFDF9] border-2 border-[#111E1A] rounded-[5px] shadow-[8px_8px_0_#111E1A] p-6 space-y-4">
                <h2 class="font-serif text-xl font-bold text-[#C84B28]">Xóa bài viết SEO này?</h2>
                <p class="text-sm text-[#34443E]">
                    Bài viết <strong>{{ deleteTarget.title }}</strong> sẽ bị xóa khỏi hệ thống và khỏi
                    <code>sitemap.xml</code>.
                </p>
                <div class="flex gap-3 pt-2">
                    <button type="button" class="btn-stamp btn-stamp-paper flex-1 py-2 text-sm" @click="deleteTarget = null">
                        Hủy
                    </button>
                    <button type="button" class="btn-stamp btn-stamp-primary flex-1 py-2 text-sm" @click="confirmDelete">
                        Xác nhận xóa
                    </button>
                </div>
            </div>
        </div>
    </AdminLayout>
</template>
