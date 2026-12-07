use super::*;

#[mlir::op(
    "llvm.intr.expect.with.probability",
    format = "$val `,` $expected `,` $prob attr-dict `:` type($val)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, AllTypesMatch(val, expected, res), NoMemoryEffect)
)]
pub struct ExpectWithProbabilityOp {
    pub val: ValueId,
    pub expected: ValueId,
    #[attr(int = "f64")]
    pub prob: Attribute<'static>,
    pub res: Type<'static>,
}
