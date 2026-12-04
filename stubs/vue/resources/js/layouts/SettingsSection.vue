<script setup lang="ts">
defineProps<{
    title: string;
    description: string;
}>();
</script>

<template>
    <section class="grid gap-4">
        <div class="grid gap-1">
            <h2 class="font-medium text-[#1b1b18]">{{ title }}</h2>
            <p class="text-sm">{{ description }}</p>
        </div>
        <slot />
    </section>
</template>
