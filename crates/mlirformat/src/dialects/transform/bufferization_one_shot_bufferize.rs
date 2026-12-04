#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that the given `target` op should be bufferized with One-Shot
/// Bufferize. The bufferization can be configured with various attributes that
/// corresponding to options in `BufferizationOptions` and the
/// `one-shot-bufferize` pass. More information can be found in the pass
/// documentation.
///
/// The targeted ops must be modules or functions. This is because there is
/// always a single, bufferized replacement op for such targets.
///
/// Note: Only ops that implement `BufferizableOpInterface` are bufferized. All
/// other ops are ignored if `allow_unknown_ops`. If `allow_unknown_ops` is
/// unset, this transform fails when an unknown/non-bufferizable op is found.
/// Many ops implement `BufferizableOpInterface` via an external model. These
/// external models must be registered when applying this transform op;
/// otherwise, said ops would be considered non-bufferizable.
///
/// #### Return modes
///
/// This operation consumes the `target` handle and produces the `transformed`
/// handle.
#[mlir::op(
    "transform.bufferization.one_shot_bufferize",
    format = "(`layout` `{` $function_boundary_type_conversion^ `}`)? $target attr-dict `:` functional-type($target, $transformed)",
    results(transformed)
)]
pub struct OneShotBufferizeOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i32")]
    pub function_boundary_type_conversion: Option<LayoutMapOption>,
    #[attr(default = "false")]
    pub allow_return_allocs_from_loops: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub allow_unknown_ops: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub bufferize_function_boundaries: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub dump_alias_sets: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub test_analysis_only: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub print_conflicts: Option<Attribute<'a>>,
    #[attr(default = "true")]
    pub check_parallel_regions: Option<Attribute<'a>>,
    #[attr(default = "\"memref.copy\"")]
    pub memcpy_op: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bufferization_one_shot_bufferize_accept_0 {
            input: r#"func.func @promote_in0_out_bufferize(%arg0: tensor<?x42xf32>, %arg1: tensor<42x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.add ins(%arg0, %arg1: tensor<?x42xf32>, tensor<42x?xf32>)
                    outs(%arg2: tensor<?x?xf32>) -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
}

