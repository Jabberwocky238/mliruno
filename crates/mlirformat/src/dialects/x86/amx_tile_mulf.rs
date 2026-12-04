#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.amx.tile_mulf`: tile multiplication operation (floating-point)
///
/// Multiplies a "m x k" tile with a "k x n" tile and accumulates the results
/// into a "m x n" destination tile. Supports "f32 <- bf16 x bf16" (with
/// pairs of "bf16") and "f32 <- f8E5M2/f8E4M3FN x f8E5M2/f8E4M3FN".
///
/// The operation is eventually lowered into the "tdpbf16ps/tdpbf8ps/tdpbhf8ps/
/// tdphbf8ps/tdphf8ps" instruction with the corresponding tile configuration.
///
/// Example:
///
/// ```mlir
///   %0 = x86.amx.tile_mulf %a, %b, %c
///     : !x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x16xf32>
/// ```
#[mlir::op("x86.amx.tile_mulf", format = "$lhs `,` $rhs `,` $acc attr-dict `:` qualified(type($lhs)) `,` qualified(type($rhs)) `,` qualified(type($acc))", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, X86IntrinsicOp), effects())]
pub struct TileMulFOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[slot(res)]
    pub acc: ValueId,
    #[dtype(strip = "x86.amx.tile")]
    pub lhs_ty: Type<'a>,
    #[dtype(strip = "x86.amx.tile")]
    pub rhs_ty: Type<'a>,
    #[dtype(strip = "x86.amx.tile")]
    pub res: Type<'a>,
}
