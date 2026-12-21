use super::*;

#[mlir::op(
    "llvm.intr.abs",
    generic_only,
    traits(Pure, LLVM_ScalarOrVectorOf<AnySignlessInteger>(in_), LLVM_Type(res), I1Attr(is_int_min_poison))
)]
pub struct AbsOp {
    #[name = "in"]
    pub in_: ValueId,
    #[attr(int = "i1")]
    pub is_int_min_poison: Attribute<'static>,
    pub res: Ty,
}
