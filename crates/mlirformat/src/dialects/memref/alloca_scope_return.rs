use super::*;

#[mlir::op(
    "memref.alloca_scope.return",
    format = "attr-dict ($results^ `:` type($results))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike)
)]
pub struct AllocaScopeReturnOp {
    pub results: Vec<ValueId>,
}
