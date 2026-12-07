use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.call_intrinsic",
    generic_only,
    traits(AttrSizedOperandSegments)
)]
pub struct CallIntrinsicOp {
    pub args: Vec<ValueId>,
    pub op_bundle_operands: Vec<ValueId>,
    pub intrin: Attribute<'static>,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub op_bundle_sizes: Attribute<'static>,
    pub op_bundle_tags: Option<Attribute<'static>>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub results: Vec<Type<'static>>,
}
