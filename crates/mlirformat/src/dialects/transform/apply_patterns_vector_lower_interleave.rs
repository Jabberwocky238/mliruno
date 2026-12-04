#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector interleave operations should be lowered to
/// finer-grained vector primitives.
///
/// This is usally a late step that is run after bufferization as part of the
/// process of lowering to e.g. LLVM or NVVM.
#[mlir::op(
    "transform.apply_patterns.vector.lower_interleave",
    format = "attr-dict"
)]
pub struct ApplyLowerInterleavePatternsOp<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_vector_lower_interleave_accept_0 {
            input: r#"func.func @vector_interleave_2d(%a: vector<2x3xi8>, %b: vector<2x3xi8>) -> vector<2x6xi8> {
  %0 = vector.interleave %a, %b : vector<2x3xi8> -> vector<2x6xi8>
  return %0 : vector<2x6xi8>
}

func.func @vector_interleave_2d_scalable(%a: vector<2x[8]xi16>, %b: vector<2x[8]xi16>) -> vector<2x[16]xi16> {
  %0 = vector.interleave %a, %b : vector<2x[8]xi16> -> vector<2x[16]xi16>
  return %0 : vector<2x[16]xi16>
}

func.func @vector_interleave_4d(%a: vector<1x2x3x4xi64>, %b: vector<1x2x3x4xi64>) -> vector<1x2x3x8xi64>
{
  %0 = vector.interleave %a, %b : vector<1x2x3x4xi64> -> vector<1x2x3x8xi64>
  return %0 : vector<1x2x3x8xi64>
}

