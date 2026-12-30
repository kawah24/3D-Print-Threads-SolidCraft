# Building on this machine

Rust was installed with rustup (minimal profile) into `%USERPROFILE%\.cargo`. The
host is Windows without the MSVC linker, so the build uses the GNU toolchain and
`rust-lld`:

```sh
rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal
rustup target add wasm32-unknown-unknown --toolchain stable-x86_64-pc-windows-gnu
```

`.cargo/config.toml` sets `linker = "rust-lld"` for `x86_64-pc-windows-gnu` (the
self-contained GNU gcc from rustup has no `liblto_plugin.dll`).

The workspace path is long, so point Cargo at a short target folder to stay under
Windows' path limit:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="C:/Users/User/AppData/Local/Temp/sc3dpt-target"
cargo +stable-x86_64-pc-windows-gnu test
cargo +stable-x86_64-pc-windows-gnu build --release --target wasm32-unknown-unknown
```

Then wrap the core module into a component with `wasm-tools` 1.264 (download the
x86_64 Windows zip from the wasm-tools GitHub releases):

```sh
wasm-tools component new "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/solidcraft_3d_print_threads.wasm" -o plugin.wasm
wasm-tools validate plugin.wasm
wasm-tools component targets wit --world command-plugin plugin.wasm
python scripts/package.py
```

`solidcraft-cli plugin check` and `solidcraft-cli plugin test` verify the package on
the real host.
