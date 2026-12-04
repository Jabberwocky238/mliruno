#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (custom C++ syntax).
#[mlir::op("llvm.invoke", results(result), traits(AttrSizedOperandSegments, IsTerminator), ods("var_callee_type" = C::Type(Some(TypeOf::LlvmFunction)), "callee" = C::FlatSymbolRef, "branch_weights" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }, "op_bundle_sizes" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }))]
pub struct InvokeOp<'a> {
    #[slot(callee_operands_ty)]
    pub callee_operands: Vec<ValueId>,
    #[slot(normal_dest_operands_ty, name = "normalDestOperands")]
    pub normal_dest_operands: Vec<ValueId>,
    #[slot(unwind_dest_operands_ty, name = "unwindDestOperands")]
    pub unwind_dest_operands: Vec<ValueId>,
    #[slot(op_bundle_operands_ty, groups = "op_bundle_sizes")]
    pub op_bundle_operands: Vec<ValueId>,
    pub var_callee_type: Option<Attribute<'a>>,
    pub callee: Option<Attribute<'a>>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    #[attr(dense = "i32")]
    pub branch_weights: Option<Attribute<'a>>,
    #[attr(name = "CConv", dialect = "llvm.cconv", default = "<ccc>")]
    pub c_conv: Option<Attribute<'a>>,
    #[attr(dense = "i32")]
    pub op_bundle_sizes: Attribute<'a>,
    pub op_bundle_tags: Option<Attribute<'a>>,
    #[successor(name = "normalDest")]
    pub normal_dest: BlockId,
    #[successor(name = "unwindDest")]
    pub unwind_dest: BlockId,
    pub callee_operands_ty: Vec<Type<'a>>,
    pub normal_dest_operands_ty: Vec<Type<'a>>,
    pub unwind_dest_operands_ty: Vec<Type<'a>>,
    pub op_bundle_operands_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}
