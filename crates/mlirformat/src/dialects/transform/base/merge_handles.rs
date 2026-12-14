use super::*;

#[mlir::op(
    "transform.merge_handles",
    format = "(`deduplicate` $deduplicate^)? $handles attr-dict `:` type($result)",
    traits(TransformOpInterface, SameOperandsAndResultType)
)]
pub struct MergeHandlesOp {
    pub handles: Vec<ValueId>,
    pub deduplicate: bool,
    pub result: Type<'static>,
}
