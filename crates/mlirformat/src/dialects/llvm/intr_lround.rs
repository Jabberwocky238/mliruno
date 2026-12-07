use super::*;

#[mlir::op(
    "llvm.intr.lround",
    format = "`(` $val `)` attr-dict `:` functional-type($val, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct LroundOp {
    pub val: ValueId,
    pub res: Type<'static>,
}
