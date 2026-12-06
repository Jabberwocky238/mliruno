use super::*;

#[mlir::op(
    "llvm.intr.experimental.noalias.scope.decl",
    format = "$scope attr-dict"
)]
pub struct NoAliasScopeDeclOp {
    #[attr(dialect = "llvm.alias_scope")]
    pub scope: Attribute<'static>,
}
