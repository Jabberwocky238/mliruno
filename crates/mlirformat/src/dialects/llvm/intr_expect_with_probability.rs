use super::*;

#[mlir::op(
    "llvm.intr.expect.with.probability",
    format = "$val `,` $expected `,` $prob attr-dict `:` type($val)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ExpectWithProbabilityOp {
    #[slot(res)]
    pub val: ValueId,
    #[slot(res)]
    pub expected: ValueId,
    #[attr(int = "f64")]
    pub prob: Attribute<'static>,
    pub res: Type<'static>,
}
