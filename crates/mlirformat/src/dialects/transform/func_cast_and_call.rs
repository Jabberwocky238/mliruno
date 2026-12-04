#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.func.cast_and_call`: Casts values to the signature of a function and replaces them with a call
///
/// This transform takes value handles to a set of `inputs` and `outputs` and
/// attempts to cast them to the function signature of the attached function
/// op, then builds a call to the function and replaces the users of the
/// outputs. It is the responsibility of the user to ensure that the slice of
/// the program replaced by this operation makes sense, i.e. there is no
/// verification that the inputs to this operation have any relation to the
/// outputs outside of basic dominance requirements needed for the call.
///
/// The casting materialization functions are specified in the graph region of
/// this op. They must implement the `TypeConverterBuilderOpInterface`. The
/// order of ops within the region is irrelevant.
///
/// The target function can be specified by a symbol name or by a handle to the
/// operation.
///
/// This transform only reads the operand handles and only replaces the users of
/// the outputs with the results of the call. No handles are consumed and no
/// operations are removed. Users are expected to run cleanup separately if
/// desired.
///
/// Warning: The replacement of the uses of the outputs could invalidate certain
/// restricted value handle types (e.g. `transform.block_arg` if it existed, by
/// replacing the use with something not coming from a block argument). The
/// value will still exist in such cases but wouldn't verify against the type.
/// See the discussion here for more information:
/// https://github.com/llvm/llvm-project/pull/78398#discussion_r1455070087
///
/// This transform will emit a silenceable failure if:
///  - The set of outputs isn't unique
///  - The handle for the insertion point does not include exactly one operation
///  - The insertion point op does not dominate any of the output users
///  - The insertion point op is not dominated by any of the inputs
///  - The function signature does not match the number of inputs/outputs
///
/// This transform will emit a definite failure if it fails to resolve the
/// target function, or if it fails to materialize the conversion casts of
/// either the inputs to the function argument types, or the call results to
/// the output types.
#[mlir::op(
    "transform.func.cast_and_call",
    format = "($function_name^)? ($function^)? (`(` $inputs^ `)`)? (`->` $outputs^)? (`after` $insert_after^):(`before`)? $insertion_point ($conversions^)? attr-dict `:` functional-type($insertion_point $inputs $outputs $function, $result)",
    results(result),
    traits(NoTerminator),
    verifier
)]
pub struct CastAndCallOp<'a> {
    #[slot(insertion_point_ty)]
    pub insertion_point: ValueId,
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    #[slot(function_ty)]
    pub function: Vec<ValueId>,
    pub insert_after: bool,
    pub function_name: Option<Attribute<'a>>,
    pub conversions: RegionId,
    pub insertion_point_ty: Type<'a>,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs_ty: Vec<Type<'a>>,
    pub function_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for CastAndCallOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let handle = v.ssa().spec(op).operands.iter().position(|g| g.name == "function").map(|k| v.ssa().operand_group(op, k).len()).unwrap_or(0) > 0;
            let name = crate::Op::prop(self, "function_name").as_ref().is_some();
            if !handle && !name {
                return Err("expected a function handle or name to call".into());
            }
            if handle && name {
                return Err("function handle and name are mutually exclusive".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept func_cast_and_call_accept_0 {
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
        accept func_cast_and_call_accept_1 {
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
        accept func_cast_and_call_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %funcs = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %f:2 = transform.split_handle %funcs : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %arg = transform.structured.match ops{["test.arg"]} in %f#0 : (!transform.any_op) -> !transform.any_op
    %bar = transform.structured.match ops{["test.bar"]} in %f#0 : (!transform.any_op) -> !transform.any_op
    %in = transform.get_result %arg[0] : (!transform.any_op) -> !transform.any_value

    transform.func.cast_and_call %f#1(%in) before %bar
        : (!transform.any_op, !transform.any_value, !transform.any_op) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1:2 = transform.split_handle %0 : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %2 = transform.structured.match ops{["test.arg"]} in %1#0 : (!transform.any_op) -> !transform.any_op
    %3 = transform.structured.match ops{["test.bar"]} in %1#0 : (!transform.any_op) -> !transform.any_op
    %4 = transform.get_result %2[0] : (!transform.any_op) -> !transform.any_value
    %5 = transform.func.cast_and_call %1#1(%4) before %3 : (!transform.any_op, !transform.any_value, !transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
    %1:2 = "transform.split_handle"(%0) <{fail_on_payload_too_small = true, pass_through_empty_handle = true}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %2 = "transform.structured.match"(%1#0) <{ops = ["test.arg"]}> : (!transform.any_op) -> !transform.any_op
    %3 = "transform.structured.match"(%1#0) <{ops = ["test.bar"]}> : (!transform.any_op) -> !transform.any_op
    %4 = "transform.get_result"(%2) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
    %5 = "transform.func.cast_and_call"(%3, %4, %1#1) <{operandSegmentSizes = array<i32: 1, 1, 0, 1>}> ({
    }) : (!transform.any_op, !transform.any_value, !transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept func_cast_and_call_cover_1 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %funcs = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %f:2 = transform.split_handle %funcs : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %foo = transform.structured.match ops{["test.foo"]} in %f#0 : (!transform.any_op) -> !transform.any_op
    %bars = transform.structured.match ops{["test.bar"]} in %f#0 : (!transform.any_op) -> !transform.any_op
    %in0 = transform.get_result %foo[0] : (!transform.any_op) -> !transform.any_value
    %in1 = transform.get_result %foo[0] : (!transform.any_op) -> !transform.any_value
    %ins = transform.merge_handles %in0, %in1 : !transform.any_value

    %outs = transform.get_result %bars[0] : (!transform.any_op) -> !transform.any_value

    transform.func.cast_and_call %f#1(%ins) -> %outs after %foo
        : (!transform.any_op, !transform.any_value,
           !transform.any_value, !transform.any_op) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1:2 = transform.split_handle %0 : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %2 = transform.structured.match ops{["test.foo"]} in %1#0 : (!transform.any_op) -> !transform.any_op
    %3 = transform.structured.match ops{["test.bar"]} in %1#0 : (!transform.any_op) -> !transform.any_op
    %4 = transform.get_result %2[0] : (!transform.any_op) -> !transform.any_value
    %5 = transform.get_result %2[0] : (!transform.any_op) -> !transform.any_value
    %6 = transform.merge_handles %4, %5 : !transform.any_value
    %7 = transform.get_result %3[0] : (!transform.any_op) -> !transform.any_value
    %8 = transform.func.cast_and_call %1#1(%6) -> %7 after %2 : (!transform.any_op, !transform.any_value, !transform.any_value, !transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
    %1:2 = "transform.split_handle"(%0) <{fail_on_payload_too_small = true, pass_through_empty_handle = true}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %2 = "transform.structured.match"(%1#0) <{ops = ["test.foo"]}> : (!transform.any_op) -> !transform.any_op
    %3 = "transform.structured.match"(%1#0) <{ops = ["test.bar"]}> : (!transform.any_op) -> !transform.any_op
    %4 = "transform.get_result"(%2) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
    %5 = "transform.get_result"(%2) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
    %6 = "transform.merge_handles"(%4, %5) : (!transform.any_value, !transform.any_value) -> !transform.any_value
    %7 = "transform.get_result"(%3) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
    %8 = "transform.func.cast_and_call"(%2, %6, %7, %1#1) <{insert_after, operandSegmentSizes = array<i32: 1, 1, 1, 1>}> ({
    }) : (!transform.any_op, !transform.any_value, !transform.any_value, !transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept func_cast_and_call_cover_2 {
            input: r#""builtin.module"() ({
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
      %5 = "transform.func.cast_and_call"(%2, %4, %1#1) <{operandSegmentSizes = array<i32: 1, 0, 1, 1>}> ({
        "transform.type_conversion.tensor.cast_shape_dynamic_dims"() <{ignore_dynamic_info}> : () -> ()
      }) : (!transform.any_op, !transform.any_value, !transform.any_op) -> !transform.any_op
      "transform.apply_dce"(%1#0) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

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
      %5 = transform.func.cast_and_call %1#1 -> %4 before %2 {
        transform.type_conversion.tensor.cast_shape_dynamic_dims ignore_dynamic_info
      } : (!transform.any_op, !transform.any_value, !transform.any_op) -> !transform.any_op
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
      %5 = "transform.func.cast_and_call"(%2, %4, %1#1) <{operandSegmentSizes = array<i32: 1, 0, 1, 1>}> ({
        "transform.type_conversion.tensor.cast_shape_dynamic_dims"() <{ignore_dynamic_info}> : () -> ()
      }) : (!transform.any_op, !transform.any_value, !transform.any_op) -> !transform.any_op
      "transform.apply_dce"(%1#0) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        reject_verify func_cast_and_call_cover_3 {
            input: r#""builtin.module"() ({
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
      %5 = "transform.func.cast_and_call"(%2, %3, %4) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
        "transform.type_conversion.tensor.cast_shape_dynamic_dims"() <{ignore_dynamic_info}> : () -> ()
      }) : (!transform.any_op, !transform.any_value, !transform.any_value) -> !transform.any_op
      "transform.apply_dce"(%1#0) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
            error: r#"'transform.func.cast_and_call' op expected a function handle or name to call"#,
        }
        accept func_cast_and_call_variant2_hand_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  func.func @second(%a: tensor<4xf32>) {
    return
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.func.cast_and_call @second before %0 : (!transform.any_op) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  func.func @second(%arg0: tensor<4xf32>) {
    return
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.func.cast_and_call @second before %0 : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4xf32>) -> (), sym_name = "second"}> ({
  ^bb0(%arg1: tensor<4xf32>):
    "func.return"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.func.cast_and_call"(%0) <{function_name = @second, operandSegmentSizes = array<i32: 1, 0, 0, 0>}> ({
    }) : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for CastAndCallOp<'a> {}
