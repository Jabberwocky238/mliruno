use super::*;

#[mlir::op(
    "scf.condition",
    format = "`(` $condition `)` attr-dict ($args^ `:` type($args))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect)
)]
pub struct ConditionOp {
    #[dtype(is = i1)]
    pub condition: ValueId,
    pub args: Vec<ValueId>,
}
