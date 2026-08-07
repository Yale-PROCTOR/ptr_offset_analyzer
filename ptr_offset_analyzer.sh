#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
	echo "Usage: $(basename "$0") [OPTIONS] <PROJECT_PATH>"
	exit 1
fi

PROJECT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
INSTRUMENTER_BIN_DIR="${PROJECT_DIR}/instrumenter/target/release"
RUNTIME_BIN_DIR="${PROJECT_DIR}/runtime/target/release"

build_subpackage() {
	cargo build --manifest-path "${PROJECT_DIR}/${1}/Cargo.toml" --release
}

build_subpackage instrumenter
build_subpackage runtime

RUSTFLAGS="-L ${RUNTIME_BIN_DIR}/deps --extern runtime_logger=${RUNTIME_BIN_DIR}/libruntime.rlib" \
RUSTC_WORKSPACE_WRAPPER="${INSTRUMENTER_BIN_DIR}/instrumenter" \
cargo build --manifest-path "$1/Cargo.toml"
