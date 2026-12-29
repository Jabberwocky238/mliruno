use crate::dialects::arith::FastMathFlags;
use super::*;

#[mlir::op(
    "vector.reduction",
    format = "$kind `,` $vector (`,` $acc^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($vector) `into` type($dest)",
    traits(Pure, AllTypesMatch(acc, dest), Reduction(vector, kind, dest))
)]
pub struct ReductionOp {
    pub vector: ValueId,
    pub acc: Vec<ValueId>,
    pub kind: CombiningKind,
    #[attr(default = "none")]
    pub fastmath: Option<FastMathFlags>,
    pub dest: Ty,
}
