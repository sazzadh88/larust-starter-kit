<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';

    let { href, children }: { href: string; children: Snippet } = $props();
</script>

<Link {href} class="font-medium text-[#1b1b18] underline underline-offset-4">
    {@render children()}
</Link>
