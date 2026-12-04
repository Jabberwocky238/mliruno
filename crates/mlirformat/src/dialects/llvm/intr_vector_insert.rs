#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.vector.insert", format = "$srcvec `,` $dstvec `[` $pos `]` attr-dict `:` type($srcvec) `into` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct vector_insert<'a> {
    #[slot(res)]
    pub dstvec: ValueId,
    #[slot(srcvec_ty)]
    pub srcvec: ValueId,
    #[attr(int = "i64")]
    pub pos: Attribute<'a>,
    pub srcvec_ty: Type<'a>,
    pub res: Type<'a>,
}
