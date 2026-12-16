#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

mkdir -p dist
cargo run --locked -p render-site -- dist/index.html
cargo build --locked --release --target wasm32-unknown-unknown -p password-score
wasm-bindgen --target web --no-typescript --out-dir dist/pkg \
  target/wasm32-unknown-unknown/release/password_score.wasm
cp web/app.js web/passphrase.js web/style.css web/favicon.svg dist/
