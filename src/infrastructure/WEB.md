# Static sites

Copy the entire `dist/auto-mosaic/` directory to your site. Keep the `snippets/` folder and both license files. Add the following to an HTML page on the same origin, adjusting the script URL to match your deployment.

```html
<script type="module" src="/auto-mosaic/auto-mosaic.js"></script>
<auto-mosaic></auto-mosaic>
```

The component resolves its assets relative to the script. To use it as a standalone page, link to `/auto-mosaic/index.html`. Serve it over HTTPS with `.wasm` mapped to `application/wasm`. No API server, CDN or runtime package manager is needed.

The first file selection starts a worker and loads the Wasm module with its bundled face detector. Image data stays in the browser. The worker uses WebGPU when available and falls back to Wasm. Drag to mask additional areas and save a full-resolution PNG or JPEG.

## Build from source

Run these commands from the repository root. The CLI version must match `wasm-bindgen` in `Cargo.lock`.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
./build-web.sh
node tests/web.mjs
python3 -m http.server 8000 --bind 127.0.0.1 --directory dist/auto-mosaic
```

The smoke test uses Node.js 22+. Open [the local preview](http://127.0.0.1:8000/) in a browser.
