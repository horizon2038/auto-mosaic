#!/bin/sh
set -eu
cd "$(dirname "$0")"

target=wasm32-unknown-unknown
out=dist/auto-mosaic
bindgen="${WASM_BINDGEN:-wasm-bindgen}"
if ! command -v "$bindgen" >/dev/null && [ -x target/web-tools/wasm-bindgen ]; then
    bindgen=target/web-tools/wasm-bindgen
fi
if ! command -v "$bindgen" >/dev/null; then
    echo "Install wasm-bindgen-cli using the version in Cargo.lock." >&2
    exit 1
fi
cargo rustc --locked --profile web -p auto-mosaic --lib --target "$target" --crate-type cdylib
mkdir -p "$out"
"$bindgen" "target/$target/web/auto_mosaic.wasm" --target web --out-name core --out-dir "$out" --no-typescript
for file in index.html auto-mosaic.js worker.js style.css; do
    cp "src/infrastructure/web/$file" "$out/"
done
cp LICENSE assets/icon.svg "$out/"
cp src/infrastructure/models/LICENSE "$out/SeetaFace-LICENSE"
printf 'Built %s/\n' "$out"
