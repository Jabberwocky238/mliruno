//! 上游 MLIR x86 方言的 `x86.avx512.cvt.packed.f32_to_bf16`：AVX512-BF16 `vcvtneps2bf16`。

#[allow(unused_imports)]
use mlircontext::{Attribute, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::op(
    "x86.avx512.cvt.packed.f32_to_bf16",
    format = "$a attr-dict `:` type($a) `->` type($dst)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, X86IntrinsicOp)
)]
pub struct CvtPackedF32ToBF16Op {
    pub a: ValueId,
    pub dst: Type<'static>,
}
