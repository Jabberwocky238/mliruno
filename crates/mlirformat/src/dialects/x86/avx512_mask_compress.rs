//! 上游 MLIR x86 方言的 `x86.avx512.mask.compress`：AVX-512 `vcompressps` / `vpcompressd` …：按掩码把选中的元素连续放到前面。

#[allow(unused_imports)]
use mlircontext::{Attribute, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::op(
    "x86.avx512.mask.compress",
    format = "$k `,` $a (`,` $src^)? attr-dict `:` type($dst) (`,` type($src)^)?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, X86IntrinsicOp, AllTypesMatch(a, dst))
)]
pub struct MaskCompressOp {
    #[dtype(i1 = dst)]
    pub k: ValueId,
    pub a: ValueId,
    pub src: Vec<ValueId>,
    pub constant_src: Option<Attribute<'static>>,
    pub dst: Type<'static>,
}
