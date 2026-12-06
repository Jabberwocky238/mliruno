//! 上游 MLIR x86 方言的 `x86.avx.rsqrt`：AVX `vrsqrtps`：8 × f32 的倒数平方根近似。

#[allow(unused_imports)]
use mlircontext::{Attribute, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::op(
    "x86.avx.rsqrt",
    format = "$a attr-dict `:` type($a)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType, X86IntrinsicOp)
)]
pub struct RsqrtOp {
    pub a: ValueId,
    pub b: Type<'static>,
}