module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%root: !transform.any_op) {
        %la = transform.structured.match ops{["linalg.add"]} in %root
            : (!transform.any_op) -> !transform.any_op
        %op0 = transform.get_operand %la[0]
            : (!transform.any_op) -> !transform.any_value
        transform.structured.promote_tensor to 1 %op0 : !transform.any_value

        %init = transform.get_operand %la[2]
                : (!transform.any_op) -> !transform.any_value
        transform.structured.promote_tensor to 1 %init : !transform.any_value

        %func = transform.structured.match ops{["func.func"]} in %root
                : (!transform.any_op) -> !transform.any_op

        %bufferized = transform.bufferization.one_shot_bufferize %func
            : (!transform.any_op) -> !transform.any_op

        transform.yield
    }
}
"#,
            custom: r#"module {
  func.func @promote_in0_out_bufferize(%arg0: tensor<?x42xf32>, %arg1: tensor<42x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.add ins(%arg0, %arg1 : tensor<?x42xf32>, tensor<42x?xf32>) outs(%arg2 : tensor<?x?xf32>) -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
      %0 = transform.structured.match ops{["linalg.add"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.get_operand %0[0] : (!transform.any_op) -> !transform.any_value
      %2 = transform.structured.promote_tensor to 1 : i64 %1 : !transform.any_value
      %3 = transform.get_operand %0[2] : (!transform.any_op) -> !transform.any_value
      %4 = transform.structured.promote_tensor to 1 : i64 %3 : !transform.any_value
      %5 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %6 = transform.bufferization.one_shot_bufferize %5 : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x42xf32>, tensor<42x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "promote_in0_out_bufferize"}> ({
  ^bb0(%arg1: tensor<?x42xf32>, %arg2: tensor<42x?xf32>, %arg3: tensor<?x?xf32>):
    %7 = "linalg.add"(%arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %8 = "arith.addf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%8) : (f32) -> ()
    }) : (tensor<?x42xf32>, tensor<42x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%7) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.add"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.get_operand"(%0) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
      %2 = "transform.structured.promote_tensor"(%1) <{memory_space = 1 : i64}> : (!transform.any_value) -> !transform.any_value
      %3 = "transform.get_operand"(%0) <{raw_position_list = array<i64: 2>}> : (!transform.any_op) -> !transform.any_value
      %4 = "transform.structured.promote_tensor"(%3) <{memory_space = 1 : i64}> : (!transform.any_value) -> !transform.any_value
      %5 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      %6 = "transform.bufferization.one_shot_bufferize"(%5) <{allow_return_allocs_from_loops = false, allow_unknown_ops = false, bufferize_function_boundaries = false, check_parallel_regions = true, dump_alias_sets = false, memcpy_op = "memref.copy", print_conflicts = false, test_analysis_only = false}> : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept bufferization_one_shot_bufferize_accept_1 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%module:
  !transform.any_op{transform.consumed}) {
    %func_h_1 = transform.structured.match ops{["func.func"]} in %module : (!transform.any_op) -> !transform.any_op
    transform.apply_registered_pass "tosa-to-linalg"
      to %func_h_1 : (!transform.any_op) -> !transform.any_op

    %module_bufferized = transform.bufferization.one_shot_bufferize %module
      { bufferize_function_boundaries=true,
        function_boundary_type_conversion = 1 : i32}
      : (!transform.any_op) -> !transform.op<"builtin.module">

    %func_h_2 = transform.structured.match ops{["func.func"]} in %module_bufferized : (!transform.op<"builtin.module">) -> !transform.any_op
    %module_h_1 = transform.get_parent_op %func_h_2 {isolated_from_above} : (!transform.any_op) -> !transform.any_op
    %module_results_as_out_param = transform.apply_registered_pass "buffer-results-to-out-params"
      with options = { "hoist-static-allocs" = true }
      to %module_h_1 : (!transform.any_op) -> !transform.any_op

    %module_final_no_linalg = transform.apply_registered_pass "convert-linalg-to-loops"
       to %module_results_as_out_param : (!transform.any_op) -> !transform.any_op

    transform.apply_patterns to %module_final_no_linalg {
      transform.apply_patterns.canonicalization
    } : !transform.any_op


    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.apply_registered_pass "tosa-to-linalg" to %0 : (!transform.any_op) -> !transform.any_op
    %2 = transform.bufferization.one_shot_bufferize layout{IdentityLayoutMap} %arg0 {bufferize_function_boundaries = true} : (!transform.any_op) -> !transform.op<"builtin.module">
    %3 = transform.structured.match ops{["func.func"]} in %2 : (!transform.op<"builtin.module">) -> !transform.any_op
    %4 = transform.get_parent_op %3 {isolated_from_above} : (!transform.any_op) -> !transform.any_op
    %5 = transform.apply_registered_pass "buffer-results-to-out-params" with options = {"hoist-static-allocs" = true} to %4 : (!transform.any_op) -> !transform.any_op
    %6 = transform.apply_registered_pass "convert-linalg-to-loops" to %5 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %6 {
      transform.apply_patterns.canonicalization
    } : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.apply_registered_pass"(%0) <{options = {}, pass_name = "tosa-to-linalg"}> : (!transform.any_op) -> !transform.any_op
    %2 = "transform.bufferization.one_shot_bufferize"(%arg0) <{allow_return_allocs_from_loops = false, allow_unknown_ops = false, bufferize_function_boundaries = true, check_parallel_regions = true, dump_alias_sets = false, function_boundary_type_conversion = 1 : i32, memcpy_op = "memref.copy", print_conflicts = false, test_analysis_only = false}> : (!transform.any_op) -> !transform.op<"builtin.module">
    %3 = "transform.structured.match"(%2) <{ops = ["func.func"]}> : (!transform.op<"builtin.module">) -> !transform.any_op
    %4 = "transform.get_parent_op"(%3) <{isolated_from_above, nth_parent = 1 : i64}> : (!transform.any_op) -> !transform.any_op
    %5 = "transform.apply_registered_pass"(%4) <{options = {"hoist-static-allocs" = true}, pass_name = "buffer-results-to-out-params"}> : (!transform.any_op) -> !transform.any_op
    %6 = "transform.apply_registered_pass"(%5) <{options = {}, pass_name = "convert-linalg-to-loops"}> : (!transform.any_op) -> !transform.any_op
    "transform.apply_patterns"(%6) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.canonicalization"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
