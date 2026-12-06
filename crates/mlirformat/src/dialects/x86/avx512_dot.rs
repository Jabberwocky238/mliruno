//! 上游 MLIR x86 方言的 `x86.avx512.dot`：AVX512-BF16 `vdpbf16ps`：bf16 两个一组点积累加到 f32。

#[allow(unused_imports)]
use mlircontext::{Attribute, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::op(
    "x86.avx512.dot",
    format = "$src `,` $a `,` $b attr-dict `:` type($a) `->` type($src)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, X86IntrinsicOp, AllTypesMatch(src, dst), AllTypesMatch(a, b))
)]
pub struct DotBF16Op {
    pub src: ValueId,
    pub a: ValueId,
    pub b: ValueId,
    pub dst: Type<'static>,
}
