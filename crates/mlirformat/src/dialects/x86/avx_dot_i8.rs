//! 上游 MLIR x86 方言的 `x86.avx.dot.i8`：AVX-VNNI-INT8 `vpdpbssd`：i8 四个一组点积累加到 i32。

#[allow(unused_imports)]
use mlircontext::{Attribute, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::op(
    "x86.avx.dot.i8",
    format = "$w `,` $a `,` $b attr-dict `:` type($a) `->` type($w)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, X86IntrinsicOp, AllTypesMatch(w, dst), AllTypesMatch(a, b))
)]
pub struct DotInt8Op {
    pub w: ValueId,
    pub a: ValueId,
    pub b: ValueId,
    pub dst: Type<'static>,
}
