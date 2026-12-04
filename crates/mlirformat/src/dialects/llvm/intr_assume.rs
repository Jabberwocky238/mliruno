#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.assume", format = "$cond ( custom<OpBundles>($op_bundle_operands, type($op_bundle_operands), $op_bundle_tags)^)? `:` type($cond) attr-dict", ods("op_bundle_sizes" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }))]
pub struct AssumeOp<'a> {
    #[slot(cond_ty)]
    pub cond: ValueId,
    #[slot(op_bundle_operands_ty, groups = "op_bundle_sizes")]
    pub op_bundle_operands: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub op_bundle_sizes: Attribute<'a>,
    pub op_bundle_tags: Option<Attribute<'a>>,
    #[dtype(is = i1)]
    pub cond_ty: Type<'a>,
    pub op_bundle_operands_ty: Vec<Type<'a>>,
}
