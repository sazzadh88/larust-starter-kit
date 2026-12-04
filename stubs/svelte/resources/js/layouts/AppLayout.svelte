<script lang="ts">
    import { Link, page } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';

    interface Props {
        title: string;
        children: Snippet;
    }

    let { title, children }: Props = $props();
</script>

<svelte:head>
    <title>{title}</title>
</svelte:head>

<div class="min-h-screen bg-[#FDFDFC] text-[#706f6c]">
    <header class="flex items-center justify-between border-b border-[#19140035] bg-white px-6 py-4">
        <nav class="flex items-center gap-6 text-sm font-medium text-[#1b1b18]">
            <Link href="/">{page.props.name}</Link>
            <Link href="/dashboard">Dashboard</Link>
            <Link href="/settings/profile">Settings</Link>
        </nav>
        <div class="flex items-center gap-4 text-sm">
            <span>{page.props.auth.user?.name}</span>
            <Link href="/logout" method="post" as="button" class="font-medium text-[#1b1b18] underline underline-offset-4">
                Log out
            </Link>
        </div>
    </header>
    <main class="mx-auto grid max-w-5xl gap-6 px-6 py-10">
        {#if page.props.status}
            <p role="status" class="rounded-md bg-green-50 px-3 py-2 text-sm text-green-700">
                {page.props.status}
            </p>
        {/if}
        {@render children()}
    </main>
</div>
