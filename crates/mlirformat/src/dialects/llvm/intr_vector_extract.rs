#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.vector.extract", format = "$srcvec `[` $pos `]` attr-dict `:` type($res) `from` type($srcvec)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("pos" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Vector], results = [K::Vector]))]
pub struct vector_extract<'a> {
    #[slot(srcvec_ty)]
    pub srcvec: ValueId,
    #[attr(int = "i64")]
    pub pos: Attribute<'a>,
    pub srcvec_ty: Type<'a>,
    pub res: Type<'a>,
}
