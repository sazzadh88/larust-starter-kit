<script lang="ts">
    import { Link, page } from '@inertiajs/svelte';

    import laravel from '../../images/laravel.svg';
    import sky from '../../images/sky.webp';

    interface Props {
        laravelVersion: string;
    }

    let { laravelVersion }: Props = $props();
</script>

<div class="relative flex min-h-screen flex-col items-center justify-center overflow-hidden bg-white text-[#706f6c]">
    <div
        class="absolute inset-0 bg-cover bg-top bg-no-repeat opacity-20"
        style:background-image={`url(${sky})`}
    ></div>

    <nav class="absolute top-6 right-6 flex items-center gap-4 text-sm font-medium text-[#1b1b18]">
        {#if page.props.auth.user}
            <Link href="/dashboard">Dashboard</Link>
        {:else}
            <Link href="/login">Log in</Link>
            <Link href="/register" class="rounded-md border border-[#19140035] px-4 py-1.5 hover:border-[#1915014a]">
                Register
            </Link>
        {/if}
    </nav>

    <footer class="absolute inset-x-0 bottom-6 flex items-center justify-center gap-4">
        <img src={laravel} alt="Laravel" title={`Laravel for Rust v${laravelVersion}`} class="h-6 w-auto opacity-65" />
        <a
            href="https://laravel.com/rust/docs"
            target="_blank"
            class="text-[11px] font-medium text-zinc-400 underline decoration-zinc-500/30 underline-offset-4 transition hover:decoration-zinc-500"
        >
            Documentation
        </a>
    </footer>
</div>
