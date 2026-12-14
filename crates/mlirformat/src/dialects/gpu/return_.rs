use super::*;

#[mlir::op(
    "gpu.return",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, HasParent(Func), GpuReturn(operands))
)]
pub struct ReturnOp {
    pub operands: Vec<ValueId>,
}
