<script lang="ts">
    import type { Snippet } from 'svelte';

    let { title, description, children }: { title: string; description: string; children: Snippet } = $props();
</script>

<section class="grid gap-4">
    <div class="grid gap-1">
        <h2 class="font-medium text-[#1b1b18]">{title}</h2>
        <p class="text-sm">{description}</p>
    </div>
    {@render children()}
</section>
