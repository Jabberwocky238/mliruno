use super::*;

#[mlir::op(
    "memref.alloca_scope.return",
    format = "attr-dict ($results^ `:` type($results))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, ReturnLike)
)]
pub struct AllocaScopeReturnOp {
    #[slot(results_ty)]
    pub results: Vec<ValueId>,
    pub results_ty: Vec<Type<'static>>,
}
