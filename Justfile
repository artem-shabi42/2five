default: check

check:
    cargo check --workspace --all-targets

test:
    cargo test --workspace

test-release:
    cargo test --workspace --release

fmt:
    cargo fmt --all

clippy:
    cargo clippy --workspace --all-targets -- -D warnings

build:
    cargo build --workspace

run:
    cargo run -p testbench

smoke:
    cargo run -p testbench -- --smoke
