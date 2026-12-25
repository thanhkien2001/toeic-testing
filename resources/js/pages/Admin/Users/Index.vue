<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { Search, Shield, Trash2, Users, X } from 'lucide-vue-next';
import { ref } from 'vue';
import AdminLayout from '@/layouts/AdminLayout.vue';

interface AdminUserRow {
    id: number;
    name: string;
    email: string;
    role: 'user' | 'reviewer' | 'admin';
    target_score: number;
    attempts_count: number;
    best_score: number | null;
    created_at: string;
    is_self: boolean;
}

const props = defineProps<{
    users: AdminUserRow[];
    filters: {
        q: string | null;
        role: string | null;
    };
}>();

const search = ref(props.filters.q ?? '');
const roleFilter = ref(props.filters.role ?? '');
const deletingUser = ref<AdminUserRow | null>(null);

function applyFilter() {
    router.get(
        '/admin/users',
        {
            q: search.value.trim() || undefined,
            role: roleFilter.value || undefined,
        },
        { preserveState: true, replace: true },
    );
}

function selectRole(role: string) {
    roleFilter.value = role;
    applyFilter();
}

function changeUserRole(user: AdminUserRow, newRole: string) {
    if (newRole === user.role) return;
    router.patch(`/admin/users/${user.id}/role`, { role: newRole }, { preserveScroll: true });
}

function confirmDelete() {
    if (!deletingUser.value) return;
    const id = deletingUser.value.id;
    deletingUser.value = null;
    router.delete(`/admin/users/${id}`, { preserveScroll: true });
}
</script>

