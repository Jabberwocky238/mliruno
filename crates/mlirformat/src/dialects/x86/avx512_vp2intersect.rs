//! 上游 MLIR x86 方言的 `x86.avx512.vp2intersect`：AVX512-VP2INTERSECT `vp2intersectd` / `vp2intersectq`：两组掩码，标出在对方里出现过的元素。

#[allow(unused_imports)]
use mlircontext::{Attribute, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::op(
    "x86.avx512.vp2intersect",
    format = "$a `,` $b attr-dict `:` type($a)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, X86IntrinsicOp, AllTypesMatch(a, b))
)]
pub struct Vp2IntersectOp {
    pub a: ValueId,
    pub b: ValueId,
    #[dtype(i1 = a)]
    pub k1: Type<'static>,
    #[dtype(i1 = a)]
    pub k2: Type<'static>,
}
