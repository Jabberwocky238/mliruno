#!/bin/sh
# Regenerates the op interface traits in src/interfaces from the ODS in td/: every file of
# `mlir/Interfaces`, the `mlir/IR` interfaces those build on, and the dialect interfaces passes
# ask for across dialects (Arith's, Vector's, Bufferization's AllocationOpInterface, Transform's).
#   scripts/regen-interfaces.sh
set -e
cd "$(dirname "$0")/.."
cargo build -q --release --bin mlirformat
MLIRFORMAT=$(cargo metadata -q --no-deps --format-version 1 | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')/release/mlirformat
"$MLIRFORMAT" tblgen --interfaces -I td -o src/interfaces td/mlir/Interfaces/*.td \
    td/mlir/IR/OpAsmInterface.td td/mlir/IR/RegionKindInterface.td td/mlir/IR/SymbolInterfaces.td \
    td/mlir/Dialect/Arith/IR/ArithOpsInterfaces.td td/mlir/Dialect/Vector/Interfaces/*.td \
    td/mlir/Dialect/Bufferization/IR/AllocationOpInterface.td \
    td/mlir/Dialect/Transform/Interfaces/TransformInterfaces.td
