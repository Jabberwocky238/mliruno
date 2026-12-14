use super::*;

#[mlir::op(
    "transform.match.structured.yield",
    format = "$handles attr-dict (`:` type($handles)^)?",
    traits(IsTerminator, AnyTypeOf<Transform_AnyHandleOrParam>(handles))
)]
pub struct MatchStructuredYieldOp {
    pub handles: Vec<ValueId>,
}
