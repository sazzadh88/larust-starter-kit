#!/usr/bin/env bash
# Refreshes the shared stubs and one frontend's stubs from a reference app that has the kit installed.
set -euo pipefail

app="${1:?usage: scripts/sync-stubs.sh <path-to-app> [react|vue|svelte]}"
frontend="${2:-react}"
stubs="$(cd "$(dirname "$0")/../stubs" && pwd)"

for set in shared "$frontend"; do
    (cd "$stubs/$set" && find . -type f) | while read -r file; do
        cp "$app/$file" "$stubs/$set/$file"
    done
done