func.func @vector_interleave_nd_with_scalable_dim(
  %a: vector<1x3x[2]x2x3x4xf16>, %b: vector<1x3x[2]x2x3x4xf16>) -> vector<1x3x[2]x2x3x8xf16> {
  %0 = vector.interleave %a, %b : vector<1x3x[2]x2x3x4xf16> -> vector<1x3x[2]x2x3x8xf16>
  return %0 : vector<1x3x[2]x2x3x8xf16>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%module_op: !transform.any_op {transform.readonly}) {
    %f = transform.structured.match ops{["func.func"]} in %module_op
      : (!transform.any_op) -> !transform.any_op

    transform.apply_patterns to %f {
      transform.apply_patterns.vector.lower_interleave
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @vector_interleave_2d(%arg0: vector<2x3xi8>, %arg1: vector<2x3xi8>) -> vector<2x6xi8> {
    %0 = vector.interleave %arg0, %arg1 : vector<2x3xi8> -> vector<2x6xi8>
    return %0 : vector<2x6xi8>
  }
  func.func @vector_interleave_2d_scalable(%arg0: vector<2x[8]xi16>, %arg1: vector<2x[8]xi16>) -> vector<2x[16]xi16> {
    %0 = vector.interleave %arg0, %arg1 : vector<2x[8]xi16> -> vector<2x[16]xi16>
    return %0 : vector<2x[16]xi16>
  }
  func.func @vector_interleave_4d(%arg0: vector<1x2x3x4xi64>, %arg1: vector<1x2x3x4xi64>) -> vector<1x2x3x8xi64> {
    %0 = vector.interleave %arg0, %arg1 : vector<1x2x3x4xi64> -> vector<1x2x3x8xi64>
    return %0 : vector<1x2x3x8xi64>
  }
  func.func @vector_interleave_nd_with_scalable_dim(%arg0: vector<1x3x[2]x2x3x4xf16>, %arg1: vector<1x3x[2]x2x3x4xf16>) -> vector<1x3x[2]x2x3x8xf16> {
    %0 = vector.interleave %arg0, %arg1 : vector<1x3x[2]x2x3x4xf16> -> vector<1x3x[2]x2x3x8xf16>
    return %0 : vector<1x3x[2]x2x3x8xf16>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %0 {
        transform.apply_patterns.vector.lower_interleave
      } : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2x3xi8>, vector<2x3xi8>) -> vector<2x6xi8>, sym_name = "vector_interleave_2d"}> ({
  ^bb0(%arg7: vector<2x3xi8>, %arg8: vector<2x3xi8>):
    %4 = "vector.interleave"(%arg7, %arg8) : (vector<2x3xi8>, vector<2x3xi8>) -> vector<2x6xi8>
    "func.return"(%4) : (vector<2x6xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2x[8]xi16>, vector<2x[8]xi16>) -> vector<2x[16]xi16>, sym_name = "vector_interleave_2d_scalable"}> ({
  ^bb0(%arg5: vector<2x[8]xi16>, %arg6: vector<2x[8]xi16>):
    %3 = "vector.interleave"(%arg5, %arg6) : (vector<2x[8]xi16>, vector<2x[8]xi16>) -> vector<2x[16]xi16>
    "func.return"(%3) : (vector<2x[16]xi16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1x2x3x4xi64>, vector<1x2x3x4xi64>) -> vector<1x2x3x8xi64>, sym_name = "vector_interleave_4d"}> ({
  ^bb0(%arg3: vector<1x2x3x4xi64>, %arg4: vector<1x2x3x4xi64>):
    %2 = "vector.interleave"(%arg3, %arg4) : (vector<1x2x3x4xi64>, vector<1x2x3x4xi64>) -> vector<1x2x3x8xi64>
    "func.return"(%2) : (vector<1x2x3x8xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1x3x[2]x2x3x4xf16>, vector<1x3x[2]x2x3x4xf16>) -> vector<1x3x[2]x2x3x8xf16>, sym_name = "vector_interleave_nd_with_scalable_dim"}> ({
  ^bb0(%arg1: vector<1x3x[2]x2x3x4xf16>, %arg2: vector<1x3x[2]x2x3x4xf16>):
    %1 = "vector.interleave"(%arg1, %arg2) : (vector<1x3x[2]x2x3x4xf16>, vector<1x3x[2]x2x3x4xf16>) -> vector<1x3x[2]x2x3x8xf16>
    "func.return"(%1) : (vector<1x3x[2]x2x3x8xf16>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.vector.lower_interleave"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept apply_patterns_vector_lower_interleave_accept_1 {
            input: r#"func.func @vector_deinterleave_2d(%a: vector<2x8xi32>) -> (vector<2x4xi32>, vector<2x4xi32>) {
  %0, %1 = vector.deinterleave %a : vector<2x8xi32> -> vector<2x4xi32>
  return %0, %1 : vector<2x4xi32>, vector<2x4xi32>
}

func.func @vector_deinterleave_2d_scalable(%a: vector<2x[8]xi32>) -> (vector<2x[4]xi32>, vector<2x[4]xi32>) {
  %0, %1 = vector.deinterleave %a : vector<2x[8]xi32> -> vector<2x[4]xi32>
  return %0, %1 : vector<2x[4]xi32>, vector<2x[4]xi32>
}

func.func @vector_deinterleave_4d(%a: vector<1x2x3x8xi64>) -> (vector<1x2x3x4xi64>, vector<1x2x3x4xi64>) {
    %0, %1 = vector.deinterleave %a : vector<1x2x3x8xi64> -> vector<1x2x3x4xi64>
    return %0, %1 : vector<1x2x3x4xi64>, vector<1x2x3x4xi64>
}

func.func @vector_deinterleave_nd_with_scalable_dim(
  %a: vector<1x3x[2]x2x3x8xf16>) -> (vector<1x3x[2]x2x3x4xf16>, vector<1x3x[2]x2x3x4xf16>) {
  %0, %1 = vector.deinterleave %a: vector<1x3x[2]x2x3x8xf16> -> vector<1x3x[2]x2x3x4xf16>
  return %0, %1 : vector<1x3x[2]x2x3x4xf16>, vector<1x3x[2]x2x3x4xf16>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%module_op: !transform.any_op {transform.readonly}) {
    %f = transform.structured.match ops{["func.func"]} in %module_op
      : (!transform.any_op) -> !transform.any_op

    transform.apply_patterns to %f {
      transform.apply_patterns.vector.lower_interleave
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @vector_deinterleave_2d(%arg0: vector<2x8xi32>) -> (vector<2x4xi32>, vector<2x4xi32>) {
    %res1, %res2 = vector.deinterleave %arg0 : vector<2x8xi32> -> vector<2x4xi32>
    return %res1, %res2 : vector<2x4xi32>, vector<2x4xi32>
  }
  func.func @vector_deinterleave_2d_scalable(%arg0: vector<2x[8]xi32>) -> (vector<2x[4]xi32>, vector<2x[4]xi32>) {
    %res1, %res2 = vector.deinterleave %arg0 : vector<2x[8]xi32> -> vector<2x[4]xi32>
    return %res1, %res2 : vector<2x[4]xi32>, vector<2x[4]xi32>
  }
  func.func @vector_deinterleave_4d(%arg0: vector<1x2x3x8xi64>) -> (vector<1x2x3x4xi64>, vector<1x2x3x4xi64>) {
    %res1, %res2 = vector.deinterleave %arg0 : vector<1x2x3x8xi64> -> vector<1x2x3x4xi64>
    return %res1, %res2 : vector<1x2x3x4xi64>, vector<1x2x3x4xi64>
  }
  func.func @vector_deinterleave_nd_with_scalable_dim(%arg0: vector<1x3x[2]x2x3x8xf16>) -> (vector<1x3x[2]x2x3x4xf16>, vector<1x3x[2]x2x3x4xf16>) {
    %res1, %res2 = vector.deinterleave %arg0 : vector<1x3x[2]x2x3x8xf16> -> vector<1x3x[2]x2x3x4xf16>
    return %res1, %res2 : vector<1x3x[2]x2x3x4xf16>, vector<1x3x[2]x2x3x4xf16>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %0 {
        transform.apply_patterns.vector.lower_interleave
      } : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2x8xi32>) -> (vector<2x4xi32>, vector<2x4xi32>), sym_name = "vector_deinterleave_2d"}> ({
  ^bb0(%arg4: vector<2x8xi32>):
    %4:2 = "vector.deinterleave"(%arg4) : (vector<2x8xi32>) -> (vector<2x4xi32>, vector<2x4xi32>)
    "func.return"(%4#0, %4#1) : (vector<2x4xi32>, vector<2x4xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2x[8]xi32>) -> (vector<2x[4]xi32>, vector<2x[4]xi32>), sym_name = "vector_deinterleave_2d_scalable"}> ({
  ^bb0(%arg3: vector<2x[8]xi32>):
    %3:2 = "vector.deinterleave"(%arg3) : (vector<2x[8]xi32>) -> (vector<2x[4]xi32>, vector<2x[4]xi32>)
    "func.return"(%3#0, %3#1) : (vector<2x[4]xi32>, vector<2x[4]xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1x2x3x8xi64>) -> (vector<1x2x3x4xi64>, vector<1x2x3x4xi64>), sym_name = "vector_deinterleave_4d"}> ({
  ^bb0(%arg2: vector<1x2x3x8xi64>):
    %2:2 = "vector.deinterleave"(%arg2) : (vector<1x2x3x8xi64>) -> (vector<1x2x3x4xi64>, vector<1x2x3x4xi64>)
    "func.return"(%2#0, %2#1) : (vector<1x2x3x4xi64>, vector<1x2x3x4xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1x3x[2]x2x3x8xf16>) -> (vector<1x3x[2]x2x3x4xf16>, vector<1x3x[2]x2x3x4xf16>), sym_name = "vector_deinterleave_nd_with_scalable_dim"}> ({
  ^bb0(%arg1: vector<1x3x[2]x2x3x8xf16>):
    %1:2 = "vector.deinterleave"(%arg1) : (vector<1x3x[2]x2x3x8xf16>) -> (vector<1x3x[2]x2x3x4xf16>, vector<1x3x[2]x2x3x4xf16>)
    "func.return"(%1#0, %1#1) : (vector<1x3x[2]x2x3x4xf16>, vector<1x3x[2]x2x3x4xf16>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.vector.lower_interleave"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}
