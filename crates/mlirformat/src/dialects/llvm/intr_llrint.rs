use super::*;

#[mlir::op(
    "llvm.intr.llrint",
    format = "`(` $val `)` attr-dict `:` functional-type($val, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct LlrintOp {
    pub val: ValueId,
    pub res: Type<'static>,
}
