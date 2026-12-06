use super::*;

#[mlir::op(
    "transform.match.structured.yield",
    format = "$handles attr-dict (`:` type($handles)^)?",
    traits(IsTerminator)
)]
pub struct MatchStructuredYieldOp {
    #[slot(handles_ty)]
    pub handles: Vec<ValueId>,
    pub handles_ty: Vec<Type<'static>>,
}
