<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { LogIn } from 'lucide-vue-next';
import PublicLayout from '@/layouts/PublicLayout.vue';

const form = useForm({
    email: '',
    password: '',
    remember: true,
});

function submit() {
    form.post('/login');
}
</script>

<template>
    <PublicLayout>
        <section class="mx-auto max-w-md px-4 py-16">
            <div class="bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] shadow-[6px_6px_0_#14231F] p-6 sm:p-8 space-y-6">
                <div class="space-y-1">
                    <span class="font-mono text-xs font-bold uppercase tracking-widest text-[#C84B28]">HỒ SƠ THÍ SINH</span>
                    <h1 class="font-serif text-3xl font-bold">Đăng nhập Lexis TOEIC</h1>
                    <p class="text-sm text-[#34443E]">
                        Mọi bài làm khách vãng lai gần đây sẽ tự động gộp vào tài khoản của bạn.
                    </p>
                </div>

                <form class="space-y-4" @submit.prevent="submit">
                    <div>
                        <label class="block font-mono text-xs font-bold uppercase mb-1.5">Email</label>
                        <input
                            v-model="form.email"
                            type="email"
                            required
                            autocomplete="email"
                            class="w-full px-3.5 py-2.5 text-sm bg-[#F7F4EE] border border-[#14231F] rounded-[4px] focus:outline-none focus:ring-2 focus:ring-[#C84B28]/40"
                        />
                        <p v-if="form.errors.email" class="text-xs text-[#C84B28] mt-1 font-medium">
                            {{ form.errors.email }}
                        </p>
                    </div>

                    <div>
                        <label class="block font-mono text-xs font-bold uppercase mb-1.5">Mật khẩu</label>
                        <input
                            v-model="form.password"
                            type="password"
                            required
                            autocomplete="current-password"
                            class="w-full px-3.5 py-2.5 text-sm bg-[#F7F4EE] border border-[#14231F] rounded-[4px] focus:outline-none focus:ring-2 focus:ring-[#C84B28]/40"
                        />
                        <p v-if="form.errors.password" class="text-xs text-[#C84B28] mt-1 font-medium">
                            {{ form.errors.password }}
                        </p>
                    </div>

                    <label class="flex items-center gap-2 text-sm text-[#34443E] cursor-pointer">
                        <input v-model="form.remember" type="checkbox" class="accent-[#156153]" />
                        Ghi nhớ đăng nhập trên thiết bị này
                    </label>

                    <button type="submit" :disabled="form.processing" class="btn-stamp btn-stamp-primary w-full py-2.5 text-sm">
                        <LogIn class="w-4 h-4" />
                        {{ form.processing ? 'Đang xác thực...' : 'Đăng nhập' }}
                    </button>
                </form>

                <p class="text-center text-sm text-[#34443E] pt-2 border-t border-[#DBD3C5]">
                    Chưa có hồ sơ?
                    <Link href="/register" class="font-semibold text-[#14231F] underline hover:text-[#C84B28]">
                        Tạo tài khoản miễn phí
                    </Link>
                </p>
            </div>
        </section>
    </PublicLayout>
</template>
