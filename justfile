# https://just.systems

build:
    cargo build --target wasm32-unknown-unknown --release && cp target/wasm32-unknown-unknown/release/typst_oxdraw.wasm typst-package

docs:
    typlite README.typ --assets-path assets

publish:    
    cp -r assets typst-package/assets
    cp README.md typst-package/README.md
    cp LICENSE typst-package/LICENSE
    cd typst-package && typship publish universe
    rm -rf typst-package/assets
    rm typst-package/README.md
    rm typst-package/LICENSE
