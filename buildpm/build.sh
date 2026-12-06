#!/usr/bin/env bash
# Build the WASM engine into web/pkg and the `bpm` server/CLI. Needs: rustup target wasm32-unknown-unknown, wasm-bindgen-cli 0.2.100.
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$PATH:$HOME/.cargo/bin"
cargo build -p bpm-wasm --target wasm32-unknown-unknown --release
wasm-bindgen --target web --out-dir web/pkg target/wasm32-unknown-unknown/release/bpm_wasm.wasm
cargo build -p bpm-server --release
echo "built: target/release/bpm  web/pkg/"
