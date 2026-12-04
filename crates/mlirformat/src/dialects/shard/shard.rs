#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.shard`: Annotate on how a tensor is sharded across a shard.
///
/// The shard.shard operation is designed to specify and guide the sharding
///   behavior of a tensor value across a grid topology. This operation has two
///   operands and two optional attributes:
///
///   1. `input`: This operand represents the tensor value that needs to be
///   annotated for sharding.
///
///   2. `sharding`: This attribute is type of `ShardingType`, which is the core data
///   structure to represent distribution of a tensor on a shard. it is typically defined
///   by an `shard.sharding` operation.
///
///   3. `annotate_for_users`: A unit attribute addressing the scenario when a
///   tensor's sharding annotation differs based on its context of use (either as
///   a result or an operand). If specified, the sharding pertains to specific
///   users of the tensor value, indicating how it should be considered when used
///   as an operand in subsequent operations. If not, the sharding applies to the
///   operation that defines the tensor value.
///
///   Example:
/// ```text
/// func.func @only_result_annotated(%arg0 : tensor<4x8xf32>) -> () {
///     %sharding = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
///     %0 = shard.shard %arg0 to %sharding : tensor<4x8xf32>
///     ...
///   }
///
///   func.func @only_operand_annotated(%arg0 : tensor<4x8xf32>) -> () {
///     %sharding = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
///     %0 = shard.shard %arg0 to %sharding annotate_for_users : tensor<4x8xf32>
///     ...
///   }
///
///   func.func @two_operands_annotated(%arg0 : tensor<4x8xf32>, %arg1 : tensor<16x8xf32>) -> () {
///     %sharding = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
///     %0 = shard.shard %arg0 to %sharding annotate_for_users : tensor<4x8xf32>
///     %1 = shard.shard %arg1 to %sharding annotate_for_users : tensor<16x8xf32>
///     ...
///   }
///
///   // The first shard.shard op applies to %arg0, the second shard.shard op
///   // applies for the operand of op0, the third shard.shard op applies for the
///   // operand of op2
///   func.func @both_result_and_multi_operands_annotated(
///       %arg0 : tensor<4x8xf32>) -> () {
///     %sharding = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
///     %0 = shard.shard %arg0 to %sharding : tensor<4x8xf32>
///     %sharding1 = shard.sharding @grid0 split_axes = [[1]] : !shard.sharding
///     %1 = shard.shard %0 to %sharding1 annotate_for_users : tensor<4x8xf32>
///     %sharding2 = shard.sharding @grid0 split_axes = [[2]] : !shard.sharding
///     %2 = shard.shard %0 to %sharding2 annotate_for_users : tensor<4x8xf32>
///     "op0"(%1) : ...
///     "op1"(%2) : ...
///     ...
///   }
/// ```
///
///   The following usages are undefined:
/// ```text
///   func.func @annotate_on_same_result_with_different_sharding(
///       %arg0 : tensor<4x8xf32>) -> () {
///     %sharding1 = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
///     %sharding2 = shard.sharding @grid0 split_axes = [[1]] : !shard.sharding
///     %0 = shard.shard %arg0 to $sharding1 : tensor<4x8xf32>
///     %1 = shard.shard %0 to sharding2 : tensor<4x8xf32>
///     ...
///   }
///
///   func.func @annotate_on_same_result_same_value_with_different_sharding(
///       %arg0 : tensor<4x8xf32>) -> () {
///     %sharding1 = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
///     %sharding2 = shard.sharding @grid0 split_axes = [[1]] : !shard.sharding
///     %0 = shard.shard %arg0 to %sharding1 : tensor<4x8xf32>
///     %1 = shard.shard %arg0 to %sharding2 : tensor<4x8xf32>
///     ...
///   }
///
///   func.func @annotate_on_same_operand_with_different_sharding(
///       %arg0 : tensor<4x8xf32>) -> () {
///     %sharding1 = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
///     %sharding2 = shard.sharding @grid0 split_axes = [[1]] : !shard.sharding
///     %0 = shard.shard %arg0 to %sharding1 annotate_for_users : tensor<4x8xf32>
///     %1 = shard.shard %0 to %sharding2 annotate_for_users : tensor<4x8xf32>
///     ...
///   }
///
///   func.func @result_annotated_after_operand(
///       %arg0 : tensor<4x8xf32>) -> () {
///     %sharding1 = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
///     %sharding2 = shard.sharding @grid0 split_axes = [[1]] : !shard.sharding
///     %0 = shard.shard %arg0 to %sharding1 annotate_for_users : tensor<4x8xf32>
///     %1 = shard.shard %0 to %sharding2 : tensor<4x8xf32>
///     ...
///   }
/// ```
#[mlir::op(
    "shard.shard",
    asm_name = "sharding_annotated",
    format = "$src `to` $sharding (`annotate_for_users` $annotate_for_users^)? attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("annotate_for_users" = C::Unit),
    kinds(
        operands = [
            K::Tensor,
            K::Any
        ],
        results = [K::Tensor]
    ),
    types(
        "src" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "sharding" = Tp::Dialect("shard.sharding"),
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    ),
    matches("all of {result, src} have same type" = Same(
        What::Type,
        &[
            "result",
            "src"
        ]
    ))
)]
pub struct ShardOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    #[slot(sharding_ty)]
    pub sharding: ValueId,
    pub annotate_for_users: bool,
    #[dtype(is = "!shard.sharding")]
    pub sharding_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept shard_accept_0 {
            input: r#"shard.grid @grid4x4(shape = 4x4)

func.func @test_partition_constant() ->(tensor<1024x1024xf32>)attributes{llvm.emit_c_interface} {
  %cst = arith.constant dense<0.000000e+00> : tensor<1024x1024xf32>
  %sharding_1 = shard.sharding @grid4x4 split_axes = [[0]] : !shard.sharding
  %sharded_1 = shard.shard %cst to %sharding_1 : tensor<1024x1024xf32>
  %ci = arith.constant 434 : i32
  %sharded_r = shard.shard %sharded_1 to %sharding_1 annotate_for_users : tensor<1024x1024xf32>
  return %sharded_r : tensor<1024x1024xf32>
}
"#,
            custom: r#"module {
  shard.grid @grid4x4(shape = 4x4)
  func.func @test_partition_constant() -> tensor<1024x1024xf32> attributes {llvm.emit_c_interface} {
    %cst = arith.constant dense<0.000000e+00> : tensor<1024x1024xf32>
    %sharding = shard.sharding @grid4x4 split_axes = [[0]] : !shard.sharding
    %sharding_annotated = shard.shard %cst to %sharding : tensor<1024x1024xf32>
    %c434_i32 = arith.constant 434 : i32
    %sharding_annotated_0 = shard.shard %sharding_annotated to %sharding annotate_for_users : tensor<1024x1024xf32>
    return %sharding_annotated_0 : tensor<1024x1024xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 4, 4>, sym_name = "grid4x4"}> : () -> ()
  "func.func"() <{function_type = () -> tensor<1024x1024xf32>, sym_name = "test_partition_constant"}> ({
    %0 = "arith.constant"() <{value = dense<0.000000e+00> : tensor<1024x1024xf32>}> : () -> tensor<1024x1024xf32>
    %1 = "shard.sharding"() <{grid = @grid4x4, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %2 = "shard.shard"(%0, %1) : (tensor<1024x1024xf32>, !shard.sharding) -> tensor<1024x1024xf32>
    %3 = "arith.constant"() <{value = 434 : i32}> : () -> i32
    %4 = "shard.shard"(%2, %1) <{annotate_for_users}> : (tensor<1024x1024xf32>, !shard.sharding) -> tensor<1024x1024xf32>
    "func.return"(%4) : (tensor<1024x1024xf32>) -> ()
  }) {llvm.emit_c_interface} : () -> ()
}) : () -> ()

