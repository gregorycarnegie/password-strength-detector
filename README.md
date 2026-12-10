# Password Strength Checker

A static password checker. Topcoat renders the page at build time, and the Rust
implementation of zxcvbn scores passwords in the browser through WebAssembly.
The page sends no passwords and uses no browser storage.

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
