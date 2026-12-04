<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';

import laravel from '../../images/laravel.svg';
import sky from '../../images/sky.webp';

defineProps<{
    laravelVersion: string;
}>();

const docs = 'https://laravel.com/rust/docs';

const page = usePage();
</script>

<template>
    <div
        class="relative flex min-h-screen flex-col items-center justify-center overflow-hidden bg-white text-[#706f6c]"
    >
        <div
            class="absolute inset-0 bg-cover bg-top bg-no-repeat opacity-20"
            :style="{ backgroundImage: `url(${sky})` }"
        />

        <nav class="absolute top-6 right-6 flex items-center gap-4 text-sm font-medium text-[#1b1b18]">
            <Link v-if="page.props.auth.user" href="/dashboard">Dashboard</Link>
            <template v-else>
                <Link href="/login">Log in</Link>
                <Link
                    href="/register"
                    class="rounded-md border border-[#19140035] px-4 py-1.5 hover:border-[#1915014a]"
                >
                    Register
                </Link>
            </template>
        </nav>

        <footer class="absolute inset-x-0 bottom-6 flex items-center justify-center gap-4">
            <img
                :src="laravel"
                alt="Laravel"
                :title="`Laravel for Rust v${laravelVersion}`"
                class="h-6 w-auto opacity-65"
            />
            <a
                :href="docs"
                target="_blank"
                class="font-medium text-zinc-400 underline decoration-zinc-500/30 underline-offset-4 transition hover:decoration-zinc-500 text-[11px]"
            >
                Documentation
            </a>
        </footer>
    </div>
</template>
