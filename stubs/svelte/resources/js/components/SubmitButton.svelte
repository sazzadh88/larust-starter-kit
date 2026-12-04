<script lang="ts">
    import type { Snippet } from 'svelte';

    let { processing, children }: { processing: boolean; children: Snippet } = $props();
</script>

<button
    type="submit"
    disabled={processing}
    class="w-full rounded-md bg-[#1b1b18] px-4 py-2 text-sm font-medium text-white transition hover:bg-black disabled:opacity-50"
>
    {@render children()}
</button>
