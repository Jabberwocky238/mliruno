use super::*;

/// Memory barrier operation
#[mlir::op(
    "nvvm.memory.barrier",
    format = "$scope attr-dict"
)]
pub struct MembarOp {
    #[attr(dialect = "nvvm.mem_scope")]
    pub scope: Attribute<'static>,
}
