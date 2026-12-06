use super::*;

#[mlir::op(
    "llvm.intr.lrint",
    format = "`(` $val `)` attr-dict `:` functional-type($val, $res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct LrintOp {
    #[slot(val_ty)]
    pub val: ValueId,
    pub val_ty: Type<'static>,
    pub res: Type<'static>,
}
