use super::*;

#[mlir::op(
    "gpu.return",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect)
)]
pub struct ReturnOp {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'static>>,
}
