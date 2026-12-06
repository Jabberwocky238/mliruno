//! 上游 MLIR x86 方言的 `x86.avx512.mask.scalef`：AVX-512 `vscalefps` / `vscalefpd`（带写掩码）。

#[allow(unused_imports)]
use mlircontext::{Attribute, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

use super::lane_bits;

#[mlir::op(
    "x86.avx512.mask.scalef",
    format = "$src `,` $a `,` $b `,` $k `,` $rounding attr-dict `:` type($dst)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, X86IntrinsicOp, AllTypesMatch(src, a, b, dst))
)]
pub struct MaskScaleFOp {
    pub src: ValueId,
    pub a: ValueId,
    pub b: ValueId,
    #[dtype(map(dst, lane_bits))]
    pub k: ValueId,
    #[dtype(is = i32)]
    pub rounding: ValueId,
    pub dst: Type<'static>,
}
