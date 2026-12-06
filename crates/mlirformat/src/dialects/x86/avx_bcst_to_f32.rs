//! 上游 MLIR x86 方言的 `x86.avx.bcst_to_f32.packed`：AVX-NE-CONVERT `vbcstnebf162ps` / `vbcstnesh2ps`：从内存广播一个 bf16 / f16 并转成 f32。

#[allow(unused_imports)]
use mlircontext::{Attribute, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::op(
    "x86.avx.bcst_to_f32.packed",
    format = "$a attr-dict `:` type($a) `->` type($dst)",
    traits(X86IntrinsicOp)
)]
pub struct BcstToPackedF32Op {
    pub a: ValueId,
    pub dst: Type<'static>,
}
