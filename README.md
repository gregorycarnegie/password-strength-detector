# Password Strength Checker

A static password checker. Topcoat renders the page at build time, and the Rust
implementation of zxcvbn scores passwords in the browser through WebAssembly.
The page sends no passwords and uses no browser storage.

The passphrase generator lets you choose 3–11 words and optionally uses symbols
as separators. It picks words using the browser’s cryptographic random number
generator and a filtered [BIP-39 English word list](https://github.com/bitcoin/bips/blob/master/bip-0039/english.txt).
The generated phrases are account passwords. Wallet recovery phrases require
the wallet’s own seed-generation process.

## Build locally

Install stable Rust, add `wasm32-unknown-unknown` with
`rustup target add wasm32-unknown-unknown`, and install `wasm-bindgen-cli` at
the same version as `wasm-bindgen` in `Cargo.lock`. Run `./scripts/build.sh`
and serve `dist/` using an HTTP server, for example
`python3 -m http.server 3000 --directory dist`.

## GitHub Pages

Set **Settings → Pages → Build and deployment → Source** to **GitHub Actions**.
The included workflow builds and deploys pushes to `main` and supports manual
runs. All asset URLs are relative so the site works under a repository subpath.
