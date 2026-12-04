#!/usr/bin/env bash
# Refreshes every stub from a reference app that already has the starter kit installed.
set -euo pipefail

app="${1:?usage: scripts/sync-stubs.sh <path-to-app>}"
cd "$(dirname "$0")/../stubs"

find . -type f | while read -r file; do
    cp "$app/$file" "$file"
done
