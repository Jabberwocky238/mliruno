use super::*;

#[mlir::op(
    "llvm.br",
    format = "$dest (`(` $destOperands^ `:` type($destOperands) `)`)? attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator)
)]
pub struct BrOp {
    #[slot(dest_operands_ty, name = "destOperands")]
    pub dest_operands: Vec<ValueId>,
    #[attr(dialect = "llvm.loop_annotation")]
    pub loop_annotation: Option<Attribute<'static>>,
    #[successor]
    pub dest: BlockId,
    pub dest_operands_ty: Vec<Type<'static>>,
}
