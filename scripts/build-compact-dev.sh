#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

wasm_opt=${WASM_OPT:-wasm-opt}
if ! command -v "$wasm_opt" >/dev/null; then
    printf 'Install Binaryen or set WASM_OPT to the wasm-opt executable.\n' >&2
    exit 127
fi

export LEPTOS_SITE_ROOT=${LEPTOS_SITE_ROOT:-target/compact-dev}
export LEPTOS_HASH_FILES=false
cargo leptos build

wasm="$LEPTOS_SITE_ROOT/${LEPTOS_SITE_PKG_DIR:-pkg}/${LEPTOS_OUTPUT_NAME:-HiveGame}.wasm"
rm -f -- "$wasm.br" "$wasm.gz"
optimized=$(mktemp "${wasm}.XXXXXX")
trap 'rm -f -- "$optimized"' EXIT

"$wasm_opt" -O1 -g --enable-bulk-memory --enable-nontrapping-float-to-int \
    "$wasm" -o "$optimized"
test -s "$optimized"
if [ "$(wc -c < "$optimized")" -lt "$(wc -c < "$wasm")" ]; then
    chmod 0644 "$optimized"
    mv -f -- "$optimized" "$wasm"
fi
