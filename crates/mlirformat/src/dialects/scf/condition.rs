use super::*;

#[mlir::op(
    "scf.condition",
    format = "`(` $condition `)` attr-dict ($args^ `:` type($args))?",
    traits(Pure, IsTerminator, I1(condition)),
    verify(HasParent(While))
)]
pub struct ConditionOp {
    #[dtype(is = i1)]
    pub condition: ValueId,
    pub args: Vec<ValueId>,
}
