//! MLIR in Rust under one name: the text format and IR (`format`, mlirformat), passes and
//! rewriting (`pass`, mlirpass), and the llvm side, lowering into llvm and machine code (`llvm`,
//! mlirllvm). The integration tests in `tests/` span several crates (`cargo test -p mliruno`).

#![no_std]

/// The MLIR text format, IR and dialects (mlirformat)
pub mod format {
    pub use mlirformat::*;
}

/// Passes, pattern rewriting and dialect conversion (mlirpass)
pub mod pass {
    pub use mlirpass::*;
}

/// Lowering into the llvm dialect and machine code from it (mlirllvm)
pub mod llvm {
    pub use mlirllvm::*;
}
