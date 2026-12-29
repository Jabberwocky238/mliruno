use super::*;

#[mlir::op(
    "memref.alloca_scope.return",
    format = "attr-dict ($results^ `:` type($results))?",
    traits(Pure, IsTerminator, ReturnLike, AnyType(results)),
    verify(HasParent(AllocaScopeOp))
)]
pub struct AllocaScopeReturnOp {
    pub results: Vec<ValueId>,
}
