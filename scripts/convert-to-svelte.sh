#!/usr/bin/env bash
# Converts a fresh `laravel new --rust` application (React) to Svelte 5 + Inertia + TypeScript.
set -euo pipefail

app="${1:?usage: scripts/convert-to-svelte.sh <path-to-app>}"
cd "$app"

if [[ ! -f resources/js/app.tsx ]] || ! grep -q '"@inertiajs/react"' package.json; then
    echo "error: $app isn't a fresh React application (expected resources/js/app.tsx and @inertiajs/react)" >&2
    exit 1
fi

inertia="$(node -p "require('./package.json').dependencies['@inertiajs/react']")"

npm uninstall --silent react react-dom @types/react @types/react-dom @vitejs/plugin-react @inertiajs/react vgpu @vgpu/wgsl
npm install --silent "svelte@^5" "@inertiajs/svelte@$inertia" "@inertiajs/vite@$inertia"
npm install --silent --save-dev "@sveltejs/vite-plugin-svelte@^7" "svelte-check@^4"
npm pkg set "scripts.types:check=svelte-check --tsconfig ./tsconfig.json --fail-on-warnings"

cat > vite.config.ts <<'EOF'
import inertia from '@inertiajs/vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig({
    lint: {
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'resources/views/**'],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.ts',
            refresh: ['resources/views/**'],
            // The Rust server uses HTTP by default.
            detectTls: false,
        }),
        inertia(),
        svelte(),
        tailwindcss(),
    ]),
    server: {
        host: 'localhost',
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});
EOF

# Without a svelte.config.js, svelte-check loads vite.config.ts, whose Laravel plugin refuses to run when CI=true...
cat > svelte.config.js <<'EOF'
/** @type {import("@sveltejs/vite-plugin-svelte").SvelteConfig} */
export default {};
EOF

cat > tsconfig.json <<'EOF'
{
    "compilerOptions": {
        "target": "ESNext",
        "module": "ESNext",
        "moduleResolution": "bundler",
        "strict": true,
        "noEmit": true,
        "isolatedModules": true,
        "verbatimModuleSyntax": true,
        "esModuleInterop": true,
        "skipLibCheck": true,
        "forceConsistentCasingInFileNames": true,
        "types": ["vite/client", "node"],
        "paths": {
            "@/*": ["./resources/js/*"]
        }
    },
    "include": ["resources/js/**/*.ts", "resources/js/**/*.svelte", "vite.config.ts"]
}
EOF

perl -0pi -e 's/^[ \t]*\{\{ vite_react_refresh\(\) \}\}\n//m; s{resources/js/app\.tsx}{resources/js/app.ts}g; s{~ "\.tsx"}{~ ".svelte"}g' resources/views/app.html

cat > resources/js/app.ts <<'EOF'
import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/svelte';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
EOF

cat > resources/js/pages/Error.svelte <<'EOF'
<script lang="ts">
    interface Props {
        error: {
            status: number;
            message: string;
        };
    }

    let { error }: Props = $props();
</script>

<div class="flex min-h-screen items-center justify-center bg-white px-6 text-[#1b1b18]">
    <main class="flex items-center gap-4 text-[#706f6c]">
        <span class="border-r border-[#1b1b18]/10 pr-4 text-lg font-medium text-[#1b1b18]">
            {error.status}
        </span>
        <p class="text-sm">{error.message}</p>
    </main>
</div>
EOF

cat > resources/js/pages/Welcome.svelte <<'EOF'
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
EOF

rm -rf resources/js/app.tsx resources/js/pages/Error.tsx resources/js/pages/Welcome.tsx resources/js/welcome

echo "Converted $app to Svelte."
