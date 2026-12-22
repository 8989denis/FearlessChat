#!/usr/bin/env bash
# Buduje rustowy worker WASM i generuje glue wasm-bindgen.
# Wynik (out/*.js + out/*.wasm) jest wkompilowany w aplikację.
set -euo pipefail
cd "$(dirname "$0")"

cargo build --release --target wasm32-unknown-unknown --offline

WASM_BINDGEN="${WASM_BINDGEN:-$HOME/.local/share/.dx/tools/wasm-bindgen-0.2.130/wasm-bindgen}"
mkdir -p out
"$WASM_BINDGEN" --target web --no-typescript \
    --out-dir out \
    target/wasm32-unknown-unknown/release/souls_image_worker.wasm

echo "gotowe: worker/out/"
