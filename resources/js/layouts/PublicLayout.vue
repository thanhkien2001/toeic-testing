<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { BookOpen, Calculator, CheckCircle2, Compass, FileText, History, LogOut, ShieldCheck, Menu, X, AlertCircle } from 'lucide-vue-next';
import { computed, ref, watch } from 'vue';
import BrandLogo from '@/components/BrandLogo.vue';
import type { SharedPageProps } from '@/types/toeic';

const page = usePage<SharedPageProps>();
const user = computed(() => page.props.auth?.user ?? null);
const currentUrl = computed(() => page.url);
const mobileOpen = ref(false);
const dismissedFlash = ref(false);

const flashNotice = computed(() => {
    const flash = (page as unknown as { flash?: { toast?: string; error?: string } }).flash;
    if (flash?.error) return { type: 'error' as const, message: String(flash.error) };
    if (flash?.toast) return { type: 'success' as const, message: String(flash.toast) };
    if (page.props.status) return { type: 'success' as const, message: String(page.props.status) };
    return null;
});

watch(flashNotice, () => {
    dismissedFlash.value = false;
});

const navLinks = [
    { href: '/de-thi-toeic', label: 'Kho đề thi', icon: BookOpen },
    { href: '/luyen-tap/part-5', label: 'Luyện từng Part', icon: Compass },
    { href: '/cam-nang', label: 'Cẩm nang', icon: FileText },
    { href: '/huong-dan/cach-tinh-diem-toeic', label: 'Tính điểm 10–990', icon: Calculator },
];

const isActive = (href: string) =>
    currentUrl.value === href || (href !== '/' && currentUrl.value.startsWith(href));
</script>

