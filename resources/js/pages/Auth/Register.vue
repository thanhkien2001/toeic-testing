<script setup lang="ts">
import { Link, useForm } from '@inertiajs/vue3';
import { UserPlus } from 'lucide-vue-next';
import PublicLayout from '@/layouts/PublicLayout.vue';

const form = useForm({
    name: '',
    email: '',
    password: '',
    target_score: 750,
});

function submit() {
    form.post('/register');
}
</script>

<template>
    <PublicLayout>
        <section class="mx-auto max-w-md px-4 py-14">
            <div class="bg-[#FFFDF9] border-[1.5px] border-[#14231F] rounded-[5px] shadow-[6px_6px_0_#14231F] p-6 sm:p-8 space-y-6">
                <div class="space-y-1">
                    <span class="font-mono text-xs font-bold uppercase tracking-widest text-[#156153]">LẬP HỒ SƠ MỤC TIÊU</span>
                    <h1 class="font-serif text-3xl font-bold">Tạo tài khoản Lexis TOEIC</h1>
                    <p class="text-sm text-[#34443E]">
                        Theo dõi biểu đồ tăng điểm, lưu câu sai và đồng bộ lịch sử thi trên mọi thiết bị.
                    </p>
                </div>

                <form class="space-y-4" @submit.prevent="submit">
                    <div>
                        <label class="block font-mono text-xs font-bold uppercase mb-1.5">Họ và tên</label>
                        <input
                            v-model="form.name"
                            type="text"
                            required
                            class="w-full px-3.5 py-2.5 text-sm bg-[#F7F4EE] border border-[#14231F] rounded-[4px]"
                        />
                        <p v-if="form.errors.name" class="text-xs text-[#C84B28] mt-1">{{ form.errors.name }}</p>
                    </div>

                    <div>
                        <label class="block font-mono text-xs font-bold uppercase mb-1.5">Email</label>
                        <input
                            v-model="form.email"
                            type="email"
                            required
                            class="w-full px-3.5 py-2.5 text-sm bg-[#F7F4EE] border border-[#14231F] rounded-[4px]"
                        />
                        <p v-if="form.errors.email" class="text-xs text-[#C84B28] mt-1">{{ form.errors.email }}</p>
                    </div>

                    <div>
                        <label class="block font-mono text-xs font-bold uppercase mb-1.5">Mật khẩu</label>
                        <input
                            v-model="form.password"
                            type="password"
                            required
                            class="w-full px-3.5 py-2.5 text-sm bg-[#F7F4EE] border border-[#14231F] rounded-[4px]"
                        />
                        <p v-if="form.errors.password" class="text-xs text-[#C84B28] mt-1">{{ form.errors.password }}</p>
                    </div>

                    <div>
                        <div class="flex items-center justify-between mb-1.5">
                            <label class="font-mono text-xs font-bold uppercase">Mục tiêu điểm TOEIC</label>
                            <span class="font-mono text-sm font-bold text-[#156153]">{{ form.target_score }} / 990</span>
                        </div>
                        <input
                            v-model.number="form.target_score"
                            type="range"
                            min="450"
                            max="990"
                            step="10"
                            class="w-full accent-[#156153]"
                        />
                    </div>

                    <button type="submit" :disabled="form.processing" class="btn-stamp btn-stamp-primary w-full py-2.5 text-sm">
                        <UserPlus class="w-4 h-4" />
                        {{ form.processing ? 'Đang khởi tạo...' : 'Đăng ký & Bắt đầu' }}
                    </button>
                </form>

                <p class="text-center text-sm text-[#34443E] pt-2 border-t border-[#DBD3C5]">
                    Đã có tài khoản?
                    <Link href="/login" class="font-semibold text-[#14231F] underline hover:text-[#C84B28]">Đăng nhập</Link>
                </p>
            </div>
        </section>
    </PublicLayout>
</template>
