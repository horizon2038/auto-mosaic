# Auto Mosaic

Pixelate faces offline with Rust and WebGPU. Drag over missed areas and review the result before saving a copy.

- **macOS, Windows, Linux** — Run `cargo run --release` for the GPUI editor. Use `./bundle.sh` for a macOS app.
- **Android and iOS** — See [mobile builds](src/infrastructure/MOBILE.md).

Run `cargo test --workspace`. [main.rs](src/main.rs) wires the adapters to the application.

[MIT](LICENSE) © 2026 Rekka "horizon" IGUMI. [SeetaFace model](src/infrastructure/models/LICENSE) under BSD-2-Clause.
