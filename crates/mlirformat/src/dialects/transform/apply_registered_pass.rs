#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.apply_registered_pass`: Applies the specified registered pass or pass pipeline
///
/// This transform applies the specified pass or pass pipeline to the targeted
/// ops. The name of the pass/pipeline is specified as a string attribute, as
/// set during pass/pipeline registration.
///
/// Optionally, pass options may be specified via a DictionaryAttr. This
/// dictionary is converted to a string -- formatted `key=value ...` -- which
/// is expected to be in the exact format used by the pass on the commandline.
/// Values are either attributes or (SSA-values of) Transform Dialect params.
/// For example:
///
/// ```mlir
/// transform.apply_registered_pass "canonicalize"
///     with options = { "top-down" = false,
///                      "max-iterations" = %max_iter,
///                      "test-convergence" = true,
///                      "max-num-rewrites" = %max_rewrites }
///     to %module
/// : (!transform.any_param, !transform.any_param, !transform.any_op) -> !transform.any_op
/// ```
///
/// Options' values which are `ArrayAttr`s are converted to comma-separated
/// lists of options. Likewise for params which associate multiple values.
///
/// This op first looks for a pass pipeline with the specified name. If no such
/// pipeline exists, it looks for a pass with the specified name. If no such
/// pass exists either, this op fails definitely.
///
/// This transform consumes the target handle and produces a new handle that is
/// mapped to the same op. Passes are not allowed to remove/modify the operation
/// that they operate on, so the target op is guaranteed to still exist. The
/// target handle is invalidated because a pass may arbitrarily modify the body
/// of targeted ops.
#[mlir::op(
    "transform.apply_registered_pass",
    format = "$pass_name (`with` `options` `=` custom<ApplyRegisteredPassOptions>($options, $dynamic_options)^)? `to` $target attr-dict `:` functional-type($target $dynamic_options, $result)",
    results(result),
    effects(custom),
    ods("pass_name" = C::Str)
)]
pub struct ApplyRegisteredPassOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(dynamic_options_ty)]
    pub dynamic_options: Vec<ValueId>,
    pub pass_name: Attribute<'a>,
    #[attr(default = "{}")]
    pub options: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub dynamic_options_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_registered_pass_accept_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  func.func @return_42() -> i32 {
    %0 = arith.constant 21 : i32
    %1 = arith.constant 2 : i32
    %2 = arith.muli %0, %1 : i32
    return %2 : i32
  }

  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %arg1 = transform.apply_registered_pass "canonicalize" to %arg0 : (!transform.any_op) -> !transform.any_op
    transform.print %arg1 : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  func.func @return_42() -> i32 {
    %c21_i32 = arith.constant 21 : i32
    %c2_i32 = arith.constant 2 : i32
    %0 = arith.muli %c21_i32, %c2_i32 : i32
    return %0 : i32
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.apply_registered_pass "canonicalize" to %arg0 : (!transform.any_op) -> !transform.any_op
    transform.print %0 : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "return_42"}> ({
    %1 = "arith.constant"() <{value = 21 : i32}> : () -> i32
    %2 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %3 = "arith.muli"(%1, %2) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.apply_registered_pass"(%arg0) <{options = {}, pass_name = "canonicalize"}> : (!transform.any_op) -> !transform.any_op
    "transform.print"(%0) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept apply_registered_pass_accept_1 {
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
        accept apply_registered_pass_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op) {
    %1 = transform.structured.match ops{["func.func"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %2 = transform.get_parent_op %1 { deduplicate } : (!transform.any_op) -> !transform.any_op
    %multiple_symbol_names = transform.param.constant ["a","b"] -> !transform.any_param
    transform.apply_registered_pass "symbol-privatize"
        with options = { exclude = %multiple_symbol_names } to %2
        : (!transform.any_op, !transform.any_param) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.get_parent_op %0 {deduplicate} : (!transform.any_op) -> !transform.any_op
    %2 = transform.param.constant ["a", "b"] -> !transform.any_param
    %3 = transform.apply_registered_pass "symbol-privatize" with options = {"exclude" = %2} to %1 : (!transform.any_op, !transform.any_param) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.get_parent_op"(%0) <{deduplicate, nth_parent = 1 : i64}> : (!transform.any_op) -> !transform.any_op
    %2 = "transform.param.constant"() <{value = ["a", "b"]}> : () -> !transform.any_param
    %3 = "transform.apply_registered_pass"(%1, %2) <{options = {exclude = #transform.param_operand<index = 0 : i64>}, pass_name = "symbol-privatize"}> : (!transform.any_op, !transform.any_param) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
