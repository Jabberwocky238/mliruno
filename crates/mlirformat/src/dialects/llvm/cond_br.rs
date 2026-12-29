use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.cond_br",
    format = "$condition (`weights` `(` $branch_weights^ `)`)? `,` $trueDest (`(` $trueDestOperands^ `:` type($trueDestOperands) `)`)? `,` $falseDest (`(` $falseDestOperands^ `:` type($falseDestOperands) `)`)? attr-dict",
    traits(Pure, IsTerminator, DenseI32ArrayAttr(branch_weights))
)]
pub struct CondBrOp {
    #[dtype(is = i1)]
    pub condition: ValueId,
    #[name = "trueDestOperands"]
    pub true_dest_operands: Vec<ValueId>,
    #[name = "falseDestOperands"]
    pub false_dest_operands: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub branch_weights: Option<Attr>,
    #[attr(dialect = "llvm.loop_annotation")]
    pub loop_annotation: Option<Attr>,
    #[name = "trueDest"]
    pub true_dest: BlockId,
    #[name = "falseDest"]
    pub false_dest: BlockId,
}
