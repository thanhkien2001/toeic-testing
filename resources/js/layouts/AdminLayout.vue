<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { BarChart3, BookOpen, FileText, Flag, ShieldCheck, Users } from 'lucide-vue-next';
import { computed } from 'vue';
import PublicLayout from '@/layouts/PublicLayout.vue';
import type { SharedPageProps } from '@/types/toeic';

const page = usePage<SharedPageProps>();
const user = computed(() => page.props.auth?.user ?? null);
const currentUrl = computed(() => page.url.split('?')[0]);
const openReports = computed(() => page.props.adminMeta?.open_reports_count ?? 0);

const adminTabs = computed(() => {
    const items = [
        { href: '/admin', label: 'Tổng quan', icon: BarChart3, exact: true },
        { href: '/admin/tests', label: 'Đề thi & AI', icon: BookOpen, exact: false },
        { href: '/admin/posts', label: 'Bài viết SEO', icon: FileText, exact: false },
        { href: '/admin/reports', label: 'Báo lỗi câu hỏi', icon: Flag, exact: false, badge: openReports.value },
    ];
    if (user.value?.role === 'admin') {
        items.splice(3, 0, { href: '/admin/users', label: 'Người dùng', icon: Users, exact: false });
    }
    return items;
});

function isTabActive(href: string, exact: boolean): boolean {
    if (exact) return currentUrl.value === href || currentUrl.value === `${href}/`;
    return currentUrl.value === href || currentUrl.value.startsWith(`${href}/`);
}
</script>

<template>
    <PublicLayout>
        <div class="border-b-[1.5px] border-[#111E1A] bg-[#EFEAE0]">
            <div class="mx-auto max-w-7xl px-4 sm:px-6 py-2.5 flex flex-wrap items-center justify-between gap-3">
                <div class="flex items-center gap-2 text-xs font-extrabold text-[#11574A]">
                    <ShieldCheck class="w-4 h-4" />
                    <span>Trung tâm Quản trị Lexis</span>
                </div>

                <nav class="flex flex-wrap items-center gap-1.5">
                    <Link
                        v-for="tab in adminTabs"
                        :key="tab.href"
                        :href="tab.href"
                        class="px-3 py-1.5 rounded-[4px] text-xs font-bold border transition-colors flex items-center gap-1.5"
                        :class="
                            isTabActive(tab.href, tab.exact)
                                ? 'bg-[#111E1A] text-[#FFFDF9] border-[#111E1A]'
                                : 'bg-[#FFFDF9] text-[#34443E] border-[#CFC6B6] hover:border-[#111E1A] hover:text-[#111E1A]'
                        "
                    >
                        <component :is="tab.icon" class="w-3.5 h-3.5" />
                        <span>{{ tab.label }}</span>
                        <span
                            v-if="tab.badge && tab.badge > 0"
                            class="px-1.5 py-0.2 rounded-full bg-[#C84B28] text-white text-[11px] font-extrabold tabular-nums"
                        >
                            {{ tab.badge }}
                        </span>
                    </Link>
                </nav>
            </div>
        </div>

        <slot />
    </PublicLayout>
</template>
