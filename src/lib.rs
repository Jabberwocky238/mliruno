//! The workspace's own package: no code, only the integration tests in `tests/` that span several
//! crates (`cargo test -p mliruno`). `tests/bytecode`: MLIR bytecode (`mlirbytecode`) against what
//! `mlir-opt` 23.1.5 writes, for text that `mlirformat` parses and prints.
