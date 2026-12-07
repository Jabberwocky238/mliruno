use super::*;

#[mlir::op(
    "llvm.intr.arithmetic.fence",
    format = "`(` $in `)` attr-dict `:` functional-type($in, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct ArithmeticFenceOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Type<'static>,
}
