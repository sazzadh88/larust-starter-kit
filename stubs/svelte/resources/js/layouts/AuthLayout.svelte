<script lang="ts">
    import { Link, page } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';

    interface Props {
        title: string;
        description: string;
        children: Snippet;
    }

    let { title, description, children }: Props = $props();
</script>

<svelte:head>
    <title>{title}</title>
</svelte:head>

<div class="flex min-h-screen items-center justify-center bg-[#FDFDFC] px-4 py-12 text-[#706f6c]">
    <main class="w-full max-w-sm">
        <Link href="/" class="mb-8 block text-center text-sm font-medium text-[#1b1b18]">
            {page.props.name}
        </Link>
        <div class="grid gap-6 rounded-lg border border-[#19140035] bg-white p-6 shadow-sm sm:p-8">
            <div class="grid gap-1 text-center">
                <h1 class="text-xl font-medium text-[#1b1b18]">{title}</h1>
                <p class="text-sm">{description}</p>
            </div>
            {#if page.props.status}
                <p role="status" class="rounded-md bg-green-50 px-3 py-2 text-center text-sm text-green-700">
                    {page.props.status}
                </p>
            {/if}
            {@render children()}
        </div>
    </main>
</div>
