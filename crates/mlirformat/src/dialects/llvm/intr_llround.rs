use super::*;

#[mlir::op(
    "llvm.intr.llround",
    format = "`(` $val `)` attr-dict `:` functional-type($val, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct LlroundOp {
    pub val: ValueId,
    pub res: Type<'static>,
}
