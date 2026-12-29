use super::*;

use mlircontext::Attr;

/// Memory barrier operation
#[mlir::op(
    "nvvm.memory.barrier",
    format = "$scope attr-dict",
    traits(AnyAttrOf<(NVVM_MemScopeKindAttr,)>(scope))
)]
pub struct MembarOp {
    #[attr(dialect = "nvvm.mem_scope")]
    pub scope: Attr,
}
