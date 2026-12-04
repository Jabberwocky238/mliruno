#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.call_intrinsic`: Call to an LLVM intrinsic function.
///
/// Call the specified llvm intrinsic. If the intrinsic is overloaded, use
/// the MLIR function type of this op to determine which intrinsic to call.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("llvm.call_intrinsic", results(results), traits(AttrSizedOperandSegments), ods("intrin" = C::Str, "fastmathFlags" = C::Dialect("llvm.fastmath"), "op_bundle_sizes" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }))]
pub struct CallIntrinsicOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[slot(op_bundle_operands_ty, groups = "op_bundle_sizes")]
    pub op_bundle_operands: Vec<ValueId>,
    pub intrin: Attribute<'a>,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    #[attr(dense = "i32")]
    pub op_bundle_sizes: Attribute<'a>,
    pub op_bundle_tags: Option<Attribute<'a>>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub args_ty: Vec<Type<'a>>,
    pub op_bundle_operands_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}
