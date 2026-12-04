#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.or", format = "(`disjoint` $isDisjoint^)? $lhs `,` $rhs attr-dict `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects(), ods("isDisjoint" = C::Unit))]
pub struct OrOp<'a> {
    #[slot(res)]
    pub lhs: ValueId,
    #[slot(res)]
    pub rhs: ValueId,
    #[attr(name = "isDisjoint")]
    pub is_disjoint: bool,
    pub res: Type<'a>,
}
