# Everything there is to do with this project. `just` lists the recipes.

tools := justfile_directory() / "target/tools"
export PATH := tools / "bin:" + env("PATH")

_default:
    @just --list

# Install the pinned helper tools into target/tools.
setup:
    rustup target add wasm32-unknown-unknown
    cargo install wasm-bindgen-cli --version 0.2.130 --root {{tools}}
    cd web && bun install

# Mesh, cut and carve everything into web/public/library.apm.
bake:
    cargo run -q --release -p apm-tools --bin bake

# Draw every moment of the tour once. Fails if one cannot be drawn, or if a recording is never shown.
rehearse:
    cargo run -q --release -p apm-tools --bin rehearse

# Simulate the chemistry again. Takes about an hour and a half on a fast machine.
md:
    cargo run --release -p apm-md --bin bake-md -- --out web/assets/md

# Rewrite docs/GAPS.md from the ledger.
gaps:
    cargo run -q -p apm-tools --bin gaps

# Rewrite docs/ROADMAP.md from the programme in apm-core.
roadmap:
    cargo run -q -p apm-tools --bin roadmap

# Rewrite docs/ENGINEERING.md: margins, parts, the way up, and prices.
engineering:
    cargo run -q -p apm-tools --bin engineering

# Rewrite docs/STRATEGIES.md: rival ideas for the latch and for laying carbon.
strategies:
    cargo run -q -p apm-tools --bin strategies

# Speak the script (only changed lines) and rebuild the timeline. Needs ELEVENLABS_API_KEY.
narrate *args:
    python3 tools/narrate.py {{args}}

# Compile the simulation to WebAssembly.
wasm:
    cargo build -q -p apm-web --profile wasm --target wasm32-unknown-unknown
    wasm-bindgen target/wasm32-unknown-unknown/wasm/apm_web.wasm --target web --out-dir web/pkg
    cd web && bunx wasm-opt pkg/apm_web_bg.wasm -O3 --enable-simd --enable-bulk-memory --enable-nontrapping-float-to-int \
        --enable-sign-ext --enable-mutable-globals --enable-reference-types --enable-multivalue -o pkg/apm_web_bg.wasm
    @ls -l web/pkg/apm_web_bg.wasm | awk '{printf "%.2f MB of wasm\n", $5 / 1e6}'

# Bundle the page into web/dist.
web:
    cd web && bun run build

# Everything the site needs, from scratch.
build: bake rehearse wasm web

# Serve the built site.
serve port="8080":
    cd web && bun run serve {{port}}

# Tests, lints and formatting.
check:
    cargo fmt --check
    cargo clippy -q --workspace --all-targets -- -D warnings
    cargo test -q --workspace

# Play the tour and look for sudden jumps in the picture.
defects *args:
    cargo run -q --release -p apm-tools --bin defects -- {{args}}

# Play the tour and look for things that grow or shrink, which no real thing does. Takes seconds.
rigid *args:
    cargo run -q --release -p apm-tools --bin rigid -- {{args}}

# Play the tour and look for pictures with nothing in them. Takes minutes.
bare *args:
    cargo run -q --release -p apm-tools --bin bare -- {{args}}

# Play the tour and look for things that turn into others where one machine hands them on to the next. Takes a minute.
swaps *args:
    cargo run -q --release -p apm-tools --bin swaps -- {{args}}

# Play the tour and look for things that run into each other. Takes minutes, e.g. `just clash from=440 to=460`.
clash *args:
    cargo run -q --release -p apm-tools --bin clash -- {{args}}

# Film the tour with voice and captions, e.g. `just film copies=signal`. Needs ffmpeg.
film *args:
    cd web && bun film.ts {{args}}

# Pictures of the story at chosen times, e.g. `just story t=30,60 size=390x844`.
story *args:
    cargo run -q --release -p apm-tools --bin story -- {{args}}

# Check the proofs: that no order of laying pairs avoids their neighbours. Needs Lean 4.
prove:
    lean proofs/Gaps.lean
