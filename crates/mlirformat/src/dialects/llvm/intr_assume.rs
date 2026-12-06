use super::*;

#[mlir::op(
    "llvm.intr.assume",
    format = "$cond (custom<OpBundles>($op_bundle_operands, type($op_bundle_operands), $op_bundle_tags)^)? `:` type($cond) attr-dict"
)]
pub struct AssumeOp {
    #[slot(cond_ty)]
    pub cond: ValueId,
    #[slot(op_bundle_operands_ty, groups = "op_bundle_sizes")]
    pub op_bundle_operands: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub op_bundle_sizes: Attribute<'static>,
    pub op_bundle_tags: Option<Attribute<'static>>,
    #[dtype(is = i1)]
    pub cond_ty: Type<'static>,
    pub op_bundle_operands_ty: Vec<Type<'static>>,
}
