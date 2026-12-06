use super::*;

#[mlir::op(
    "cf.cond_br",
    format = "$condition (`weights` `(` $branch_weights^ `)`)? `,` $trueDest (`(` $trueDestOperands^ `:` type($trueDestOperands) `)`)? `,` $falseDest (`(` $falseDestOperands^ `:` type($falseDestOperands) `)`)? attr-dict",
    traits(IsTerminator)
)]
pub struct CondBr {
    #[dtype(is = i1)]
    pub condition: ValueId,
    #[attr(dense = "i32")]
    pub branch_weights: Option<Attribute<'static>>,
    #[name = "trueDest"]
    #[successor]
    pub true_dest: BlockId,
    #[name = "trueDestOperands"]
    pub true_dest_operands: Vec<ValueId>,
    #[name = "falseDest"]
    #[successor]
    pub false_dest: BlockId,
    #[name = "falseDestOperands"]
    pub false_dest_operands: Vec<ValueId>,
}
