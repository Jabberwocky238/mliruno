#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.xegpu.convert_layout`: Convert xegpu.layout attribute for a value.
///
/// Adds an `xegpu.convert_layout` op to convert the `xegpu.layout` attribute
/// of a value before its first use. The input and target layouts are defined
/// by the `*sg_layout`, `*sg_data` and optional `*inst_data` and `*order`
/// attributes. Returns a handle to the emitted `xegpu.convert_layout` op.
#[mlir::op(
    "transform.xegpu.convert_layout",
    format = "$target `input_sg_layout` `=` custom<DynamicIndexList>($input_sg_layout, $static_input_sg_layout) `input_sg_data` `=` custom<DynamicIndexList>($input_sg_data, $static_input_sg_data) (`input_inst_data` `=` custom<DynamicIndexList>($input_inst_data, $static_input_inst_data)^)? (`input_order` `=` $input_order^)? `target_sg_layout` `=` custom<DynamicIndexList>($target_sg_layout, $static_target_sg_layout) `target_sg_data` `=` custom<DynamicIndexList>($target_sg_data, $static_target_sg_data) (`target_inst_data` `=` custom<DynamicIndexList>($target_inst_data, $static_target_inst_data)^)? (`target_order` `=` $target_order^)? attr-dict `:` functional-type($target $input_sg_layout $input_sg_data $input_inst_data $target_sg_layout $target_sg_data $target_inst_data, $newConvertOp)",
    results(new_convert_op)
)]
pub struct ConvertLayoutOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(input_sg_layout_ty)]
    pub input_sg_layout: Vec<ValueId>,
    #[slot(input_sg_data_ty)]
    pub input_sg_data: Vec<ValueId>,
    #[slot(input_inst_data_ty)]
    pub input_inst_data: Vec<ValueId>,
    #[slot(target_sg_layout_ty)]
    pub target_sg_layout: Vec<ValueId>,
    #[slot(target_sg_data_ty)]
    pub target_sg_data: Vec<ValueId>,
    #[slot(target_inst_data_ty)]
    pub target_inst_data: Vec<ValueId>,
    #[attr(dense = "i32", default = "{}", optional)]
    pub input_order: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub static_input_sg_layout: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub static_input_sg_data: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub static_input_inst_data: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub static_target_sg_layout: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub static_target_sg_data: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub static_target_inst_data: Option<Attribute<'a>>,
    #[attr(dense = "i32", default = "{}", optional)]
    pub target_order: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub input_sg_layout_ty: Vec<Type<'a>>,
    pub input_sg_data_ty: Vec<Type<'a>>,
    pub input_inst_data_ty: Vec<Type<'a>>,
    pub target_sg_layout_ty: Vec<Type<'a>>,
    pub target_sg_data_ty: Vec<Type<'a>>,
    pub target_inst_data_ty: Vec<Type<'a>>,
    #[dtype(name = "newConvertOp")]
    pub new_convert_op: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept xegpu_convert_layout_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["xegpu.dpas"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_operand %0[0] : (!transform.any_op) -> !transform.any_value
    transform.xegpu.convert_layout %1
      input_sg_layout = [8, 4] input_sg_data = [32, 32] input_inst_data = [32, 16] input_order = [1, 0]
      target_sg_layout = [8, 4] target_sg_data = [32, 32] target_inst_data = [8, 16] target_order = [1, 0]
      : (!transform.any_value) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["xegpu.dpas"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_operand %0[0] : (!transform.any_op) -> !transform.any_value
    %2 = transform.xegpu.convert_layout %1 input_sg_layout = [8, 4] input_sg_data = [32, 32] input_inst_data = [32, 16] input_order = [1, 0] target_sg_layout = [8, 4] target_sg_data = [32, 32] target_inst_data = [8, 16] target_order = [1, 0] : (!transform.any_value) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["xegpu.dpas"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_operand"(%0) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
    %2 = "transform.xegpu.convert_layout"(%1) <{input_order = array<i32: 1, 0>, operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 0, 0>, static_input_inst_data = array<i64: 32, 16>, static_input_sg_data = array<i64: 32, 32>, static_input_sg_layout = array<i64: 8, 4>, static_target_inst_data = array<i64: 8, 16>, static_target_sg_data = array<i64: 32, 32>, static_target_sg_layout = array<i64: 8, 4>, target_order = array<i32: 1, 0>}> : (!transform.any_value) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept xegpu_convert_layout_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["xegpu.dpas"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_operand %0[0] : (!transform.any_op) -> !transform.any_value
    %layout0 = transform.param.constant 8 : i64 -> !transform.param<i64>
    transform.xegpu.convert_layout %1
      input_sg_layout = [%layout0, 4] input_sg_data = [32, 32] input_inst_data = [32, 16]
      target_sg_layout = [%layout0, 4] target_sg_data = [32, 32] target_inst_data = [8, 16]
      : (!transform.any_value, !transform.param<i64>, !transform.param<i64>) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["xegpu.dpas"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_operand %0[0] : (!transform.any_op) -> !transform.any_value
    %2 = transform.param.constant 8 : i64 -> !transform.param<i64>
    %3 = transform.xegpu.convert_layout %1 input_sg_layout = [%2, 4] input_sg_data = [32, 32] input_inst_data = [32, 16] target_sg_layout = [%2, 4] target_sg_data = [32, 32] target_inst_data = [8, 16] : (!transform.any_value, !transform.param<i64>, !transform.param<i64>) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["xegpu.dpas"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_operand"(%0) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
    %2 = "transform.param.constant"() <{value = 8 : i64}> : () -> !transform.param<i64>
    %3 = "transform.xegpu.convert_layout"(%1, %2, %2) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 1, 0, 0>, static_input_inst_data = array<i64: 32, 16>, static_input_sg_data = array<i64: 32, 32>, static_input_sg_layout = array<i64: -9223372036854775808, 4>, static_target_inst_data = array<i64: 8, 16>, static_target_sg_data = array<i64: 32, 32>, static_target_sg_layout = array<i64: -9223372036854775808, 4>}> : (!transform.any_value, !transform.param<i64>, !transform.param<i64>) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept xegpu_convert_layout_cover_1 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["xegpu.dpas"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_operand"(%0) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
    %2 = "transform.xegpu.convert_layout"(%1, %arg0) <{input_order = array<i32: 1, 0>, operandSegmentSizes = array<i32: 1, 0, 0, 1, 0, 0, 0>, static_input_inst_data = array<i64: 32, 16>, static_input_sg_data = array<i64: 32, 32>, static_input_sg_layout = array<i64: 8, 4>, static_target_inst_data = array<i64: 8, 16>, static_target_sg_data = array<i64: 32, 32>, static_target_sg_layout = array<i64: 8, 4>, target_order = array<i32: 1, 0>}> : (!transform.any_value, !transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["xegpu.dpas"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_operand %0[0] : (!transform.any_op) -> !transform.any_value
    %2 = transform.xegpu.convert_layout %1 input_sg_layout = [8, 4] input_sg_data = [32, 32] input_inst_data = [32, 16] input_order = [1, 0] target_sg_layout = [8, 4] target_sg_data = [32, 32] target_inst_data = [8, 16] target_order = [1, 0] : (!transform.any_value, !transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["xegpu.dpas"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_operand"(%0) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
    %2 = "transform.xegpu.convert_layout"(%1, %arg0) <{input_order = array<i32: 1, 0>, operandSegmentSizes = array<i32: 1, 0, 0, 1, 0, 0, 0>, static_input_inst_data = array<i64: 32, 16>, static_input_sg_data = array<i64: 32, 32>, static_input_sg_layout = array<i64: 8, 4>, static_target_inst_data = array<i64: 8, 16>, static_target_sg_data = array<i64: 32, 32>, static_target_sg_layout = array<i64: 8, 4>, target_order = array<i32: 1, 0>}> : (!transform.any_value, !transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept xegpu_convert_layout_cover_2 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["xegpu.dpas"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_operand"(%0) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
    %2 = "transform.xegpu.convert_layout"(%1, %arg0) <{input_order = array<i32: 1, 0>, operandSegmentSizes = array<i32: 1, 0, 1, 0, 0, 0, 0>, static_input_inst_data = array<i64: 32, 16>, static_input_sg_data = array<i64: 32, 32>, static_input_sg_layout = array<i64: 8, 4>, static_target_inst_data = array<i64: 8, 16>, static_target_sg_data = array<i64: 32, 32>, static_target_sg_layout = array<i64: 8, 4>, target_order = array<i32: 1, 0>}> : (!transform.any_value, !transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["xegpu.dpas"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_operand %0[0] : (!transform.any_op) -> !transform.any_value
    %2 = transform.xegpu.convert_layout %1 input_sg_layout = [8, 4] input_sg_data = [32, 32] input_inst_data = [32, 16] input_order = [1, 0] target_sg_layout = [8, 4] target_sg_data = [32, 32] target_inst_data = [8, 16] target_order = [1, 0] : (!transform.any_value, !transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["xegpu.dpas"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_operand"(%0) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
    %2 = "transform.xegpu.convert_layout"(%1, %arg0) <{input_order = array<i32: 1, 0>, operandSegmentSizes = array<i32: 1, 0, 1, 0, 0, 0, 0>, static_input_inst_data = array<i64: 32, 16>, static_input_sg_data = array<i64: 32, 32>, static_input_sg_layout = array<i64: 8, 4>, static_target_inst_data = array<i64: 8, 16>, static_target_sg_data = array<i64: 32, 32>, static_target_sg_layout = array<i64: 8, 4>, target_order = array<i32: 1, 0>}> : (!transform.any_value, !transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept xegpu_convert_layout_cover_3 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["xegpu.dpas"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_operand"(%0) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
    %2 = "transform.xegpu.convert_layout"(%1, %arg0) <{input_order = array<i32: 1, 0>, operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 0, 1>, static_input_inst_data = array<i64: 32, 16>, static_input_sg_data = array<i64: 32, 32>, static_input_sg_layout = array<i64: 8, 4>, static_target_inst_data = array<i64: 8, 16>, static_target_sg_data = array<i64: 32, 32>, static_target_sg_layout = array<i64: 8, 4>, target_order = array<i32: 1, 0>}> : (!transform.any_value, !transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["xegpu.dpas"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_operand %0[0] : (!transform.any_op) -> !transform.any_value
    %2 = transform.xegpu.convert_layout %1 input_sg_layout = [8, 4] input_sg_data = [32, 32] input_inst_data = [32, 16] input_order = [1, 0] target_sg_layout = [8, 4] target_sg_data = [32, 32] target_inst_data = [8, 16] target_order = [1, 0] : (!transform.any_value, !transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["xegpu.dpas"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_operand"(%0) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
    %2 = "transform.xegpu.convert_layout"(%1, %arg0) <{input_order = array<i32: 1, 0>, operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 0, 1>, static_input_inst_data = array<i64: 32, 16>, static_input_sg_data = array<i64: 32, 32>, static_input_sg_layout = array<i64: 8, 4>, static_target_inst_data = array<i64: 8, 16>, static_target_sg_data = array<i64: 32, 32>, static_target_sg_layout = array<i64: 8, 4>, target_order = array<i32: 1, 0>}> : (!transform.any_value, !transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept xegpu_convert_layout_cover_4 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["xegpu.dpas"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_operand"(%0) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
    %2 = "transform.xegpu.convert_layout"(%1, %arg0) <{input_order = array<i32: 1, 0>, operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 1, 0>, static_input_inst_data = array<i64: 32, 16>, static_input_sg_data = array<i64: 32, 32>, static_input_sg_layout = array<i64: 8, 4>, static_target_inst_data = array<i64: 8, 16>, static_target_sg_data = array<i64: 32, 32>, static_target_sg_layout = array<i64: 8, 4>, target_order = array<i32: 1, 0>}> : (!transform.any_value, !transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["xegpu.dpas"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_operand %0[0] : (!transform.any_op) -> !transform.any_value
    %2 = transform.xegpu.convert_layout %1 input_sg_layout = [8, 4] input_sg_data = [32, 32] input_inst_data = [32, 16] input_order = [1, 0] target_sg_layout = [8, 4] target_sg_data = [32, 32] target_inst_data = [8, 16] target_order = [1, 0] : (!transform.any_value, !transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["xegpu.dpas"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_operand"(%0) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
    %2 = "transform.xegpu.convert_layout"(%1, %arg0) <{input_order = array<i32: 1, 0>, operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 1, 0>, static_input_inst_data = array<i64: 32, 16>, static_input_sg_data = array<i64: 32, 32>, static_input_sg_layout = array<i64: 8, 4>, static_target_inst_data = array<i64: 8, 16>, static_target_sg_data = array<i64: 32, 32>, static_target_sg_layout = array<i64: 8, 4>, target_order = array<i32: 1, 0>}> : (!transform.any_value, !transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
