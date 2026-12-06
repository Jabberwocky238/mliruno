use super::*;

#[mlir::op(
    "llvm.intr.assume", generic_only,
)]
pub struct AssumeOp {
    #[slot(cond_ty)]
    pub cond: ValueId,
    #[slot(op_bundle_operands_ty)]
    pub op_bundle_operands: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub op_bundle_sizes: Attribute<'static>,
    pub op_bundle_tags: Option<Attribute<'static>>,
    #[dtype(is = i1)]
    pub cond_ty: Type<'static>,
    pub op_bundle_operands_ty: Vec<Type<'static>>,
}
