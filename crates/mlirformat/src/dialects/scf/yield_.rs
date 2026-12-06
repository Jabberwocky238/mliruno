use super::*;

#[mlir::op(
    "scf.yield",
    format = "attr-dict ($results^ `:` type($results))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike)
)]
pub struct YieldOp {
    #[slot(results_ty)]
    pub results: Vec<ValueId>,
    pub results_ty: Vec<Type<'static>>,
}
