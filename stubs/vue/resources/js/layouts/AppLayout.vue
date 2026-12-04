<script setup lang="ts">
import { Head, Link, usePage } from '@inertiajs/vue3';

defineProps<{
    title: string;
}>();

const page = usePage();
</script>

<template>
    <Head :title="title" />
    <div class="min-h-screen bg-[#FDFDFC] text-[#706f6c]">
        <header class="flex items-center justify-between border-b border-[#19140035] bg-white px-6 py-4">
            <nav class="flex items-center gap-6 text-sm font-medium text-[#1b1b18]">
                <Link href="/">{{ page.props.name }}</Link>
                <Link href="/dashboard">Dashboard</Link>
                <Link href="/settings/profile">Settings</Link>
            </nav>
            <div class="flex items-center gap-4 text-sm">
                <span>{{ page.props.auth.user?.name }}</span>
                <Link
                    href="/logout"
                    method="post"
                    as="button"
                    class="font-medium text-[#1b1b18] underline underline-offset-4"
                >
                    Log out
                </Link>
            </div>
        </header>
        <main class="mx-auto grid max-w-5xl gap-6 px-6 py-10">
            <p v-if="page.props.status" role="status" class="rounded-md bg-green-50 px-3 py-2 text-sm text-green-700">
                {{ page.props.status }}
            </p>
            <slot />
        </main>
    </div>
</template>
