use super::*;

#[mlir::op(
    "llvm.intr.experimental.noalias.scope.decl",
    format = "$scope attr-dict",
    traits(NoMemoryEffect, NoAliasScopeDecl(scope))
)]
pub struct NoAliasScopeDeclOp {
    #[attr(dialect = "llvm.alias_scope")]
    pub scope: Attribute<'static>,
}