"#,
        }
        accept shard_accept_1 {
            input: r#"shard.grid @grid_2(shape = 2)

func.func @matmul_shard_prallel_axis(
  %arg0 : tensor<2x3xf32>,
  %arg1 : tensor<3x2xf32>,
  %out_dps: tensor<2x2xf32>
) -> tensor<2x2xf32> {
  %sarg0_sharded = shard.sharding @grid_2 split_axes = [[0]] : !shard.sharding
  %arg0_sharded = shard.shard %arg0 to %sarg0_sharded : tensor<2x3xf32>

  %res = linalg.matmul ins(%arg0_sharded, %arg1 : tensor<2x3xf32>, tensor<3x2xf32>)
    outs(%out_dps : tensor<2x2xf32>) -> tensor<2x2xf32>

  %sres_sharded = shard.sharding @grid_2 split_axes = [[]] : !shard.sharding
  %res_sharded = shard.shard %res to %sres_sharded annotate_for_users : tensor<2x2xf32>

  return %res_sharded : tensor<2x2xf32>
}
"#,
            custom: r#"module {
  shard.grid @grid_2(shape = 2)
  func.func @matmul_shard_prallel_axis(%arg0: tensor<2x3xf32>, %arg1: tensor<3x2xf32>, %arg2: tensor<2x2xf32>) -> tensor<2x2xf32> {
    %sharding = shard.sharding @grid_2 split_axes = [[0]] : !shard.sharding
    %sharding_annotated = shard.shard %arg0 to %sharding : tensor<2x3xf32>
    %0 = linalg.matmul ins(%sharding_annotated, %arg1 : tensor<2x3xf32>, tensor<3x2xf32>) outs(%arg2 : tensor<2x2xf32>) -> tensor<2x2xf32>
    %sharding_0 = shard.sharding @grid_2 split_axes = [[]] : !shard.sharding
    %sharding_annotated_1 = shard.shard %0 to %sharding_0 annotate_for_users : tensor<2x2xf32>
    return %sharding_annotated_1 : tensor<2x2xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2>, sym_name = "grid_2"}> : () -> ()
  "func.func"() <{function_type = (tensor<2x3xf32>, tensor<3x2xf32>, tensor<2x2xf32>) -> tensor<2x2xf32>, sym_name = "matmul_shard_prallel_axis"}> ({
  ^bb0(%arg0: tensor<2x3xf32>, %arg1: tensor<3x2xf32>, %arg2: tensor<2x2xf32>):
    %0 = "shard.sharding"() <{grid = @grid_2, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %1 = "shard.shard"(%arg0, %0) : (tensor<2x3xf32>, !shard.sharding) -> tensor<2x3xf32>
    %2 = "linalg.matmul"(%1, %arg1, %arg2) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %5 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %6 = "arith.addf"(%arg5, %5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%6) : (f32) -> ()
    }) : (tensor<2x3xf32>, tensor<3x2xf32>, tensor<2x2xf32>) -> tensor<2x2xf32>
    %3 = "shard.sharding"() <{grid = @grid_2, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %4 = "shard.shard"(%2, %3) <{annotate_for_users}> : (tensor<2x2xf32>, !shard.sharding) -> tensor<2x2xf32>
    "func.return"(%4) : (tensor<2x2xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shard_accept_2 {
            input: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
module {
  shard.grid @grid(shape = 1) {sym_visibility = "private"}
  func.func @test_forward() -> tensor<6x6xi32> {
    %c1_i32 = arith.constant 1 : i32
    %0 = tensor.empty() : tensor<6x6xi32>
    %sharding = shard.sharding @grid split_axes = [[0]] : !shard.sharding
    %sharded = shard.shard %0 to %sharding : tensor<6x6xi32>
    %1 = linalg.fill ins(%c1_i32 : i32) outs(%sharded : tensor<6x6xi32>) -> tensor<6x6xi32>
    %2 = tensor.empty() : tensor<6x6xi32>
    %3 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%1, %1
        : tensor<6x6xi32>, tensor<6x6xi32>) outs(%2 : tensor<6x6xi32>) {
    ^bb0(%in: i32, %in_2: i32, %out: i32):
      %9 = arith.addi %in, %in_2 : i32
      linalg.yield %9 : i32
    } -> tensor<6x6xi32>
    return %3 : tensor<6x6xi32>
  }
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
module {
  shard.grid @grid(shape = 1) {sym_visibility = "private"}
  func.func @test_forward() -> tensor<6x6xi32> {
    %c1_i32 = arith.constant 1 : i32
    %0 = tensor.empty() : tensor<6x6xi32>
    %sharding = shard.sharding @grid split_axes = [[0]] : !shard.sharding
    %sharding_annotated = shard.shard %0 to %sharding : tensor<6x6xi32>
    %1 = linalg.fill ins(%c1_i32 : i32) outs(%sharding_annotated : tensor<6x6xi32>) -> tensor<6x6xi32>
    %2 = tensor.empty() : tensor<6x6xi32>
    %3 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%1, %1 : tensor<6x6xi32>, tensor<6x6xi32>) outs(%2 : tensor<6x6xi32>) {
    ^bb0(%in: i32, %in_0: i32, %out: i32):
      %4 = arith.addi %in, %in_0 : i32
      linalg.yield %4 : i32
    } -> tensor<6x6xi32>
    return %3 : tensor<6x6xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 1>, sym_name = "grid"}> {sym_visibility = "private"} : () -> ()
  "func.func"() <{function_type = () -> tensor<6x6xi32>, sym_name = "test_forward"}> ({
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "tensor.empty"() : () -> tensor<6x6xi32>
    %2 = "shard.sharding"() <{grid = @grid, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %3 = "shard.shard"(%1, %2) : (tensor<6x6xi32>, !shard.sharding) -> tensor<6x6xi32>
    %4 = "linalg.fill"(%0, %3) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg3: i32, %arg4: i32):
      "linalg.yield"(%arg3) : (i32) -> ()
    }) : (i32, tensor<6x6xi32>) -> tensor<6x6xi32>
    %5 = "tensor.empty"() : () -> tensor<6x6xi32>
    %6 = "linalg.generic"(%4, %4, %5) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg0: i32, %arg1: i32, %arg2: i32):
      %7 = "arith.addi"(%arg0, %arg1) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%7) : (i32) -> ()
    }) : (tensor<6x6xi32>, tensor<6x6xi32>, tensor<6x6xi32>) -> tensor<6x6xi32>
    "func.return"(%6) : (tensor<6x6xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
