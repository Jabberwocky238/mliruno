use super::*;

use mlircontext::Attr;

#[mlir::op(
    "cf.cond_br",
    format = "$condition (`weights` `(` $branch_weights^ `)`)? `,` $trueDest (`(` $trueDestOperands^ `:` type($trueDestOperands) `)`)? `,` $falseDest (`(` $falseDestOperands^ `:` type($falseDestOperands) `)`)? attr-dict",
    traits(IsTerminator, NoMemoryEffect, I1(condition), DenseI32ArrayAttr(branch_weights), AnyType(true_dest_operands, false_dest_operands)),
    verify(SuccessorOperands(true_dest, true_dest_operands, false_dest, false_dest_operands), BranchWeights(branch_weights))
)]
pub struct CondBr {
    #[dtype(is = i1)]
    pub condition: ValueId,
    #[attr(dense = "i32")]
    pub branch_weights: Option<Attr>,
    #[name = "trueDest"]
    pub true_dest: BlockId,
    #[name = "trueDestOperands"]
    pub true_dest_operands: Vec<ValueId>,
    #[name = "falseDest"]
    pub false_dest: BlockId,
    #[name = "falseDestOperands"]
    pub false_dest_operands: Vec<ValueId>,
}
