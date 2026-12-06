//! 上游 MLIR x86 方言的 `x86.avx.intr.dot`：AVX `vdpps`：8 × f32 两两 128 位一组的点积。

#[allow(unused_imports)]
use mlircontext::{Attribute, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::op(
    "x86.avx.intr.dot",
    format = "$a `,` $b attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType, X86IntrinsicOp)
)]
pub struct DotOp {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Type<'static>,
}
