#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns that convert vector dialect ops to LLVM dialect ops. These
/// patterns require an "LLVMTypeConverter".
///
/// The patterns can be customized as follows:
/// - `reassociate_fp_reductions`: Allows LLVM to reassociate floating-point
///   reductions for speed.
/// - `force_32bit_vector_indices`: Allows the compiler to assume that vector
///   indices fit in 32-bit if that yields faster code.
#[mlir::op(
    "transform.apply_conversion_patterns.vector.vector_to_llvm",
    format = "attr-dict"
)]
pub struct ApplyVectorToLLVMConversionPatternsOp<'a> {
    #[attr(default = "false")]
    pub reassociate_fp_reductions: Option<Attribute<'a>>,
    #[attr(default = "true")]
    pub force_32bit_vector_indices: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub use_vector_alignment: Option<Attribute<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_conversion_patterns_vector_vector_to_llvm_accept_0 {
            input: r#"func.func @lower_to_llvm(%input: vector<f32>) -> vector<i32> {
  %0 = vector.bitcast %input : vector<f32> to vector<i32>
  return %0 : vector<i32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    transform.apply_conversion_patterns to %0 {
      transform.apply_conversion_patterns.vector.vector_to_llvm
    } with type_converter {
      transform.apply_conversion_patterns.memref.memref_to_llvm_type_converter
    } {legal_dialects = ["func", "llvm"]} : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @lower_to_llvm(%arg0: vector<f32>) -> vector<i32> {
    %0 = vector.bitcast %arg0 : vector<f32> to vector<i32>
    return %0 : vector<i32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_conversion_patterns to %0 {
        transform.apply_conversion_patterns.vector.vector_to_llvm
      } with type_converter {
        transform.apply_conversion_patterns.memref.memref_to_llvm_type_converter
      } {legal_dialects = ["func", "llvm"]} : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<f32>) -> vector<i32>, sym_name = "lower_to_llvm"}> ({
  ^bb0(%arg1: vector<f32>):
    %1 = "vector.bitcast"(%arg1) : (vector<f32>) -> vector<i32>
    "func.return"(%1) : (vector<i32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_conversion_patterns"(%0) <{legal_dialects = ["func", "llvm"]}> ({
        "transform.apply_conversion_patterns.vector.vector_to_llvm"() <{force_32bit_vector_indices = true, reassociate_fp_reductions = false, use_vector_alignment = false}> : () -> ()
      }, {
        "transform.apply_conversion_patterns.memref.memref_to_llvm_type_converter"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}
