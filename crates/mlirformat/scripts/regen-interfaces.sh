#!/bin/sh
# Regenerates the op interface traits in src/interfaces from the ODS in td/: every file of
# `mlir/Interfaces`, and the `mlir/IR` interfaces those build on.
#   scripts/regen-interfaces.sh
set -e
cd "$(dirname "$0")/.."
cargo build -q --release --bin mlirformat
MLIRFORMAT=$(cargo metadata -q --no-deps --format-version 1 | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')/release/mlirformat
"$MLIRFORMAT" tblgen --interfaces -I td -o src/interfaces td/mlir/Interfaces/*.td \
    td/mlir/IR/OpAsmInterface.td td/mlir/IR/RegionKindInterface.td td/mlir/IR/SymbolInterfaces.td \
    td/mlir/Dialect/Arith/IR/ArithOpsInterfaces.td td/mlir/Dialect/Vector/Interfaces/*.td
