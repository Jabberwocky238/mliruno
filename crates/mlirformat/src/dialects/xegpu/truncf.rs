use super::*;

/// It performs floating point truncation from higher precision to lower precision.
#[mlir::op(
    "xegpu.truncf",
    format = "$source attr-dict `:` type(operands) `->` type(results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllRanksMatch(source, result), AllShapesMatch(source, result), Truncf(source, result))
)]
pub struct TruncfOp {
    pub source: ValueId,
    pub result: Type<'static>,
}
