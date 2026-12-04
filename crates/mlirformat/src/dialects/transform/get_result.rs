#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.get_result`: Get a handle to the result(s) of the targeted op
///
/// The handle defined by this Transform op correspond to the OpResults of the
/// given `target` operation. Optionally `result_number` can be specified to
/// select a specific result.
///
/// This transform fails silently if the targeted operation does not have enough
/// results. It reads the target handle and produces the result handle.
///
/// The handle defined by this Transform op corresponds to the results of the
/// given `target` operation specified by the given set of positions. There are
/// three possible modes:
///
///  - Position list directly, i.e. `%target[0, 1, 2]`. This will return the
///    results at the specified positions.
///  - Inverted position list, i.e. `%target[except(0, 1, 2)]`. This will return
///    all results except those at the given positions.
///  - All, i.e. `%target[all]`. This will return all results of the operation.
///
/// This transform produces a silenceable failure if any of the result indices
/// exceeds the number of results returned by the target. It reads the target
/// handle and produces the result handle.
#[mlir::op(
    "transform.get_result",
    format = "$target `[`custom<TransformMatchDims>($raw_position_list, $is_inverted, $is_all)`]` attr-dict `:` functional-type($target, $result)",
    results(result),
    traits(NavigationTransformOpTrait),
    effects(custom),
    ods(
        "raw_position_list" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "is_inverted" = C::Unit,
        "is_all" = C::Unit
    )
)]
pub struct GetResultOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(dense = "i64")]
    pub raw_position_list: Attribute<'a>,
    pub is_inverted: bool,
    pub is_all: bool,
    pub target_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_result_accept_0 {
            input: r#"func.func @cast_to_static(%arg0: tensor<?x?xf32>) -> tensor<?xf32> {
  %0 = tensor.collapse_shape %arg0 [[0, 1]] : tensor<?x?xf32> into tensor<?xf32>
  func.return %0 : tensor<?xf32>
}

