#!/usr/bin/env bash
# Converts a fresh `laravel new --rust` application from React to Vue 3.
# Usage: scripts/convert-to-vue.sh <app-dir>
set -euo pipefail

app="${1:?usage: scripts/convert-to-vue.sh <app-dir>}"
cd "$app"

if [ ! -f resources/js/app.tsx ] || ! grep -q '"@inertiajs/react"' package.json; then
    echo "error: $app isn't a fresh React application (expected resources/js/app.tsx and @inertiajs/react)" >&2
    exit 1
fi

npm uninstall --silent react react-dom @types/react @types/react-dom @vitejs/plugin-react @inertiajs/react vgpu @vgpu/wgsl
# Match @inertiajs/vite so both share one @inertiajs/core (and its type augmentation)...
inertia="$(node -p "require('./node_modules/@inertiajs/vite/package.json').version")"
npm install --silent vue "@inertiajs/vue3@~$inertia"
npm install --silent --save-dev @vitejs/plugin-vue vue-tsc
npm pkg set scripts.types:check="vue-tsc --noEmit"

perl -0pi -e "s|import react from '\@vitejs/plugin-react';|import vue from '\@vitejs/plugin-vue';|; s|import \{ wgslVitePlugin \} from '\@vgpu/wgsl/loader-vite';\n||; s|\n\s*wgslVitePlugin\(\),||; s|react\(\),|vue(),|; s|resources/js/app\.tsx|resources/js/app.ts|" vite.config.ts

perl -0pi -e 's|\n\s*\{\{ vite_react_refresh\(\) \}\}||; s|resources/js/app\.tsx|resources/js/app.ts|; s|"\.tsx"\)|".vue")|' resources/views/app.html

perl -0pi -e 's|, "\@vgpu/wgsl/wgsl-types"||; s|"resources/js/\*\*/\*\.tsx"|"resources/js/**/*.tsx", "resources/js/**/*.vue"|' tsconfig.json

rm -rf resources/js/app.tsx resources/js/welcome resources/js/pages/Error.tsx resources/js/pages/Welcome.tsx

cat > resources/js/app.ts <<'EOF'
import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/vue3';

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

cat > resources/js/pages/Error.vue <<'EOF'
<script setup lang="ts">
defineProps<{
    error: {
        status: number;
        message: string;
    };
}>();
</script>

<template>
    <div class="flex min-h-screen items-center justify-center bg-white px-6 text-[#1b1b18]">
        <main class="flex items-center gap-4 text-[#706f6c]">
            <span class="border-r border-[#1b1b18]/10 pr-4 text-lg font-medium text-[#1b1b18]">
                {{ error.status }}
            </span>
            <p class="text-sm">{{ error.message }}</p>
        </main>
    </div>
</template>
EOF

cat > resources/js/pages/Welcome.vue <<'EOF'
<script setup lang="ts">
import laravel from '../../images/laravel.svg';

defineProps<{
    laravelVersion: string;
}>();
</script>

<template>
    <div class="flex min-h-screen flex-col items-center justify-center gap-6 bg-white text-[#706f6c]">
        <img :src="laravel" alt="Laravel" :title="`Laravel for Rust v${laravelVersion}`" class="h-10 w-auto" />
        <a
            href="https://laravel.com/rust/docs"
            target="_blank"
            class="text-sm font-medium text-zinc-500 underline decoration-zinc-500/30 underline-offset-4 transition hover:decoration-zinc-500"
        >
            Documentation
        </a>
    </div>
</template>
EOF

echo "Converted $app to Vue 3. Run: npm run types:check && npm run build"
