<script lang="ts">
    import laravel from '../../images/laravel.svg';

    interface Props {
        laravelVersion: string;
    }

    let { laravelVersion }: Props = $props();
</script>

<div class="relative flex min-h-screen flex-col items-center justify-center overflow-hidden bg-white text-[#706f6c]">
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
