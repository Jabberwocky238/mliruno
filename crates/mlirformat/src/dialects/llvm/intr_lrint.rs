use super::*;

#[mlir::op(
    "llvm.intr.lrint",
    format = "`(` $val `)` attr-dict `:` functional-type($val, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct LrintOp {
    pub val: ValueId,
    pub res: Type<'static>,
}
