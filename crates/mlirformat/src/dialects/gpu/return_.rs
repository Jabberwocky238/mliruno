use super::*;

#[mlir::op(
    "gpu.return",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(Pure, IsTerminator),
    verify(HasParent(Func), GpuReturn(operands))
)]
pub struct ReturnOp {
    pub operands: Vec<ValueId>,
}
