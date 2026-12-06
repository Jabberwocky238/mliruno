use super::*;

#[mlir::op(
    "cf.cond_br",
    format = "$condition (`weights` `(` $branch_weights^ `)`)? `,` $trueDest (`(` $trueDestOperands^ `:` type($trueDestOperands) `)`)? `,` $falseDest (`(` $falseDestOperands^ `:` type($falseDestOperands) `)`)? attr-dict",
    traits(IsTerminator)
)]
pub struct CondBr {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[attr(dense = "i32")]
    pub branch_weights: Option<Attribute<'static>>,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[slot(true_types, name = "trueDestOperands")]
    pub true_dest_operands: Vec<ValueId>,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    #[slot(false_types, name = "falseDestOperands")]
    pub false_dest_operands: Vec<ValueId>,
    #[dtype(is = i1)]
    pub condition_ty: Type<'static>,
    pub true_types: Vec<Type<'static>>,
    pub false_types: Vec<Type<'static>>,
}
