use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.invoke", generic_only,
    traits(AttrSizedOperandSegments, IsTerminator)
)]
pub struct InvokeOp {
    pub callee_operands: Vec<ValueId>,
    #[name = "normalDestOperands"]
    pub normal_dest_operands: Vec<ValueId>,
    #[name = "unwindDestOperands"]
    pub unwind_dest_operands: Vec<ValueId>,
    pub op_bundle_operands: Vec<ValueId>,
    pub var_callee_type: Option<Attribute<'static>>,
    pub callee: Option<Attribute<'static>>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub branch_weights: Option<Attribute<'static>>,
    #[name = "CConv"]
    #[attr(dialect = "llvm.cconv", default = "<ccc>")]
    pub c_conv: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub op_bundle_sizes: Attribute<'static>,
    pub op_bundle_tags: Option<Attribute<'static>>,
    #[name = "normalDest"]
    #[successor]
    pub normal_dest: BlockId,
    #[name = "unwindDest"]
    #[successor]
    pub unwind_dest: BlockId,
    pub result: Vec<Type<'static>>,
}
