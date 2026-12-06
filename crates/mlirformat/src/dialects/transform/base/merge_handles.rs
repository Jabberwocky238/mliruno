use super::*;

#[mlir::op(
    "transform.merge_handles",
    format = "(`deduplicate` $deduplicate^)? $handles attr-dict `:` type($result)",
    results(result),
    traits(SameOperandsAndResultType)
)]
pub struct MergeHandlesOp {
    #[slot(handles_ty)]
    pub handles: Vec<ValueId>,
    #[attr]
    pub deduplicate: bool,
    pub handles_ty: Vec<Type<'static>>,
    pub result: Type<'static>,
}
