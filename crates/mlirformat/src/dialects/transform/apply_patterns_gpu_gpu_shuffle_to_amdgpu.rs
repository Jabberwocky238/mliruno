#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns that are tryin to promote `gpu.shuffle`s to specialized
/// AMDGPU intrinsics.
#[mlir::op(
    "transform.apply_patterns.gpu.gpu_shuffle_to_amdgpu",
    format = "(`chipset` `=` $chipset^)? attr-dict"
)]
pub struct ApplyGPUPromoteShuffleToAMDGPUPatternsOp<'a> {
    pub chipset: Option<Attribute<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_gpu_gpu_shuffle_to_amdgpu_accept_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%module_op: !transform.any_op {transform.readonly}) {
    %func = transform.structured.match ops{["func.func"]} in %module_op : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %func {
      transform.apply_patterns.gpu.gpu_shuffle_to_amdgpu chipset = "gfx950"
    } : !transform.any_op
    transform.yield
  }
}

func.func @gpu_shuffle_swizzle(%arg0: i32) -> (i32, i1) {
  %width = arith.constant 64 : i32
  %offset = arith.constant 23 : i32
  %shfl, %pred = gpu.shuffle xor %arg0, %offset, %width : i32
  func.return %shfl, %pred : i32, i1
}

func.func @gpu_shuffle_permlane_swap(%arg0: i32) -> (i32, i1) {
  %width = arith.constant 64 : i32
  %offset = arith.constant 32 : i32
  %shfl, %pred = gpu.shuffle xor %arg0, %offset, %width : i32
  func.return %shfl, %pred : i32, i1
}
"#,
            custom: r#"module {
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %0 {
        transform.apply_patterns.gpu.gpu_shuffle_to_amdgpu chipset = "gfx950"
      } : !transform.any_op
      transform.yield 
    }
  }
  func.func @gpu_shuffle_swizzle(%arg0: i32) -> (i32, i1) {
    %c64_i32 = arith.constant 64 : i32
    %c23_i32 = arith.constant 23 : i32
    %shuffleResult, %valid = gpu.shuffle xor %arg0, %c23_i32, %c64_i32 : i32
    return %shuffleResult, %valid : i32, i1
  }
  func.func @gpu_shuffle_permlane_swap(%arg0: i32) -> (i32, i1) {
    %c64_i32 = arith.constant 64 : i32
    %c32_i32 = arith.constant 32 : i32
    %shuffleResult, %valid = gpu.shuffle xor %arg0, %c32_i32, %c64_i32 : i32
    return %shuffleResult, %valid : i32, i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg2: !transform.any_op):
      %6 = "transform.structured.match"(%arg2) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%6) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.gpu.gpu_shuffle_to_amdgpu"() <{chipset = "gfx950"}> : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
  "func.func"() <{function_type = (i32) -> (i32, i1), sym_name = "gpu_shuffle_swizzle"}> ({
  ^bb0(%arg1: i32):
    %3 = "arith.constant"() <{value = 64 : i32}> : () -> i32
    %4 = "arith.constant"() <{value = 23 : i32}> : () -> i32
    %5:2 = "gpu.shuffle"(%arg1, %4, %3) <{mode = #gpu<shuffle_mode xor>}> : (i32, i32, i32) -> (i32, i1)
    "func.return"(%5#0, %5#1) : (i32, i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (i32, i1), sym_name = "gpu_shuffle_permlane_swap"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.constant"() <{value = 64 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 32 : i32}> : () -> i32
    %2:2 = "gpu.shuffle"(%arg0, %1, %0) <{mode = #gpu<shuffle_mode xor>}> : (i32, i32, i32) -> (i32, i1)
    "func.return"(%2#0, %2#1) : (i32, i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept apply_patterns_gpu_gpu_shuffle_to_amdgpu_cover_0 {
            input: r#""builtin.module"() ({
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg2: !transform.any_op):
      %6 = "transform.structured.match"(%arg2) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%6) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.gpu.gpu_shuffle_to_amdgpu"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
  "func.func"() <{function_type = (i32) -> (i32, i1), sym_name = "gpu_shuffle_swizzle"}> ({
  ^bb0(%arg1: i32):
    %3 = "arith.constant"() <{value = 64 : i32}> : () -> i32
    %4 = "arith.constant"() <{value = 23 : i32}> : () -> i32
    %5:2 = "gpu.shuffle"(%arg1, %4, %3) <{mode = #gpu<shuffle_mode xor>}> : (i32, i32, i32) -> (i32, i1)
    "func.return"(%5#0, %5#1) : (i32, i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (i32, i1), sym_name = "gpu_shuffle_permlane_swap"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.constant"() <{value = 64 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 32 : i32}> : () -> i32
    %2:2 = "gpu.shuffle"(%arg0, %1, %0) <{mode = #gpu<shuffle_mode xor>}> : (i32, i32, i32) -> (i32, i1)
    "func.return"(%2#0, %2#1) : (i32, i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %0 {
        transform.apply_patterns.gpu.gpu_shuffle_to_amdgpu
      } : !transform.any_op
      transform.yield 
    }
  }
  func.func @gpu_shuffle_swizzle(%arg0: i32) -> (i32, i1) {
    %c64_i32 = arith.constant 64 : i32
    %c23_i32 = arith.constant 23 : i32
    %shuffleResult, %valid = gpu.shuffle xor %arg0, %c23_i32, %c64_i32 : i32
    return %shuffleResult, %valid : i32, i1
  }
  func.func @gpu_shuffle_permlane_swap(%arg0: i32) -> (i32, i1) {
    %c64_i32 = arith.constant 64 : i32
    %c32_i32 = arith.constant 32 : i32
    %shuffleResult, %valid = gpu.shuffle xor %arg0, %c32_i32, %c64_i32 : i32
    return %shuffleResult, %valid : i32, i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg2: !transform.any_op):
      %6 = "transform.structured.match"(%arg2) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%6) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.gpu.gpu_shuffle_to_amdgpu"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
  "func.func"() <{function_type = (i32) -> (i32, i1), sym_name = "gpu_shuffle_swizzle"}> ({
  ^bb0(%arg1: i32):
    %3 = "arith.constant"() <{value = 64 : i32}> : () -> i32
    %4 = "arith.constant"() <{value = 23 : i32}> : () -> i32
    %5:2 = "gpu.shuffle"(%arg1, %4, %3) <{mode = #gpu<shuffle_mode xor>}> : (i32, i32, i32) -> (i32, i1)
    "func.return"(%5#0, %5#1) : (i32, i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (i32, i1), sym_name = "gpu_shuffle_permlane_swap"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.constant"() <{value = 64 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 32 : i32}> : () -> i32
    %2:2 = "gpu.shuffle"(%arg0, %1, %0) <{mode = #gpu<shuffle_mode xor>}> : (i32, i32, i32) -> (i32, i1)
    "func.return"(%2#0, %2#1) : (i32, i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
