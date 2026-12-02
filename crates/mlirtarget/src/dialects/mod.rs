//! The GPUs' instruction-set dialects: no upstream MLIR has them, and their programs are only ever
//! written out (machine code, command streams, images), never read back. `isa` is what they share.

pub mod agx;
pub mod apple9;
pub mod image;
pub mod isa;
pub mod rdna2;
