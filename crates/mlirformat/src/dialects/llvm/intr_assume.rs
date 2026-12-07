use super::*;

#[mlir::op(
    "llvm.intr.assume",
    generic_only
)]
pub struct AssumeOp {
    #[dtype(is = i1)]
    pub cond: ValueId,
    pub op_bundle_operands: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub op_bundle_sizes: Attribute<'static>,
    pub op_bundle_tags: Option<Attribute<'static>>,
}
