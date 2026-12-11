use super::*;

/// Get the value in first active lane.
#[mlir::op(
    "rocdl.readfirstlane",
    format = "$src attr-dict `:` type($res)",
    traits(AllTypesMatch(res, src))
)]
pub struct ReadfirstlaneOp {
    pub src: ValueId,
    pub res: Type<'static>,
}
