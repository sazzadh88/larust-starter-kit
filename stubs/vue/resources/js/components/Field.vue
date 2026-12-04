<script setup lang="ts">
defineOptions({ inheritAttrs: false });

defineProps<{
    label: string;
    name: string;
    error?: string;
}>();
</script>

<template>
    <div class="grid gap-1.5">
        <label :for="name" class="text-sm font-medium text-[#1b1b18]">{{ label }}</label>
        <input
            :id="name"
            :name="name"
            :aria-invalid="error ? true : undefined"
            :aria-describedby="error ? `${name}-error` : undefined"
            class="rounded-md border border-[#19140035] px-3 py-2 text-sm text-[#1b1b18] outline-none focus:border-[#1b1b18] read-only:bg-zinc-50 read-only:text-[#706f6c] aria-invalid:border-red-500"
            v-bind="$attrs"
        />
        <p v-if="error" :id="`${name}-error`" class="text-sm text-red-600">{{ error }}</p>
    </div>
</template>
