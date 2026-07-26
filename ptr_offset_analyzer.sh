#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
	echo "Usage: ptr_offset_analyzer.sh [OPTIONS] <PROJECT_PATH>"
	exit 1
fi

PROJECT_DIR="$(pwd)"
INSTRUMENTER_BIN_DIR="${PROJECT_DIR}/instrumenter/target/release"
RUNTIME_BIN_DIR="${PROJECT_DIR}/runtime/target/release"

build_subpackage() {
	cargo build --manifest-path "${PROJECT_DIR}/${1}/Cargo.toml" --release
}

build_subpackage instrumenter
build_subpackage runtime

export RUSTFLAGS="-L ${RUNTIME_BIN_DIR}/deps --extern runtime_logger=${RUNTIME_BIN_DIR}/libruntime.rlib"

RUSTC_WORKSPACE_WRAPPER="${INSTRUMENTER_BIN_DIR}/instrumenter" \
cargo check --manifest-path $1/Cargo.toml

cargo run --manifest-path $1/Cargo.toml


