use super::*;

#[mlir::op(
    "scf.condition",
    format = "`(` $condition `)` attr-dict ($args^ `:` type($args))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect)
)]
pub struct ConditionOp {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[dtype(is = i1)]
    pub condition_ty: Type<'static>,
    pub args_ty: Vec<Type<'static>>,
}
