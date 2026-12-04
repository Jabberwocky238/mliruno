#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.amx.tile_zero`: tile zero operation
///
/// Zeroes the destination tile, with the shape defined by the 2-dim
/// vector type of the result.
///
/// The operation is eventually lowered into the "tilezero" instruction
/// with the corresponding tile configuration.
///
/// With the write memory effect, each `x86.amx.tile_zero` operation serves as
/// a compilation hint to use a separate tile register.
///
/// Example:
///
/// ```mlir
///   %0 = x86.amx.tile_zero : !x86.amx.tile<16x16xbf16>
/// ```
#[mlir::op("x86.amx.tile_zero", format = "attr-dict `:` qualified(type($res))", results(res), traits(X86IntrinsicOp), effects(write(op)))]
pub struct TileZeroOp<'a> {
    #[dtype(strip = "x86.amx.tile")]
    pub res: Type<'a>,
}
