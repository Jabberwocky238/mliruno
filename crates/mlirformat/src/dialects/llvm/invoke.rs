use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.invoke",
    results(result),
    traits(AttrSizedOperandSegments, IsTerminator)
)]
pub struct InvokeOp {
    #[slot(callee_operands_ty)]
    pub callee_operands: Vec<ValueId>,
    #[slot(normal_dest_operands_ty, name = "normalDestOperands")]
    pub normal_dest_operands: Vec<ValueId>,
    #[slot(unwind_dest_operands_ty, name = "unwindDestOperands")]
    pub unwind_dest_operands: Vec<ValueId>,
    #[slot(op_bundle_operands_ty, groups = "op_bundle_sizes")]
    pub op_bundle_operands: Vec<ValueId>,
    pub var_callee_type: Option<Attribute<'static>>,
    pub callee: Option<Attribute<'static>>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub branch_weights: Option<Attribute<'static>>,
    #[attr(name = "CConv", dialect = "llvm.cconv", default = "<ccc>")]
    pub c_conv: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub op_bundle_sizes: Attribute<'static>,
    pub op_bundle_tags: Option<Attribute<'static>>,
    #[successor(name = "normalDest")]
    pub normal_dest: BlockId,
    #[successor(name = "unwindDest")]
    pub unwind_dest: BlockId,
    pub callee_operands_ty: Vec<Type<'static>>,
    pub normal_dest_operands_ty: Vec<Type<'static>>,
    pub unwind_dest_operands_ty: Vec<Type<'static>>,
    pub op_bundle_operands_ty: Vec<Type<'static>>,
    pub result: Vec<Type<'static>>,
}
