# Rust image compression worker

<p>
  <a href="README.md">Polski</a> |
  <a href="README.en.md">English</a>
</p>

A separate crate built for `wasm32-unknown-unknown` and run in the browser as a Web Worker.
All image compression in the app (decoding, scaling, lossless WebP / AVIF / JPEG) happens here in Rust, off the UI thread.
`src/views/chat_window.rs` embeds the build output via `include_str!`/`include_bytes!`.

## Build

```sh
./build.sh
```

The script runs `cargo build --release --target wasm32-unknown-unknown` and then `wasm-bindgen` (0.2.130), producing:

- `out/souls_image_worker.js` – wasm-bindgen glue (ES module),
- `out/souls_image_worker_bg.wasm` – the actual Rust/WASM code.

Requires the `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`) and a `wasm-bindgen` CLI version matching the `wasm-bindgen` crate in `Cargo.toml`.
You can override the CLI path with `WASM_BINDGEN=/path ./build.sh`.

## Manual test

```sh
python3 -m http.server 8899   # in this directory
```

Open <http://localhost:8899/test.html> – the page generates a test image, compresses it with the worker to 200 KB, and checks that the result can be decoded.
The result is shown on the page (`DONE OK` / `DONE FAIL`).