<template>
    <AdminLayout>
        <section class="bg-paper-grid border-b-[1.5px] border-[#111E1A]">
            <div class="mx-auto max-w-7xl px-4 sm:px-6 py-8 space-y-5">
                <div class="flex flex-wrap items-end justify-between gap-4">
                    <div>
                        <h1 class="font-serif text-3xl font-extrabold text-[#111E1A] flex items-center gap-2.5">
                            <Users class="w-7 h-7 text-[#11574A]" /> Quản lý Người dùng
                        </h1>
                        <p class="text-sm font-medium text-[#34443E] mt-1 tabular-nums">
                            Đang hiển thị {{ users.length }} tài khoản. Nâng/hạ quyền Admin, Reviewer hoặc xóa tài khoản spam.
                        </p>
                    </div>
                </div>

                <div class="p-4 bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] flex flex-col md:flex-row gap-3 items-stretch md:items-center justify-between">
                    <form class="flex-1 flex gap-2" @submit.prevent="applyFilter">
                        <div class="relative flex-1">
                            <Search class="w-4 h-4 text-[#34443E] absolute left-3 top-1/2 -translate-y-1/2" />
                            <input
                                v-model="search"
                                type="text"
                                placeholder="Tìm theo tên hoặc email..."
                                class="w-full pl-9 pr-3 py-2 text-sm bg-[#F7F4EE] border border-[#DBD3C5] rounded-[4px] focus:outline-none focus:border-[#111E1A]"
                            />
                        </div>
                        <button type="submit" class="btn-stamp btn-stamp-ink px-4 py-2 text-xs">Tìm</button>
                    </form>

                    <div class="flex flex-wrap items-center gap-1.5">
                        <button
                            v-for="r in [
                                { val: '', label: 'Tất cả' },
                                { val: 'admin', label: 'Admin' },
                                { val: 'reviewer', label: 'Reviewer' },
                                { val: 'user', label: 'User' },
                            ]"
                            :key="r.val"
                            type="button"
                            class="px-3 py-1.5 rounded-[3px] text-xs font-bold border cursor-pointer"
                            :class="
                                roleFilter === r.val
                                    ? 'bg-[#111E1A] text-[#FFFDF9] border-[#111E1A]'
                                    : 'bg-[#F7F4EE] text-[#34443E] border-[#DBD3C5] hover:border-[#111E1A]'
                            "
                            @click="selectRole(r.val)"
                        >
                            {{ r.label }}
                        </button>
                        <button
                            v-if="search || roleFilter"
                            type="button"
                            class="p-1.5 text-[#C84B28] hover:bg-[#C84B28]/10 rounded-[3px] cursor-pointer"
                            @click="
                                search = '';
                                roleFilter = '';
                                applyFilter();
                            "
                        >
                            <X class="w-4 h-4" />
                        </button>
                    </div>
                </div>
            </div>
        </section>

        <section class="mx-auto max-w-7xl px-4 sm:px-6 pt-8">
            <div class="bg-[#FFFDF9] border-[1.5px] border-[#111E1A] rounded-[5px] overflow-x-auto">
                <table class="w-full text-sm">
                    <thead class="bg-[#111E1A] text-[#FFFDF9] text-xs font-bold">
                        <tr>
                            <th class="py-3 px-4 text-left">Thành viên</th>
                            <th class="py-3 px-4 text-left">Quyền hạn</th>
                            <th class="py-3 px-4 text-right">Mục tiêu</th>
                            <th class="py-3 px-4 text-right">Lượt thi</th>
                            <th class="py-3 px-4 text-right">Điểm cao nhất</th>
                            <th class="py-3 px-4 text-right">Ngày tạo</th>
                            <th class="py-3 px-4 text-right">Thao tác</th>
                        </tr>
                    </thead>
                    <tbody class="divide-y divide-[#DBD3C5]">
                        <tr v-for="u in users" :key="u.id" class="hover:bg-[#F7F4EE]">
                            <td class="py-3 px-4">
                                <div class="font-bold text-[#111E1A] flex items-center gap-1.5">
                                    <span>{{ u.name }}</span>
                                    <span
                                        v-if="u.is_self"
                                        class="px-1.5 py-0.5 text-[11px] font-extrabold rounded-[3px] bg-[#E0F0EB] text-[#11574A]"
                                    >
                                        Bạn
                                    </span>
                                </div>
                                <div class="text-xs font-medium text-[#34443E]">{{ u.email }}</div>
                            </td>
                            <td class="py-3 px-4">
                                <div class="inline-flex items-center gap-1.5">
                                    <Shield
                                        class="w-3.5 h-3.5"
                                        :class="
                                            u.role === 'admin'
                                                ? 'text-[#C84B28]'
                                                : u.role === 'reviewer'
                                                  ? 'text-[#11574A]'
                                                  : 'text-[#8C8476]'
                                        "
                                    />
                                    <select
                                        :value="u.role"
                                        :disabled="u.is_self"
                                        class="px-2 py-1 text-xs font-bold bg-[#F7F4EE] border border-[#CFC6B6] rounded-[3px] disabled:opacity-55 cursor-pointer"
                                        @change="changeUserRole(u, ($event.target as HTMLSelectElement).value)"
                                    >
                                        <option value="user">User</option>
                                        <option value="reviewer">Reviewer</option>
                                        <option value="admin">Admin</option>
                                    </select>
                                </div>
                            </td>
                            <td class="py-3 px-4 text-right font-bold tabular-nums">{{ u.target_score }}</td>
                            <td class="py-3 px-4 text-right font-bold tabular-nums">{{ u.attempts_count }}</td>
                            <td class="py-3 px-4 text-right font-extrabold tabular-nums text-[#11574A]">
                                {{ u.best_score ? `${u.best_score}/990` : '—' }}
                            </td>
                            <td class="py-3 px-4 text-right text-xs font-semibold tabular-nums text-[#34443E]">
                                {{ u.created_at }}
                            </td>
                            <td class="py-3 px-4 text-right">
                                <button
                                    type="button"
                                    :disabled="u.is_self || u.role === 'admin'"
                                    class="inline-flex items-center gap-1 px-2.5 py-1 rounded-[3px] border border-[#DBD3C5] text-xs font-bold text-[#C84B28] hover:border-[#C84B28] hover:bg-[#C84B28]/8 disabled:opacity-35 disabled:cursor-not-allowed cursor-pointer"
                                    title="Xóa tài khoản"
                                    @click="deletingUser = u"
                                >
                                    <Trash2 class="w-3.5 h-3.5" /> Xóa
                                </button>
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>
        </section>

        <!-- Delete Confirmation Modal -->
        <div
            v-if="deletingUser"
            class="fixed inset-0 z-50 bg-[#111E1A]/70 flex items-center justify-center p-4"
            @click.self="deletingUser = null"
        >
            <div class="max-w-md w-full bg-[#FFFDF9] border-2 border-[#111E1A] rounded-[5px] shadow-[8px_8px_0_#111E1A] p-6 space-y-4">
                <h2 class="font-serif text-xl font-bold text-[#C84B28]">Xác nhận xóa tài khoản?</h2>
                <p class="text-sm text-[#34443E]">
                    Bạn chuẩn bị xóa vĩnh viễn tài khoản <strong>{{ deletingUser.name }}</strong>
                    ({{ deletingUser.email }}). Hành động này không thể hoàn tác.
                </p>
                <div class="flex gap-3 pt-2">
                    <button type="button" class="btn-stamp btn-stamp-paper flex-1 py-2 text-sm" @click="deletingUser = null">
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
