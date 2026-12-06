use super::*;

#[mlir::op(
    "llvm.cond_br",
    format = "$condition (`weights` `(` $branch_weights^ `)`)? `,` $trueDest (`(` $trueDestOperands^ `:` type($trueDestOperands) `)`)? `,` $falseDest (`(` $falseDestOperands^ `:` type($falseDestOperands) `)`)? attr-dict",
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, IsTerminator)
)]
pub struct CondBrOp {
    #[dtype(is = i1)]
    pub condition: ValueId,
    #[name = "trueDestOperands"]
    pub true_dest_operands: Vec<ValueId>,
    #[name = "falseDestOperands"]
    pub false_dest_operands: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub branch_weights: Option<Attribute<'static>>,
    #[attr(dialect = "llvm.loop_annotation")]
    pub loop_annotation: Option<Attribute<'static>>,
    #[name = "trueDest"]
    #[successor]
    pub true_dest: BlockId,
    #[name = "falseDest"]
    #[successor]
    pub false_dest: BlockId,
}
