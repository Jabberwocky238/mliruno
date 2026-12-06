//! 上游 MLIR x86 方言的 `x86.avx512.mask.rndscale`：AVX-512 `vrndscaleps` / `vrndscalepd`（带写掩码）。

#[allow(unused_imports)]
use mlircontext::{Attribute, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

use super::lane_bits;

#[mlir::op(
    "x86.avx512.mask.rndscale",
    format = "$src `,` $k `,` $a `,` $imm `,` $rounding attr-dict `:` type($dst)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, X86IntrinsicOp, AllTypesMatch(src, a, dst))
)]
pub struct MaskRndScaleOp {
    pub src: ValueId,
    #[dtype(is = i32)]
    pub k: ValueId,
    pub a: ValueId,
    #[dtype(map(dst, lane_bits))]
    pub imm: ValueId,
    #[dtype(is = i32)]
    pub rounding: ValueId,
    pub dst: Type<'static>,
}
