use super::*;

#[mlir::op(
    "llvm.intr.llrint",
    format = "`(` $val `)` attr-dict `:` functional-type($val, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct LlrintOp {
    pub val: ValueId,
    pub res: Type<'static>,
}
