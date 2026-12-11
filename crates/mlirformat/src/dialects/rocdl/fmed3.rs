use super::*;

/// Median of three float/half values
#[mlir::op(
    "rocdl.fmed3",
    format = "$src0 `,` $src1 `,` $src2 attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(res, src0, src1, src2))
)]
pub struct FMed3Op {
    pub src0: ValueId,
    pub src1: ValueId,
    pub src2: ValueId,
    pub res: Type<'static>,
}
