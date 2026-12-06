//! 上游 MLIR x86 方言的 `x86.avx10.dot.i8`：AVX10.2 `vpdpbssd`（512 位）。

#[allow(unused_imports)]
use mlircontext::{Attribute, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::op(
    "x86.avx10.dot.i8",
    format = "$w `,` $a `,` $b attr-dict `:` type($a) `->` type($w)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, X86IntrinsicOp, AllTypesMatch(w, dst), AllTypesMatch(a, b))
)]
pub struct AVX10DotInt8Op {
    pub w: ValueId,
    pub a: ValueId,
    pub b: ValueId,
    pub dst: Type<'static>,
}
