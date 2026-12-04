#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collect a set of patterns that fold elementwise op on vectors to the vector
/// dialect.
#[mlir::op(
    "transform.apply_patterns.vector.elementwise_to_vector",
    format = "attr-dict"
)]
pub struct ApplyFoldElementwiseToVectorPatternsOp<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_vector_elementwise_to_vector_accept_0 {
            input: r#"func.func @arith_to_outerproduct_scalable_i32(%lhs: vector<[4]xi32>, %rhs: vector<[4]xi32>) -> vector<[4]x[4]xi32> {
  %lhsBcast = vector.broadcast %lhs : vector<[4]xi32> to vector<[4]x[4]xi32>
  %lhsT = vector.transpose %lhsBcast, [1, 0] : vector<[4]x[4]xi32> to vector<[4]x[4]xi32>
  %rhsBcast = vector.broadcast %rhs : vector<[4]xi32> to vector<[4]x[4]xi32>
  %mul = arith.muli %lhsT, %rhsBcast : vector<[4]x[4]xi32>
  return %mul: vector<[4]x[4]xi32>
}

func.func @arith_to_outerproduct_trans_rhs_f32(%lhs: vector<16xf32>, %rhs: vector<8xf32>) -> vector<8x16xf32> {
  %rhsBcast = vector.broadcast %rhs : vector<8xf32> to vector<16x8xf32>
  %rhsT = vector.transpose %rhsBcast, [1, 0] : vector<16x8xf32> to vector<8x16xf32>
  %lhsBcast = vector.broadcast %lhs : vector<16xf32> to vector<8x16xf32>
  %mul = arith.mulf %lhsBcast, %rhsT : vector<8x16xf32>
  return %mul: vector<8x16xf32>
}

func.func @negative_non_vector_type(%lhs: f32, %rhs: f32) -> f32 {
  %mul = arith.mulf %lhs, %rhs : f32
  return %mul: f32
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%module_op: !transform.any_op {transform.readonly}) {
    %func = transform.structured.match ops{["func.func"]} in %module_op : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %func {
      transform.apply_patterns.vector.elementwise_to_vector
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @arith_to_outerproduct_scalable_i32(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>) -> vector<[4]x[4]xi32> {
    %0 = vector.broadcast %arg0 : vector<[4]xi32> to vector<[4]x[4]xi32>
    %1 = vector.transpose %0, [1, 0] : vector<[4]x[4]xi32> to vector<[4]x[4]xi32>
    %2 = vector.broadcast %arg1 : vector<[4]xi32> to vector<[4]x[4]xi32>
    %3 = arith.muli %1, %2 : vector<[4]x[4]xi32>
    return %3 : vector<[4]x[4]xi32>
  }
  func.func @arith_to_outerproduct_trans_rhs_f32(%arg0: vector<16xf32>, %arg1: vector<8xf32>) -> vector<8x16xf32> {
    %0 = vector.broadcast %arg1 : vector<8xf32> to vector<16x8xf32>
    %1 = vector.transpose %0, [1, 0] : vector<16x8xf32> to vector<8x16xf32>
    %2 = vector.broadcast %arg0 : vector<16xf32> to vector<8x16xf32>
    %3 = arith.mulf %2, %1 : vector<8x16xf32>
    return %3 : vector<8x16xf32>
  }
  func.func @negative_non_vector_type(%arg0: f32, %arg1: f32) -> f32 {
    %0 = arith.mulf %arg0, %arg1 : f32
    return %0 : f32
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %0 {
        transform.apply_patterns.vector.elementwise_to_vector
      } : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]x[4]xi32>, sym_name = "arith_to_outerproduct_scalable_i32"}> ({
  ^bb0(%arg5: vector<[4]xi32>, %arg6: vector<[4]xi32>):
    %6 = "vector.broadcast"(%arg5) : (vector<[4]xi32>) -> vector<[4]x[4]xi32>
    %7 = "vector.transpose"(%6) <{permutation = array<i64: 1, 0>}> : (vector<[4]x[4]xi32>) -> vector<[4]x[4]xi32>
    %8 = "vector.broadcast"(%arg6) : (vector<[4]xi32>) -> vector<[4]x[4]xi32>
    %9 = "arith.muli"(%7, %8) <{overflowFlags = #arith.overflow<none>}> : (vector<[4]x[4]xi32>, vector<[4]x[4]xi32>) -> vector<[4]x[4]xi32>
    "func.return"(%9) : (vector<[4]x[4]xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<16xf32>, vector<8xf32>) -> vector<8x16xf32>, sym_name = "arith_to_outerproduct_trans_rhs_f32"}> ({
  ^bb0(%arg3: vector<16xf32>, %arg4: vector<8xf32>):
    %2 = "vector.broadcast"(%arg4) : (vector<8xf32>) -> vector<16x8xf32>
    %3 = "vector.transpose"(%2) <{permutation = array<i64: 1, 0>}> : (vector<16x8xf32>) -> vector<8x16xf32>
    %4 = "vector.broadcast"(%arg3) : (vector<16xf32>) -> vector<8x16xf32>
    %5 = "arith.mulf"(%4, %3) <{fastmath = #arith.fastmath<none>}> : (vector<8x16xf32>, vector<8x16xf32>) -> vector<8x16xf32>
    "func.return"(%5) : (vector<8x16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> f32, sym_name = "negative_non_vector_type"}> ({
  ^bb0(%arg1: f32, %arg2: f32):
    %1 = "arith.mulf"(%arg1, %arg2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.vector.elementwise_to_vector"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}
