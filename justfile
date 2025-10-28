# https://just.systems

build:
    cargo build --target wasm32-unknown-unknown --release && cp target/wasm32-unknown-unknown/release/typst_oxdraw.wasm typst-package

docs:
    typlite README.typ --assets-path assets
