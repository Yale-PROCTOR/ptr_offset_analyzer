#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
	echo "Usage: ptr_offset_analyzer.sh [OPTIONS] <PROJECT_PATH>"
	exit 1
fi

cargo build --release

rustc --crate-type=rlib --crate-name=runtime_logger $(pwd)/src/runtime/runtime_logger.rs
export RUSTFLAGS="--extern runtime_logger=$(pwd)/libruntime_logger.rlib"

RUSTC_WORKSPACE_WRAPPER=$(pwd)/target/release/ptr_offset_analyzer \
cargo check --manifest-path $1/Cargo.toml

cargo run --manifest-path=../test_app/Cargo.toml


