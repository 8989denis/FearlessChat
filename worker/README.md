# Rustowy worker kompresji obrazów

![language-english](https://img.shields.io/badge/language-English-005e20?style=for-the-badge&logo=english&logoColor=white)
![language-polish](https://img.shields.io/badge/language-Polski-F7DF1E?style=for-the-badge)

Osobny crate budowany do `wasm32-unknown-unknown` i uruchamiany w przeglądarce
jako Web Worker. W aplikacji cała kompresja obrazów (dekodowanie, skalowanie,
WebP bezstratny / AVIF / JPEG) dzieje się tutaj – w Rust, poza wątkiem UI.
`src/views/chat_window.rs` wkompilowuje wynik przez `include_str!`/`include_bytes!`.

## Budowanie

```sh
./build.sh
```

Skrypt robi `cargo build --release --target wasm32-unknown-unknown` i uruchamia
`wasm-bindgen` (0.2.130), tworząc:

- `out/souls_image_worker.js` – glue wasm-bindgen (moduł ES),
- `out/souls_image_worker_bg.wasm` – właściwy kod Rusta.

Wymagany target `wasm32-unknown-unknown` (`rustup target add wasm32-unknown-unknown`)
oraz `wasm-bindgen` w wersji zgodnej z `wasm-bindgen` w `Cargo.toml`.
Ścieżkę do CLI można podać przez `WASM_BINDGEN=/ścieżka ./build.sh`.

## Test ręczny

```sh
python3 -m http.server 8899   # w tym katalogu
```

Otwórz <http://localhost:8899/test.html> – strona generuje obraz testowy,
kompresuje go workerem do 200 KB i sprawdza, czy wynik da się zdekodować.
Wynik widać na stronie (`DONE OK` / `DONE FAIL`).
