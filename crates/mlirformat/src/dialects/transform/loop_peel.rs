#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.loop.peel`: Peels the first or last iteration of the loop
///
/// Rewrite the given loop with a main loop and a partial (first or last) loop.
/// When the `peelFront` option is set to true, the first iteration is peeled off.
/// Otherwise, updates the given loop so that its step evenly divides its range and puts
/// the remaining iteration into a separate loop or a conditional.
///
/// In the absence of sufficient static information, this op may peel a loop,
/// even if the step always divides the range evenly at runtime.
///
/// #### Return modes
///
/// This operation ignores non-scf::ForOp ops and drops them in the return.
/// The op returns two loops, the peeled loop which has trip count divisible
/// by the step, and the remainder loop.
///
/// When `peelFront` is true, the first result (remainder loop) executes all
/// but the first iteration of the target loop. The second result (peeled
/// loop) corresponds to the first iteration of the loop which can be
/// canonicalized away in the following optimizations.
///
/// When `peelFront` is false, the first result (peeled loop) is the portion
/// of the target loop with the highest upper bound that is divisible by the
/// step. The second result (remainder loop) contains the remaining iterations.
///
/// Note that even though the Payload IR modification may be performed
/// in-place, this operation consumes the operand handle and produces a new one.
///
/// #### Return Modes
///
/// Produces a definite failure if peeling fails.
#[mlir::op(
    "transform.loop.peel",
    format = "$target attr-dict `:` functional-type($target, $peeled_loop $remainder_loop)",
    results(
        peeled_loop,
        remainder_loop
    ),
    types("target" = Tp::Dialect("transform.op"))
)]
pub struct LoopPeelOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(default = "false")]
    pub peel_front: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub fail_if_already_divisible: Option<Attribute<'a>>,
    #[dtype(strip = "transform.op")]
    pub target_ty: Type<'a>,
    pub peeled_loop: Type<'a>,
    pub remainder_loop: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept loop_peel_accept_0 {
            input: r#"func.func @fuse_unary(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>) -> tensor<?x?xf32> {

  %0 = linalg.exp ins(%arg0 : tensor<?x?xf32>)
                             outs(%arg1: tensor<?x?xf32>) -> tensor<?x?xf32>
  %1 = linalg.add ins(%0, %arg0 : tensor<?x?xf32>, tensor<?x?xf32>)
                             outs(%arg1: tensor<?x?xf32>) -> tensor<?x?xf32>
  return %1 : tensor<?x?xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.add"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1, %loops:2 = transform.structured.fuse %0 tile_sizes [32, 32] interchange [0, 1]
      : (!transform.any_op) -> (!transform.any_op, !transform.op<"scf.for">, !transform.any_op)
    transform.loop.peel %loops#0 : (!transform.op<"scf.for">) -> (!transform.any_op, !transform.any_op)
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @fuse_unary(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.exp ins(%arg0 : tensor<?x?xf32>) outs(%arg1 : tensor<?x?xf32>) -> tensor<?x?xf32>
    %1 = linalg.add ins(%0, %arg0 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg1 : tensor<?x?xf32>) -> tensor<?x?xf32>
    return %1 : tensor<?x?xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.add"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %transformed, %loops:2 = transform.structured.fuse %0 tile_sizes [32, 32] interchange [0, 1] : (!transform.any_op) -> (!transform.any_op, !transform.op<"scf.for">, !transform.any_op)
      %peeled_loop, %remainder_loop = transform.loop.peel %loops#0 : (!transform.op<"scf.for">) -> (!transform.any_op, !transform.any_op)
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "fuse_unary"}> ({
  ^bb0(%arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>):
    %3 = "linalg.exp"(%arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32):
      %6 = "math.exp"(%arg6) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%6) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %4 = "linalg.add"(%3, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %5 = "arith.addf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%4) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.add"]}> : (!transform.any_op) -> !transform.any_op
      %1:3 = "transform.structured.fuse"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_tile_interchange = array<i64: 0, 1>, static_tile_sizes = array<i64: 32, 32>}> : (!transform.any_op) -> (!transform.any_op, !transform.op<"scf.for">, !transform.any_op)
      %2:2 = "transform.loop.peel"(%1#1) <{fail_if_already_divisible = false, peel_front = false}> : (!transform.op<"scf.for">) -> (!transform.any_op, !transform.any_op)
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept loop_peel_accept_1 {
            input: r#"func.func @matmul(%A: tensor<1024x512xf32>,
                  %B: tensor<512x2000xf32>,
                  %C: tensor<1024x2000xf32>) -> tensor<1024x2000xf32> {






  %res = linalg.matmul ins(%A, %B: tensor<1024x512xf32>, tensor<512x2000xf32>)
            outs(%C: tensor<1024x2000xf32>) -> tensor<1024x2000xf32>
  return %res : tensor<1024x2000xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%root: !transform.any_op {transform.readonly}) {
    %matmul = transform.structured.match ops{["linalg.matmul"]} in %root : (!transform.any_op) -> !transform.any_op
    %_, %loop_1, %loop_2, %loop_3 =
      transform.structured.tile_using_for %matmul tile_sizes [8, [16], 1] : (!transform.any_op)
      -> (!transform.any_op, !transform.op<"scf.for">, !transform.op<"scf.for">,!transform.op<"scf.for">)

    %main_loop, %remainder_loop = transform.loop.peel %loop_2 : (!transform.op<"scf.for">) -> (!transform.op<"scf.for">, !transform.op<"scf.for">)

    %matmul_main = transform.structured.match ops{["linalg.matmul"]} in %main_loop : (!transform.op<"scf.for">) -> !transform.any_op
    transform.structured.vectorize %matmul_main vector_sizes [8, [16], 1] : !transform.any_op

    %matmul_remainder = transform.structured.match ops{["linalg.matmul"]} in %remainder_loop : (!transform.op<"scf.for">) -> !transform.any_op
    transform.structured.vectorize %matmul_remainder vector_sizes [8, [16], 1] : !transform.any_op

    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @matmul(%arg0: tensor<1024x512xf32>, %arg1: tensor<512x2000xf32>, %arg2: tensor<1024x2000xf32>) -> tensor<1024x2000xf32> {
    %0 = linalg.matmul ins(%arg0, %arg1 : tensor<1024x512xf32>, tensor<512x2000xf32>) outs(%arg2 : tensor<1024x2000xf32>) -> tensor<1024x2000xf32>
    return %0 : tensor<1024x2000xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %tiled_linalg_op, %loops:3 = transform.structured.tile_using_for %0 tile_sizes [8, [16], 1] : (!transform.any_op) -> (!transform.any_op, !transform.op<"scf.for">, !transform.op<"scf.for">, !transform.op<"scf.for">)
      %peeled_loop, %remainder_loop = transform.loop.peel %loops#1 : (!transform.op<"scf.for">) -> (!transform.op<"scf.for">, !transform.op<"scf.for">)
      %1 = transform.structured.match ops{["linalg.matmul"]} in %peeled_loop : (!transform.op<"scf.for">) -> !transform.any_op
      transform.structured.vectorize %1 vector_sizes [8, [16], 1] : !transform.any_op
      %2 = transform.structured.match ops{["linalg.matmul"]} in %remainder_loop : (!transform.op<"scf.for">) -> !transform.any_op
      transform.structured.vectorize %2 vector_sizes [8, [16], 1] : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1024x512xf32>, tensor<512x2000xf32>, tensor<1024x2000xf32>) -> tensor<1024x2000xf32>, sym_name = "matmul"}> ({
  ^bb0(%arg1: tensor<1024x512xf32>, %arg2: tensor<512x2000xf32>, %arg3: tensor<1024x2000xf32>):
    %5 = "linalg.matmul"(%arg1, %arg2, %arg3) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %6 = "arith.mulf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %7 = "arith.addf"(%arg6, %6) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%7) : (f32) -> ()
    }) : (tensor<1024x512xf32>, tensor<512x2000xf32>, tensor<1024x2000xf32>) -> tensor<1024x2000xf32>
    "func.return"(%5) : (tensor<1024x2000xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
      %1:4 = "transform.structured.tile_using_for"(%0) <{scalable_sizes = array<i1: false, true, false>, static_sizes = array<i64: 8, 16, 1>}> : (!transform.any_op) -> (!transform.any_op, !transform.op<"scf.for">, !transform.op<"scf.for">, !transform.op<"scf.for">)
      %2:2 = "transform.loop.peel"(%1#2) <{fail_if_already_divisible = false, peel_front = false}> : (!transform.op<"scf.for">) -> (!transform.op<"scf.for">, !transform.op<"scf.for">)
      %3 = "transform.structured.match"(%2#0) <{ops = ["linalg.matmul"]}> : (!transform.op<"scf.for">) -> !transform.any_op
      "transform.structured.vectorize"(%3) <{scalable_sizes = array<i1: false, true, false>, static_vector_sizes = array<i64: 8, 16, 1>}> : (!transform.any_op) -> ()
      %4 = "transform.structured.match"(%2#1) <{ops = ["linalg.matmul"]}> : (!transform.op<"scf.for">) -> !transform.any_op
      "transform.structured.vectorize"(%4) <{scalable_sizes = array<i1: false, true, false>, static_vector_sizes = array<i64: 8, 16, 1>}> : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}
