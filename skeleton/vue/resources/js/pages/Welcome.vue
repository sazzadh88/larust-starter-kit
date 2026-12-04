<script setup lang="ts">
import laravel from '../../images/laravel.svg';

defineProps<{
    laravelVersion: string;
}>();
</script>

<template>
    <div class="flex min-h-screen flex-col items-center justify-center gap-6 bg-white text-[#706f6c]">
        <img :src="laravel" alt="Laravel" :title="`Laravel for Rust v${laravelVersion}`" class="h-10 w-auto" />
        <a
            href="https://laravel.com/rust/docs"
            target="_blank"
            class="text-sm font-medium text-zinc-500 underline decoration-zinc-500/30 underline-offset-4 transition hover:decoration-zinc-500"
        >
            Documentation
        </a>
    </div>
</template>
