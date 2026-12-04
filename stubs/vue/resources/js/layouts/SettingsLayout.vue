<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';

import AppLayout from '@/layouts/AppLayout.vue';

defineProps<{
    title: string;
}>();

const tabs = [
    { href: '/settings/profile', label: 'Profile' },
    { href: '/settings/password', label: 'Password' },
    { href: '/settings/two-factor', label: 'Two-factor auth' },
    { href: '/settings/devices', label: 'Devices' },
];

const page = usePage();
</script>

<template>
    <AppLayout :title="title">
        <div class="grid gap-1">
            <h1 class="text-xl font-medium text-[#1b1b18]">Settings</h1>
            <p class="text-sm">Manage your profile and account settings</p>
        </div>
        <div class="flex flex-col gap-8 md:flex-row">
            <nav class="flex gap-1 md:w-48 md:flex-col">
                <Link
                    v-for="tab in tabs"
                    :key="tab.href"
                    :href="tab.href"
                    :aria-current="page.url.startsWith(tab.href) ? 'page' : undefined"
                    class="rounded-md px-3 py-2 text-sm font-medium text-[#1b1b18] hover:bg-zinc-100 aria-[current=page]:bg-zinc-100"
                >
                    {{ tab.label }}
                </Link>
            </nav>
            <div class="grid max-w-xl flex-1 gap-10">
                <slot />
            </div>
        </div>
    </AppLayout>
</template>
