#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.xegpu.set_anchor_layout`: Set anchor layout of an op.
///
/// Sets the `xegpu.layout` anchor layout for XeGPU ops that support it. The
/// target operand value can be set by the `index` argument (currently only
/// applicable to a DPAS op). The layout is defined by the `sg_layout`,
/// `sg_data` and optional `inst_data` and `order` attributes. If `slice_dims`
/// is provided, the `xegpu.layout` attribute is wrapped in an
/// `xegpu.slice<..., dims=slice_dims>` attribute. Emits a silenceable failure
/// if the target op does not support anchor layouts.
#[mlir::op("transform.xegpu.set_anchor_layout", format = "$target (`index` `=` $index^)? `sg_layout` `=` custom<DynamicIndexList>($sg_layout, $static_sg_layout) `sg_data` `=` custom<DynamicIndexList>($sg_data, $static_sg_data) (`inst_data` `=` custom<DynamicIndexList>($inst_data, $static_inst_data)^)? (`order` `=` $order^)? (`slice_dims` `=` $slice_dims^)? attr-dict `:` qualified(type($target, $sg_layout, $sg_data, $inst_data))")]
pub struct SetAnchorLayoutOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(sg_layout_ty)]
    pub sg_layout: Vec<ValueId>,
    #[slot(sg_data_ty)]
    pub sg_data: Vec<ValueId>,
    #[slot(inst_data_ty)]
    pub inst_data: Vec<ValueId>,
    #[attr(int = "i64", default = "0", optional)]
    pub index: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub static_sg_layout: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub static_sg_data: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub static_inst_data: Option<Attribute<'a>>,
    #[attr(dense = "i32", default = "{}", optional)]
    pub order: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub slice_dims: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub sg_layout_ty: Vec<Type<'a>>,
    pub sg_data_ty: Vec<Type<'a>>,
    pub inst_data_ty: Vec<Type<'a>>,
}
