<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { BookOpen, Calculator, Compass, History, LogOut, ShieldCheck, Menu, X } from 'lucide-vue-next';
import { computed, ref } from 'vue';
import BrandLogo from '@/components/BrandLogo.vue';
import type { SharedPageProps } from '@/types/toeic';

const page = usePage<SharedPageProps>();
const user = computed(() => page.props.auth?.user ?? null);
const currentUrl = computed(() => page.url);
const mobileOpen = ref(false);

const navLinks = [
    { href: '/de-thi-toeic', label: 'Kho Đề Thi', icon: BookOpen },
    { href: '/luyen-tap/part-5', label: 'Luyện Từng Part', icon: Compass },
    { href: '/huong-dan/cach-tinh-diem-toeic', label: 'Quy Đổi 10–990', icon: Calculator },
];

const isActive = (href: string) =>
    currentUrl.value === href || (href !== '/' && currentUrl.value.startsWith(href));
</script>

<template>
    <div class="min-h-screen flex flex-col bg-[#F7F4EE] text-[#14231F]">
        <!-- Top Archival Announcement Strip -->
        <div class="border-b border-[#14231F] bg-[#14231F] text-[#F7F4EE]">
            <div
                class="mx-auto max-w-7xl px-4 sm:px-6 h-8 flex items-center justify-between text-xs font-semibold font-mono tracking-wider uppercase"
            >
                <div class="flex items-center gap-3">
                    <span class="inline-block w-1.5 h-1.5 rounded-full bg-[#C84B28]" />
                    <span>PHIÊN BẢN TOEIC NEW FORMAT 2026 · 200 CÂU · 120 PHÚT</span>
                </div>
                <span class="hidden md:inline text-[#C9C1B2]">LARAVEL RUST ENGINE · CHẤM ĐIỂM CHUẨN ETS</span>
            </div>
        </div>

        <!-- Editorial Masthead Navbar -->
        <header class="sticky top-0 z-40 border-b-[1.5px] border-[#14231F] bg-[#FFFDF9]/95 backdrop-blur-sm">
            <div class="mx-auto max-w-7xl px-4 sm:px-6 h-16 flex items-center justify-between gap-4">
                <Link href="/" class="flex items-center">
                    <BrandLogo size="md" />
                </Link>

                <!-- Desktop Navigation -->
                <nav class="hidden md:flex items-center gap-1">
                    <Link
                        v-for="item in navLinks"
                        :key="item.href"
                        :href="item.href"
                        prefetch
                        class="px-3.5 py-2 rounded-[4px] text-sm font-medium transition-colors flex items-center gap-2"
                        :class="
                            isActive(item.href)
                                ? 'bg-[#EFEAE0] text-[#14231F] font-semibold border border-[#14231F]'
                                : 'text-[#34443E] hover:text-[#14231F] hover:bg-[#EFEAE0]/60'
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
                            href="/admin/tests"
                            class="px-3 py-1.5 rounded-[4px] border border-[#156153] bg-[#E3F1ED] text-[#156153] font-mono text-xs font-semibold flex items-center gap-1.5 hover:bg-[#156153] hover:text-white transition-colors"
                        >
                            <ShieldCheck class="w-3.5 h-3.5" />
                            AI Studio
                        </Link>
                        <Link
                            href="/tai-khoan/lich-su"
                            class="px-3 py-1.5 rounded-[4px] border border-[#DBD3C5] bg-[#F7F4EE] text-sm font-medium hover:border-[#14231F] flex items-center gap-2"
                        >
                            <History class="w-4 h-4 text-[#156153]" />
                            <span>{{ user.name }}</span>
                            <span class="font-mono text-xs font-semibold px-1.5 py-0.5 bg-[#14231F] text-[#FFFDF9] rounded-[2px]">
                                {{ user.target_score }}
                            </span>
                        </Link>
                        <Link
                            href="/logout"
                            method="post"
                            as="button"
                            class="p-2 rounded-[4px] border border-transparent hover:border-[#14231F] text-[#34443E] hover:text-[#C84B28] transition-colors cursor-pointer"
                            title="Đăng xuất"
                        >
                            <LogOut class="w-4 h-4" />
                        </Link>
                    </template>
                    <template v-else>
                        <Link
                            href="/login"
                            class="px-3.5 py-2 text-sm font-semibold text-[#14231F] hover:text-[#C84B28] transition-colors"
                        >
                            Đăng nhập
                        </Link>
                        <Link href="/register" class="btn-stamp btn-stamp-primary px-4 py-2 text-sm">
                            Tạo hồ sơ thi
                        </Link>
                    </template>
                </div>

                <!-- Mobile Menu Toggle -->
                <button
                    type="button"
                    class="md:hidden p-2 border border-[#14231F] rounded-[4px] bg-[#F7F4EE]"
                    @click="mobileOpen = !mobileOpen"
                    aria-label="Mở trình đơn"
                >
                    <X v-if="mobileOpen" class="w-5 h-5" />
                    <Menu v-else class="w-5 h-5" />
                </button>
            </div>

            <!-- Mobile Drawer -->
            <div v-if="mobileOpen" class="md:hidden border-t border-[#DBD3C5] bg-[#FFFDF9] px-4 py-4 space-y-2">
                <Link
                    v-for="item in navLinks"
                    :key="item.href"
                    :href="item.href"
                    class="flex items-center gap-2.5 px-3 py-2.5 rounded-[4px] text-sm font-medium border"
                    :class="
                        isActive(item.href)
                            ? 'bg-[#EFEAE0] border-[#14231F] text-[#14231F]'
                            : 'border-transparent text-[#34443E]'
                    "
                    @click="mobileOpen = false"
                >
                    <component :is="item.icon" class="w-4 h-4" />
                    {{ item.label }}
                </Link>
                <div class="pt-3 border-t border-[#DBD3C5] flex items-center gap-2">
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

        <!-- Main Page Content -->
        <main class="flex-1">
            <slot />
        </main>

        <!-- Archival Colophon Footer -->
        <footer class="mt-20 border-t-[1.5px] border-[#14231F] bg-[#EFEAE0]">
            <div class="mx-auto max-w-7xl px-4 sm:px-6 py-12 grid grid-cols-1 md:grid-cols-12 gap-8">
                <div class="md:col-span-5 space-y-3">
                    <BrandLogo size="sm" />
                    <p class="text-sm text-[#34443E] leading-relaxed max-w-md">
                        Phòng thi thử TOEIC Listening &amp; Reading mô phỏng sát thực tế, biên soạn tự động qua quy trình
                        AI kiểm định chéo, tối ưu thị giác trên nền giấy ấm giúp tập trung trọn vẹn 120 phút.
                    </p>
                </div>
                <div class="md:col-span-3 space-y-2">
                    <h4 class="font-mono text-xs font-bold uppercase tracking-widest text-[#14231F]">Luyện Từng Part</h4>
                    <div class="grid grid-cols-2 gap-1.5 text-sm text-[#34443E]">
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
                <div class="md:col-span-4 space-y-2">
                    <h4 class="font-mono text-xs font-bold uppercase tracking-widest text-[#14231F]">Công Cụ &amp; Tài Nguyên</h4>
                    <ul class="space-y-1.5 text-sm text-[#34443E]">
                        <li>
                            <Link href="/de-thi-toeic" class="hover:text-[#C84B28]">Kho đề thi Full Test 2026</Link>
                        </li>
                        <li>
                            <Link href="/huong-dan/cach-tinh-diem-toeic" class="hover:text-[#C84B28]">
                                Công cụ quy đổi điểm TOEIC 10–990
                            </Link>
                        </li>
                        <li>
                            <a href="/sitemap.xml" class="hover:text-[#C84B28] font-mono text-xs">sitemap.xml</a>
                        </li>
                    </ul>
                </div>
            </div>
            <div class="border-t border-[#DBD3C5] py-4 text-center font-mono text-xs font-semibold text-[#34443E]">
                © {{ new Date().getFullYear() }} LEXIS TOEIC · BUILT WITH LARAVEL RUST &amp; VUE 3 SSR
            </div>
        </footer>
    </div>
</template>
