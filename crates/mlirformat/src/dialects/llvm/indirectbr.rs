use super::*;

#[mlir::op(
    "llvm.indirectbr",
    format = "$addr `:` type($addr) `,` custom<IndirectBrOpSucessors>(ref(type($addr)), $successors, $succOperands, type($succOperands)) attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator)
)]
pub struct IndirectBrOp {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(succ_operands_ty, name = "succOperands", groups = "indbr_operand_segments")]
    pub succ_operands: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub indbr_operand_segments: Attribute<'static>,
    #[successor]
    pub successors: Vec<BlockId>,
    pub addr_ty: Type<'static>,
    pub succ_operands_ty: Vec<Type<'static>>,
}
