use super::*;

#[mlir::op(
    "llvm.br",
    format = "$dest (`(` $destOperands^ `:` type($destOperands) `)`)? attr-dict",
    traits(Pure, IsTerminator, LLVM_Type(dest_operands))
)]
pub struct BrOp {
    #[name = "destOperands"]
    pub dest_operands: Vec<ValueId>,
    pub loop_annotation: Option<LoopAnnotation>,
    pub dest: BlockId,
}
