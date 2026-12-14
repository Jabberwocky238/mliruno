use super::*;

/// Get the value in the specific lane.
#[mlir::op(
    "rocdl.readlane",
    format = "$src0 `,` $src1 attr-dict `:` `(` type($src0) `,` type($src1) `)` `->` type($res)",
    traits(AllTypesMatch(res, src0), LLVM_Type(src0, res), I32(src1))
)]
pub struct ReadlaneOp {
    pub src0: ValueId,
    pub src1: ValueId,
    pub res: Type<'static>,
}
