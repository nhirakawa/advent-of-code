default:
  @just --list

build:
  @cargo build --release -q

clean:
  cargo clean

latest: build
  RUST_LOG=debug ./target/release/advent-of-code 2024 latest

all: build
  ./target/release/advent-of-code all

run year day: build
  ./target/release/advent-of-code {{year}} {{day}}

# Run the CI workflow's steps, applying formatting instead of checking it
check: fmt lint build-debug test doctest

fmt:
  cargo fmt --all

fmt-check:
  cargo fmt --all -- --check

lint:
  cargo clippy --all-features --all-targets -- -D warnings

build-debug:
  cargo build

test:
  cargo nextest run

doctest:
  cargo test --workspace --doc
