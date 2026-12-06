use super::*;

#[mlir::op(
    "llvm.intr.ucmp",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameTypeOperands)
)]
pub struct UCmpOp {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(a_ty)]
    pub b: ValueId,
    pub a_ty: Type<'static>,
    pub res: Type<'static>,
}
