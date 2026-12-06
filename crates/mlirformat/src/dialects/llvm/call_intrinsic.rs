use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.call_intrinsic",
    results(results),
    traits(AttrSizedOperandSegments)
)]
pub struct CallIntrinsicOp {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[slot(op_bundle_operands_ty, groups = "op_bundle_sizes")]
    pub op_bundle_operands: Vec<ValueId>,
    pub intrin: Attribute<'static>,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub op_bundle_sizes: Attribute<'static>,
    pub op_bundle_tags: Option<Attribute<'static>>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub args_ty: Vec<Type<'static>>,
    pub op_bundle_operands_ty: Vec<Type<'static>>,
    pub results: Vec<Type<'static>>,
}
