use super::*;

#[mlir::op(
    "llvm.intr.experimental.noalias.scope.decl",
    format = "$scope attr-dict",
    traits(NoMemoryEffect)
)]
pub struct NoAliasScopeDeclOp {
    pub scope: AliasScope,
}
