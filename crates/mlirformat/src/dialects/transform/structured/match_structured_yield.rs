use super::*;

#[mlir::op(
    "transform.match.structured.yield",
    format = "$handles attr-dict (`:` type($handles)^)?",
    traits(IsTerminator)
)]
pub struct MatchStructuredYieldOp {
    pub handles: Vec<ValueId>,
}
