use super::*;

#[mlir::op(
    "llvm.intr.expect",
    format = "$val `,` $expected attr-dict `:` type($val)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct ExpectOp {
    #[slot(res)]
    pub val: ValueId,
    #[slot(res)]
    pub expected: ValueId,
    pub res: Type<'static>,
}
