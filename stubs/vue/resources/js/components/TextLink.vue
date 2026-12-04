<script setup lang="ts">
import { Link } from '@inertiajs/vue3';

defineProps<{
    href: string;
}>();
</script>

<template>
    <Link :href="href" class="font-medium text-[#1b1b18] underline underline-offset-4">
        <slot />
    </Link>
</template>
