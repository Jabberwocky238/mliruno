use super::*;

#[mlir::op(
    "llvm.or",
    format = "(`disjoint` $isDisjoint^)? $lhs `,` $rhs attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct OrOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "isDisjoint"]
    #[attr]
    pub is_disjoint: bool,
    pub res: Type<'static>,
}
