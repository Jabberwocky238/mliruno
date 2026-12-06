//! 上游 MLIR x86 方言的 `x86.avx.cvt.packed.odd.indexed_to_f32`：AVX-NE-CONVERT `vcvtneobf162ps` / `vcvtneoph2ps`：奇数下标元素转成 f32。

#[allow(unused_imports)]
use mlircontext::{Attribute, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::op(
    "x86.avx.cvt.packed.odd.indexed_to_f32",
    format = "$a attr-dict `:` type($a) `->` type($dst)",
    traits(X86IntrinsicOp)
)]
pub struct CvtPackedOddIndexedToF32Op {
    pub a: ValueId,
    pub dst: Type<'static>,
}
