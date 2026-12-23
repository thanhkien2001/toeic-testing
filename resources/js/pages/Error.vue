<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { ArrowLeft } from 'lucide-vue-next';
import PublicLayout from '@/layouts/PublicLayout.vue';

defineProps<{
    error: {
        status: number;
        message: string;
    };
}>();
</script>

<template>
    <PublicLayout>
        <section class="mx-auto max-w-2xl px-4 py-24 text-center space-y-5">
            <div class="inline-block px-4 py-1 text-xs font-extrabold tabular-nums border-[1.5px] border-[#C84B28] text-[#C84B28] bg-[#FFFDF9] rounded-[4px]">
                Mã lỗi {{ error.status }}
            </div>
            <h1 class="font-serif text-4xl font-bold text-[#14231F]">
                {{ error.status === 404 ? 'Không tìm thấy trang này' : 'Đã xảy ra sự cố ngoài ý muốn' }}
            </h1>
            <p class="text-[#34443E]">{{ error.message }}</p>
            <div class="pt-4">
                <Link href="/" class="btn-stamp btn-stamp-primary px-5 py-2.5 text-sm">
                    <ArrowLeft class="w-4 h-4" />
                    Về trang chủ Lexis TOEIC
                </Link>
            </div>
        </section>
    </PublicLayout>
</template>
