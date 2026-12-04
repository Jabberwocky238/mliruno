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
#[mlir::op(
    "transform.xegpu.set_anchor_layout",
    format = "$target (`index` `=` $index^)? `sg_layout` `=` custom<DynamicIndexList>($sg_layout, $static_sg_layout) `sg_data` `=` custom<DynamicIndexList>($sg_data, $static_sg_data) (`inst_data` `=` custom<DynamicIndexList>($inst_data, $static_inst_data)^)? (`order` `=` $order^)? (`slice_dims` `=` $slice_dims^)? attr-dict `:` qualified(type($target, $sg_layout, $sg_data, $inst_data))"
)]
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

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept xegpu_set_anchor_layout_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["xegpu.dpas"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    transform.xegpu.set_anchor_layout %0 index = 0 sg_layout = [8, 8] sg_data = [32, 32] inst_data = [8, 16] : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["xegpu.dpas"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.xegpu.set_anchor_layout %0 sg_layout = [8, 8] sg_data = [32, 32] inst_data = [8, 16] : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["xegpu.dpas"]}> : (!transform.any_op) -> !transform.any_op
    "transform.xegpu.set_anchor_layout"(%0) <{index = 0 : i64, operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_inst_data = array<i64: 8, 16>, static_sg_data = array<i64: 32, 32>, static_sg_layout = array<i64: 8, 8>}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept xegpu_set_anchor_layout_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["xegpu.load_nd"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %layout0 = transform.param.constant 8 : i64 -> !transform.param<i64>
    transform.xegpu.set_anchor_layout %0 index = 0 sg_layout = [%layout0, 4] sg_data = [32, 32] inst_data = [8, 16] : !transform.any_op, !transform.param<i64>
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["xegpu.load_nd"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.param.constant 8 : i64 -> !transform.param<i64>
    transform.xegpu.set_anchor_layout %0 sg_layout = [%1, 4] sg_data = [32, 32] inst_data = [8, 16] : !transform.any_op, !transform.param<i64>
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["xegpu.load_nd"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.param.constant"() <{value = 8 : i64}> : () -> !transform.param<i64>
    "transform.xegpu.set_anchor_layout"(%0, %1) <{index = 0 : i64, operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_inst_data = array<i64: 8, 16>, static_sg_data = array<i64: 32, 32>, static_sg_layout = array<i64: -9223372036854775808, 4>}> : (!transform.any_op, !transform.param<i64>) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept xegpu_set_anchor_layout_cover_1 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["xegpu.dpas"]}> : (!transform.any_op) -> !transform.any_op
    "transform.xegpu.set_anchor_layout"(%0, %arg0) <{index = 0 : i64, operandSegmentSizes = array<i32: 1, 0, 0, 1>, static_inst_data = array<i64: 8, 16>, static_sg_data = array<i64: 32, 32>, static_sg_layout = array<i64: 8, 8>}> : (!transform.any_op, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["xegpu.dpas"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.xegpu.set_anchor_layout %0 sg_layout = [8, 8] sg_data = [32, 32] inst_data = [8, 16] : !transform.any_op, !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["xegpu.dpas"]}> : (!transform.any_op) -> !transform.any_op
    "transform.xegpu.set_anchor_layout"(%0, %arg0) <{index = 0 : i64, operandSegmentSizes = array<i32: 1, 0, 0, 1>, static_inst_data = array<i64: 8, 16>, static_sg_data = array<i64: 32, 32>, static_sg_layout = array<i64: 8, 8>}> : (!transform.any_op, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept xegpu_set_anchor_layout_cover_2 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["xegpu.dpas"]}> : (!transform.any_op) -> !transform.any_op
    "transform.xegpu.set_anchor_layout"(%0, %arg0) <{index = 0 : i64, operandSegmentSizes = array<i32: 1, 0, 1, 0>, static_inst_data = array<i64: 8, 16>, static_sg_data = array<i64: 32, 32>, static_sg_layout = array<i64: 8, 8>}> : (!transform.any_op, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["xegpu.dpas"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.xegpu.set_anchor_layout %0 sg_layout = [8, 8] sg_data = [32, 32] inst_data = [8, 16] : !transform.any_op, !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["xegpu.dpas"]}> : (!transform.any_op) -> !transform.any_op
    "transform.xegpu.set_anchor_layout"(%0, %arg0) <{index = 0 : i64, operandSegmentSizes = array<i32: 1, 0, 1, 0>, static_inst_data = array<i64: 8, 16>, static_sg_data = array<i64: 32, 32>, static_sg_layout = array<i64: 8, 8>}> : (!transform.any_op, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
