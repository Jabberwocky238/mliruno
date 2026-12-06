use super::*;

#[mlir::op(
    "llvm.intr.llround",
    format = "`(` $val `)` attr-dict `:` functional-type($val, $res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct LlroundOp {
    #[slot(val_ty)]
    pub val: ValueId,
    pub val_ty: Type<'static>,
    pub res: Type<'static>,
}
