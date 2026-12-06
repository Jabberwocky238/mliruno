use super::*;

#[mlir::op(
    "llvm.cond_br",
    format = "$condition (`weights` `(` $branch_weights^ `)`)? `,` $trueDest (`(` $trueDestOperands^ `:` type($trueDestOperands) `)`)? `,` $falseDest (`(` $falseDestOperands^ `:` type($falseDestOperands) `)`)? attr-dict",
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, IsTerminator)
)]
pub struct CondBrOp {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(true_dest_operands_ty, name = "trueDestOperands")]
    pub true_dest_operands: Vec<ValueId>,
    #[slot(false_dest_operands_ty, name = "falseDestOperands")]
    pub false_dest_operands: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub branch_weights: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.loop_annotation")]
    pub loop_annotation: Option<Attribute<'static>>,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    #[dtype(is = i1)]
    pub condition_ty: Type<'static>,
    pub true_dest_operands_ty: Vec<Type<'static>>,
    pub false_dest_operands_ty: Vec<Type<'static>>,
}
