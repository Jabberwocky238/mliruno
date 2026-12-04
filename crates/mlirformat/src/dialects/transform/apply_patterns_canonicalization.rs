#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.apply_patterns.canonicalization`: Populates canonicalization patterns
///
/// This op populates all canonicalization patterns of all loaded dialects in
/// an `apply_patterns` transform.
#[mlir::op(
    "transform.apply_patterns.canonicalization",
    format = "attr-dict"
)]
pub struct ApplyCanonicalizationPatternsOp<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_canonicalization_accept_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %matmul = transform.structured.match ops{["linalg.matmul", "linalg.batch_matmul"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    transform.structured.transpose_matmul %matmul : (!transform.any_op) -> (!transform.any_op)
    %0 = transform.structured.match ops{["func.func"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    transform.apply_cse to %0 : !transform.any_op
    transform.apply_patterns to %0 {
      transform.apply_patterns.canonicalization
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul", "linalg.batch_matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.transpose_matmul %0 : (!transform.any_op) -> !transform.any_op
    %2 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.apply_cse to %2 : !transform.any_op
    transform.apply_patterns to %2 {
      transform.apply_patterns.canonicalization
    } : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matmul", "linalg.batch_matmul"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.structured.transpose_matmul"(%0) <{inputToTranspose = 0 : i32}> : (!transform.any_op) -> !transform.any_op
    %2 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
    "transform.apply_cse"(%2) : (!transform.any_op) -> ()
    "transform.apply_patterns"(%2) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.canonicalization"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept apply_patterns_canonicalization_accept_1 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %matmul = transform.structured.match ops{["linalg.matmul", "linalg.batch_matmul"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    transform.structured.transpose_matmul %matmul <rhs> : (!transform.any_op) -> (!transform.any_op)
    %0 = transform.structured.match ops{["func.func"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    transform.apply_cse to %0 : !transform.any_op
    transform.apply_patterns to %0 {
      transform.apply_patterns.canonicalization
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul", "linalg.batch_matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.transpose_matmul %0<rhs> : (!transform.any_op) -> !transform.any_op
    %2 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.apply_cse to %2 : !transform.any_op
    transform.apply_patterns to %2 {
      transform.apply_patterns.canonicalization
    } : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matmul", "linalg.batch_matmul"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.structured.transpose_matmul"(%0) <{inputToTranspose = 1 : i32}> : (!transform.any_op) -> !transform.any_op
    %2 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
    "transform.apply_cse"(%2) : (!transform.any_op) -> ()
    "transform.apply_patterns"(%2) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.canonicalization"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept apply_patterns_canonicalization_accept_2 {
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