<template>
    <div class="min-h-screen flex flex-col bg-[#F7F4EE] text-[#111E1A]">
        <!-- Clean Single-Row Header -->
        <header class="sticky top-0 z-40 border-b-[1.5px] border-[#111E1A] bg-[#FFFDF9]/95 backdrop-blur-sm">
            <div class="mx-auto max-w-7xl px-4 sm:px-6 h-16 flex items-center justify-between gap-4">
                <Link href="/" class="flex items-center">
                    <BrandLogo size="md" />
                </Link>

                <!-- Desktop Navigation -->
                <nav class="hidden md:flex items-center gap-1.5">
                    <Link
                        v-for="item in navLinks"
                        :key="item.href"
                        :href="item.href"
                        prefetch
                        class="px-3.5 py-2 rounded-[4px] text-sm font-semibold transition-colors flex items-center gap-2"
                        :class="
                            isActive(item.href)
                                ? 'bg-[#EFEAE0] text-[#111E1A] border-[1.5px] border-[#111E1A]'
                                : 'text-[#34443E] hover:text-[#111E1A] hover:bg-[#EFEAE0]/70'
                        "
                    >
                        <component :is="item.icon" class="w-4 h-4" />
                        {{ item.label }}
                    </Link>
                </nav>

                <!-- Right Controls -->
                <div class="hidden md:flex items-center gap-2.5">
                    <template v-if="user">
                        <Link
                            v-if="user.role === 'admin' || user.role === 'reviewer'"
                            href="/admin"
                            class="px-3 py-1.5 rounded-[4px] border-[1.5px] border-[#11574A] bg-[#E0F0EB] text-[#11574A] text-xs font-bold flex items-center gap-1.5 hover:bg-[#11574A] hover:text-white transition-colors"
                        >
                            <ShieldCheck class="w-3.5 h-3.5" />
                            <span>Quản trị</span>
                            <span
                                v-if="(page.props.adminMeta?.open_reports_count ?? 0) > 0"
                                class="px-1.5 py-0.2 rounded-full bg-[#C84B28] text-white text-[11px] font-extrabold tabular-nums"
                            >
                                {{ page.props.adminMeta?.open_reports_count }}
                            </span>
                        </Link>
                        <Link
                            href="/tai-khoan/lich-su"
                            class="px-3 py-1.5 rounded-[4px] border-[1.5px] border-[#CFC6B6] bg-[#F7F4EE] text-sm font-semibold hover:border-[#111E1A] flex items-center gap-2"
                        >
                            <History class="w-4 h-4 text-[#11574A]" />
                            <span>{{ user.name }}</span>
                            <span class="text-xs font-extrabold tabular-nums px-1.5 py-0.5 bg-[#111E1A] text-[#FFFDF9] rounded-[3px]">
                                {{ user.target_score }}
                            </span>
                        </Link>
                        <Link
                            href="/logout"
                            method="post"
                            as="button"
                            class="p-2 rounded-[4px] border border-transparent hover:border-[#111E1A] text-[#34443E] hover:text-[#C84B28] transition-colors cursor-pointer"
                            title="Đăng xuất"
                        >
                            <LogOut class="w-4 h-4" />
                        </Link>
                    </template>
                    <template v-else>
                        <Link
                            href="/login"
                            class="px-3.5 py-2 text-sm font-bold text-[#111E1A] hover:text-[#C84B28] transition-colors"
                        >
                            Đăng nhập
                        </Link>
                        <Link href="/register" class="btn-stamp btn-stamp-primary px-4 py-2 text-sm">
                            Đăng ký
                        </Link>
                    </template>
                </div>

                <!-- Mobile Menu Toggle -->
                <button
                    type="button"
                    class="md:hidden p-2 border-[1.5px] border-[#111E1A] rounded-[4px] bg-[#F7F4EE]"
                    @click="mobileOpen = !mobileOpen"
                    aria-label="Mở trình đơn"
                >
                    <X v-if="mobileOpen" class="w-5 h-5" />
                    <Menu v-else class="w-5 h-5" />
                </button>
            </div>

            <!-- Mobile Drawer -->
            <div v-if="mobileOpen" class="md:hidden border-t border-[#CFC6B6] bg-[#FFFDF9] px-4 py-4 space-y-2">
                <Link
                    v-for="item in navLinks"
                    :key="item.href"
                    :href="item.href"
                    class="flex items-center gap-2.5 px-3 py-2.5 rounded-[4px] text-sm font-bold border"
                    :class="
                        isActive(item.href)
                            ? 'bg-[#EFEAE0] border-[#111E1A] text-[#111E1A]'
                            : 'border-transparent text-[#34443E]'
                    "
                    @click="mobileOpen = false"
                >
                    <component :is="item.icon" class="w-4 h-4" />
                    {{ item.label }}
                </Link>
                <div class="pt-3 border-t border-[#CFC6B6] flex items-center gap-2">
                    <template v-if="user">
                        <Link
                            href="/tai-khoan/lich-su"
                            class="btn-stamp btn-stamp-paper flex-1 py-2 text-sm"
                            @click="mobileOpen = false"
                        >
                            Lịch sử ({{ user.name }})
                        </Link>
                    </template>
                    <template v-else>
                        <Link href="/login" class="btn-stamp btn-stamp-paper flex-1 py-2 text-sm">Đăng nhập</Link>
                        <Link href="/register" class="btn-stamp btn-stamp-primary flex-1 py-2 text-sm">Đăng ký</Link>
                    </template>
                </div>
            </div>
        </header>

        <!-- Flash / Status Notification Banner -->
        <div
            v-if="flashNotice && !dismissedFlash"
            class="border-b-[1.5px] border-[#111E1A]"
            :class="flashNotice.type === 'error' ? 'bg-[#FBF0D6] text-[#8F5D0A]' : 'bg-[#E0F0EB] text-[#11574A]'"
        >
            <div class="mx-auto max-w-7xl px-4 sm:px-6 py-2.5 flex items-center justify-between gap-3 text-xs sm:text-sm font-bold">
                <span class="flex items-center gap-2">
                    <AlertCircle v-if="flashNotice.type === 'error'" class="w-4 h-4 shrink-0 text-[#C84B28]" />
                    <CheckCircle2 v-else class="w-4 h-4 shrink-0 text-[#11574A]" />
                    {{ flashNotice.message }}
                </span>
                <button
                    type="button"
                    class="p-1 rounded-[3px] hover:bg-black/5 cursor-pointer"
                    aria-label="Đóng thông báo"
                    @click="dismissedFlash = true"
                >
                    <X class="w-4 h-4" />
                </button>
            </div>
        </div>

        <!-- Main Page Content -->
        <main class="flex-1">
            <slot />
        </main>

        <!-- Compact Editorial Footer -->
        <footer class="mt-16 border-t-[1.5px] border-[#111E1A] bg-[#EFEAE0]">
            <div class="mx-auto max-w-7xl px-4 sm:px-6 py-10 grid grid-cols-1 md:grid-cols-12 gap-8">
                <div class="md:col-span-5 space-y-3">
                    <BrandLogo size="sm" />
                    <p class="text-sm font-medium text-[#34443E] leading-relaxed max-w-md">
                        Nền tảng thi thử TOEIC Listening &amp; Reading 200 câu chuẩn định dạng mới, chấm điểm 10–990 và
                        giải thích chi tiết từng câu.
                    </p>
                </div>
                <div class="md:col-span-3 space-y-2.5">
                    <h4 class="text-sm font-bold text-[#111E1A]">Luyện từng Part</h4>
                    <div class="grid grid-cols-2 gap-1.5 text-sm font-semibold text-[#34443E]">
                        <Link
                            v-for="p in [1, 2, 3, 4, 5, 6, 7]"
                            :key="p"
                            :href="`/luyen-tap/part-${p}`"
                            class="hover:text-[#C84B28] transition-colors"
                        >
                            Part {{ p }}
                        </Link>
                    </div>
                </div>
                <div class="md:col-span-4 space-y-2.5">
                    <h4 class="text-sm font-bold text-[#111E1A]">Liên kết nhanh</h4>
                    <ul class="space-y-1.5 text-sm font-semibold text-[#34443E]">
                        <li>
                            <Link href="/de-thi-toeic" class="hover:text-[#C84B28]">Kho đề thi Full Test</Link>
                        </li>
                        <li>
                            <Link href="/cam-nang" class="hover:text-[#C84B28]">Cẩm nang &amp; Mẹo thi TOEIC</Link>
                        </li>
                        <li>
                            <Link href="/huong-dan/cach-tinh-diem-toeic" class="hover:text-[#C84B28]">
                                Bảng quy đổi điểm 10–990
                            </Link>
                        </li>
                        <li>
                            <a href="/sitemap.xml" class="hover:text-[#C84B28]">Sitemap</a>
                        </li>
                    </ul>
                </div>
            </div>
            <div class="border-t border-[#CFC6B6] py-4 text-center text-xs font-bold text-[#34443E]">
                © {{ new Date().getFullYear() }} Lexis TOEIC
            </div>
        </footer>
    </div>
</template>