func.func private @collapse_replacement(%arg0: tensor<4x5xf32>) -> tensor<20xf32>

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %funcs = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %f:2 = transform.split_handle %funcs : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %concat = transform.structured.match ops{["tensor.collapse_shape"]} in %f#0 : (!transform.any_op) -> !transform.any_op
    %ins = transform.get_operand %concat[all] : (!transform.any_op) -> !transform.any_value
    %out = transform.get_result %concat[all] : (!transform.any_op) -> !transform.any_value
    transform.func.cast_and_call %f#1(%ins) -> %out before %concat {
      transform.type_conversion.tensor.cast_shape_dynamic_dims ignore_dynamic_info
    } : (!transform.any_op, !transform.any_value,
         !transform.any_value, !transform.any_op) -> !transform.any_op
    transform.apply_dce to %f#0 : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @cast_to_static(%arg0: tensor<?x?xf32>) -> tensor<?xf32> {
    %collapsed = tensor.collapse_shape %arg0 [[0, 1]] : tensor<?x?xf32> into tensor<?xf32>
    return %collapsed : tensor<?xf32>
  }
  func.func private @collapse_replacement(tensor<4x5xf32>) -> tensor<20xf32>
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1:2 = transform.split_handle %0 : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %2 = transform.structured.match ops{["tensor.collapse_shape"]} in %1#0 : (!transform.any_op) -> !transform.any_op
      %3 = transform.get_operand %2[all] : (!transform.any_op) -> !transform.any_value
      %4 = transform.get_result %2[all] : (!transform.any_op) -> !transform.any_value
      %5 = transform.func.cast_and_call %1#1(%3) -> %4 before %2 {
        transform.type_conversion.tensor.cast_shape_dynamic_dims ignore_dynamic_info
      } : (!transform.any_op, !transform.any_value, !transform.any_value, !transform.any_op) -> !transform.any_op
      transform.apply_dce to %1#0 : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xf32>) -> tensor<?xf32>, sym_name = "cast_to_static"}> ({
  ^bb0(%arg1: tensor<?x?xf32>):
    %6 = "tensor.collapse_shape"(%arg1) <{reassociation = [[0, 1]]}> : (tensor<?x?xf32>) -> tensor<?xf32>
    "func.return"(%6) : (tensor<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x5xf32>) -> tensor<20xf32>, sym_name = "collapse_replacement", sym_visibility = "private"}> ({
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      %1:2 = "transform.split_handle"(%0) <{fail_on_payload_too_small = true, pass_through_empty_handle = true}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %2 = "transform.structured.match"(%1#0) <{ops = ["tensor.collapse_shape"]}> : (!transform.any_op) -> !transform.any_op
      %3 = "transform.get_operand"(%2) <{is_all, raw_position_list = array<i64>}> : (!transform.any_op) -> !transform.any_value
      %4 = "transform.get_result"(%2) <{is_all, raw_position_list = array<i64>}> : (!transform.any_op) -> !transform.any_value
      %5 = "transform.func.cast_and_call"(%2, %3, %4, %1#1) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>}> ({
        "transform.type_conversion.tensor.cast_shape_dynamic_dims"() <{ignore_dynamic_info}> : () -> ()
      }) : (!transform.any_op, !transform.any_value, !transform.any_value, !transform.any_op) -> !transform.any_op
      "transform.apply_dce"(%1#0) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept get_result_accept_1 {
            input: r#"func.func @cast_to_dynamic(%arg0: tensor<10x13xf32>, %arg1: tensor<3x13xf32>) -> tensor<13x13xf32> {
  %0 = tensor.concat dim(0) %arg0, %arg1 : (tensor<10x13xf32>, tensor<3x13xf32>) -> tensor<13x13xf32>
  func.return %0 : tensor<13x13xf32>
}

func.func private @concat_replacement(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>) -> tensor<?x?xf32>

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %funcs = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %f:2 = transform.split_handle %funcs : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %concat = transform.structured.match ops{["tensor.concat"]} in %f#0 : (!transform.any_op) -> !transform.any_op
    %ins = transform.get_operand %concat[all] : (!transform.any_op) -> !transform.any_value
    %out = transform.get_result %concat[all] : (!transform.any_op) -> !transform.any_value
    transform.func.cast_and_call %f#1(%ins) -> %out before %concat {
      transform.type_conversion.tensor.cast_shape_dynamic_dims
    } : (!transform.any_op, !transform.any_value,
         !transform.any_value, !transform.any_op) -> !transform.any_op
    transform.apply_dce to %f#0 : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @cast_to_dynamic(%arg0: tensor<10x13xf32>, %arg1: tensor<3x13xf32>) -> tensor<13x13xf32> {
    %concat = tensor.concat dim(0) %arg0, %arg1 : (tensor<10x13xf32>, tensor<3x13xf32>) -> tensor<13x13xf32>
    return %concat : tensor<13x13xf32>
  }
  func.func private @concat_replacement(tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1:2 = transform.split_handle %0 : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %2 = transform.structured.match ops{["tensor.concat"]} in %1#0 : (!transform.any_op) -> !transform.any_op
      %3 = transform.get_operand %2[all] : (!transform.any_op) -> !transform.any_value
      %4 = transform.get_result %2[all] : (!transform.any_op) -> !transform.any_value
      %5 = transform.func.cast_and_call %1#1(%3) -> %4 before %2 {
        transform.type_conversion.tensor.cast_shape_dynamic_dims
      } : (!transform.any_op, !transform.any_value, !transform.any_value, !transform.any_op) -> !transform.any_op
      transform.apply_dce to %1#0 : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<10x13xf32>, tensor<3x13xf32>) -> tensor<13x13xf32>, sym_name = "cast_to_dynamic"}> ({
  ^bb0(%arg1: tensor<10x13xf32>, %arg2: tensor<3x13xf32>):
    %6 = "tensor.concat"(%arg1, %arg2) <{dim = 0 : i64}> : (tensor<10x13xf32>, tensor<3x13xf32>) -> tensor<13x13xf32>
    "func.return"(%6) : (tensor<13x13xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "concat_replacement", sym_visibility = "private"}> ({
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      %1:2 = "transform.split_handle"(%0) <{fail_on_payload_too_small = true, pass_through_empty_handle = true}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %2 = "transform.structured.match"(%1#0) <{ops = ["tensor.concat"]}> : (!transform.any_op) -> !transform.any_op
      %3 = "transform.get_operand"(%2) <{is_all, raw_position_list = array<i64>}> : (!transform.any_op) -> !transform.any_value
      %4 = "transform.get_result"(%2) <{is_all, raw_position_list = array<i64>}> : (!transform.any_op) -> !transform.any_value
      %5 = "transform.func.cast_and_call"(%2, %3, %4, %1#1) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>}> ({
        "transform.type_conversion.tensor.cast_shape_dynamic_dims"() : () -> ()
      }) : (!transform.any_op, !transform.any_value, !transform.any_value, !transform.any_op) -> !transform.any_op
      "transform.apply_dce"(%1#0) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept get_result_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op) {
    %addi = transform.structured.match ops{["arith.addi"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %result = transform.get_result %addi[0] : (!transform.any_op) -> !transform.any_value
    transform.debug.emit_remark_at %result, "addi result" : !transform.any_value
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.structured.match ops{["arith.addi"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_result %0[0] : (!transform.any_op) -> !transform.any_value
    transform.debug.emit_remark_at %1, "addi result" : !transform.any_value
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["arith.addi"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_result"(%0) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
    "transform.debug.emit_remark_at"(%1) <{message = "addi result"}> : (!transform.any_value) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept get_result_cover_1 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["arith.addi"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_result"(%0) <{raw_position_list = array<i64: 0>, is_inverted = unit}> : (!transform.any_op) -> !transform.any_value
    "transform.debug.emit_remark_at"(%1) <{message = "addi result"}> : (!transform.any_value) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.structured.match ops{["arith.addi"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_result %0[except(0)] : (!transform.any_op) -> !transform.any_value
    transform.debug.emit_remark_at %1, "addi result" : !transform.any_value
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["arith.addi"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_result"(%0) <{is_inverted, raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
    "transform.debug.emit_remark_at"(%1) <{message = "addi result"}> : (!transform.any_value) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
