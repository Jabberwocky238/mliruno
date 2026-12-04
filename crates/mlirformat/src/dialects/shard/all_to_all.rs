#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.all_to_all`: All-to-all over a device grid.
///
/// Each participant logically splits its input along split_axis,
/// then scatters the resulting pieces across the group defined by `grid_axes`.
/// After receiving data pieces from other participants' scatters,
/// it concatenates them along concat_axis to produce the final result.
///
/// Example:
/// ```text
/// shard.grid @grid0(shape = 3)
/// ...
/// %1 = shard.all_to_all %0 on @grid0 grid_axes = [0]
///   split_axis = 0 concat_axis = 0
///   : tensor<3x2xi8> -> tensor<3x2xi8>
/// ```
/// Input:
/// ```text
///  device  device  device
///  (0)     (1)     (2)
/// +-------+-------+-------+  | split and concat along
/// | 11 12 | 21 22 | 31 32 |  | tensor axis 0
/// | 13 14 | 23 24 | 33 34 |  ↓
/// | 15 16 | 25 26 | 35 36 |
/// +-------+-------+-------+
/// ```
/// Result:
/// ```text
///  device  device  device
///  (0)     (1)     (2)
/// +-------+-------+-------+
/// | 11 12 | 13 14 | 15 16 |
/// | 21 22 | 23 24 | 25 26 |
/// | 31 32 | 33 34 | 35 36 |
/// +-------+-------+-------+
/// ```
#[mlir::op(
    "shard.all_to_all",
    asm_name = "all_to_all",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `split_axis` `=` $split_axis `concat_axis` `=` $concat_axis attr-dict `:` type($input) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultElementType,
        SameOperandsAndResultRank
    ),
    effects(),
    ods(
        "grid" = C::FlatSymbolRef,
        "grid_axes" = C::DenseArray {
            elem: Elem::Int(16),
            order: None,
            min: None
        },
        "split_axis" = C::Index,
        "concat_axis" = C::Index
    ),
    kinds(
        operands = [K::Tensor],
        results = [K::Tensor]
    ),
    types(
        "input" = Tp::And(&[
            Tp::Tensor,
            Tp::HasRank,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::And(&[
            Tp::Tensor,
            Tp::HasRank,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct AllToAllOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub grid_axes: Option<Attribute<'a>>,
    #[attr(int = "index")]
    pub split_axis: Attribute<'a>,
    #[attr(int = "index")]
    pub concat_axis: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept all_to_all_upstream {
            input: r#"shard.grid @grid0(shape = 2x2x4)
shard.grid @grid3(shape = ?x?)
shard.grid @grid4(shape = 3)
func.func @grid_shard_op_fully_replicated(%arg0 : tensor<4x8xf32>) -> tensor<4x8xf32> {
  %s = shard.sharding @grid0 split_axes = [[]] : !shard.sharding
  %0 = shard.shard %arg0 to %s : tensor<4x8xf32>
  return %0 : tensor<4x8xf32>
}
func.func @grid_shard_op_1st_dim(%arg0 : tensor<4x8xf32>) -> tensor<4x8xf32> {
  %s = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
  %0 = shard.shard %arg0 to %s : tensor<4x8xf32>
  return %0 : tensor<4x8xf32>
}
func.func @grid_shard_op_1st_and_3rd_dim(
    %arg0 : tensor<4x8x16xf32>) -> tensor<4x8x16xf32> {
  %s = shard.sharding @grid3 split_axes = [[0], [], [1]] : !shard.sharding
  %0 = shard.shard %arg0 to %s : tensor<4x8x16xf32>
  return %0 : tensor<4x8x16xf32>
}
func.func @grid_shard_op_two_users(%arg0 : tensor<4x8xf32>) ->
                                  (tensor<4x8xf32>, tensor<4x8xf32>) {
  %s0 = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
  %0 = shard.shard %arg0 to %s0 : tensor<4x8xf32>
  %s1 = shard.sharding @grid0 split_axes = [[1]] : !shard.sharding
  %1 = shard.shard %0 to %s1 annotate_for_users : tensor<4x8xf32>
  %s2 = shard.sharding @grid0 split_axes = [[2]] : !shard.sharding
  %2 = shard.shard %0 to %s2 annotate_for_users : tensor<4x8xf32>
  return %1, %2 : tensor<4x8xf32>, tensor<4x8xf32>
}
func.func @grid_shard_halo_sizes() -> () {
  return
}
func.func @grid_shard_shape() {
  %c3 = arith.constant 3 : index
  %s = shard.sharding @grid0 split_axes = [[]] : !shard.sharding
  return
}
func.func @all_reduce(
    %arg0 : tensor<3x4xf32>) -> tensor<3x4xf64> {
  %0 = shard.all_reduce %arg0 on @grid0 grid_axes = [1, 0] reduction = max
    : tensor<3x4xf32> -> tensor<3x4xf64>
  return %0 : tensor<3x4xf64>
}
func.func @all_gather(
    %arg0 : tensor<3x4xf32>) -> tensor<3x16xf32> {
  %0 = shard.all_gather %arg0 on @grid0 grid_axes = [2] gather_axis = 1
    : tensor<3x4xf32> -> tensor<3x16xf32>
  return %0 : tensor<3x16xf32>
}
func.func @all_gather_dynamic_dims_in_tensor(
    %arg0 : tensor<?xf32>) -> tensor<?xf32> {
  %0 = shard.all_slice %arg0 on @grid3 grid_axes = [0, 1] slice_axis = 0
    : tensor<?xf32> -> tensor<?xf32>
  return %0 : tensor<?xf32>
}
func.func @all_to_all(
    %arg0 : tensor<3x6xi8>) -> tensor<3x6xi8> {
  %0 = shard.all_to_all %arg0 on @grid4
    split_axis = 1 concat_axis = 0
    : tensor<3x6xi8> -> tensor<3x6xi8>
  return %0 : tensor<3x6xi8>
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x2x4)
  shard.grid @grid3(shape = ?x?)
  shard.grid @grid4(shape = 3)
  func.func @grid_shard_op_fully_replicated(%arg0: tensor<4x8xf32>) -> tensor<4x8xf32> {
    %sharding = shard.sharding @grid0 split_axes = [[]] : !shard.sharding
    %sharding_annotated = shard.shard %arg0 to %sharding : tensor<4x8xf32>
    return %sharding_annotated : tensor<4x8xf32>
  }
  func.func @grid_shard_op_1st_dim(%arg0: tensor<4x8xf32>) -> tensor<4x8xf32> {
    %sharding = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
    %sharding_annotated = shard.shard %arg0 to %sharding : tensor<4x8xf32>
    return %sharding_annotated : tensor<4x8xf32>
  }
  func.func @grid_shard_op_1st_and_3rd_dim(%arg0: tensor<4x8x16xf32>) -> tensor<4x8x16xf32> {
    %sharding = shard.sharding @grid3 split_axes = [[0], [], [1]] : !shard.sharding
    %sharding_annotated = shard.shard %arg0 to %sharding : tensor<4x8x16xf32>
    return %sharding_annotated : tensor<4x8x16xf32>
  }
  func.func @grid_shard_op_two_users(%arg0: tensor<4x8xf32>) -> (tensor<4x8xf32>, tensor<4x8xf32>) {
    %sharding = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
    %sharding_annotated = shard.shard %arg0 to %sharding : tensor<4x8xf32>
    %sharding_0 = shard.sharding @grid0 split_axes = [[1]] : !shard.sharding
    %sharding_annotated_1 = shard.shard %sharding_annotated to %sharding_0 annotate_for_users : tensor<4x8xf32>
    %sharding_2 = shard.sharding @grid0 split_axes = [[2]] : !shard.sharding
    %sharding_annotated_3 = shard.shard %sharding_annotated to %sharding_2 annotate_for_users : tensor<4x8xf32>
    return %sharding_annotated_1, %sharding_annotated_3 : tensor<4x8xf32>, tensor<4x8xf32>
  }
  func.func @grid_shard_halo_sizes() {
    return
  }
  func.func @grid_shard_shape() {
    %c3 = arith.constant 3 : index
    %sharding = shard.sharding @grid0 split_axes = [[]] : !shard.sharding
    return
  }
  func.func @all_reduce(%arg0: tensor<3x4xf32>) -> tensor<3x4xf64> {
    %all_reduce = shard.all_reduce %arg0 on @grid0 grid_axes = [1, 0] reduction = max : tensor<3x4xf32> -> tensor<3x4xf64>
    return %all_reduce : tensor<3x4xf64>
  }
  func.func @all_gather(%arg0: tensor<3x4xf32>) -> tensor<3x16xf32> {
    %all_gather = shard.all_gather %arg0 on @grid0 grid_axes = [2] gather_axis = 1 : tensor<3x4xf32> -> tensor<3x16xf32>
    return %all_gather : tensor<3x16xf32>
  }
  func.func @all_gather_dynamic_dims_in_tensor(%arg0: tensor<?xf32>) -> tensor<?xf32> {
    %all_slice = shard.all_slice %arg0 on @grid3 grid_axes = [0, 1] slice_axis = 0 : tensor<?xf32> -> tensor<?xf32>
    return %all_slice : tensor<?xf32>
  }
  func.func @all_to_all(%arg0: tensor<3x6xi8>) -> tensor<3x6xi8> {
    %all_to_all = shard.all_to_all %arg0 on @grid4 split_axis = 1 concat_axis = 0 : tensor<3x6xi8> -> tensor<3x6xi8>
    return %all_to_all : tensor<3x6xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 2, 4>, sym_name = "grid0"}> : () -> ()
  "shard.grid"() <{shape = array<i64: -9223372036854775808, -9223372036854775808>, sym_name = "grid3"}> : () -> ()
  "shard.grid"() <{shape = array<i64: 3>, sym_name = "grid4"}> : () -> ()
  "func.func"() <{function_type = (tensor<4x8xf32>) -> tensor<4x8xf32>, sym_name = "grid_shard_op_fully_replicated"}> ({
  ^bb0(%arg7: tensor<4x8xf32>):
    %16 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %17 = "shard.shard"(%arg7, %16) : (tensor<4x8xf32>, !shard.sharding) -> tensor<4x8xf32>
    "func.return"(%17) : (tensor<4x8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x8xf32>) -> tensor<4x8xf32>, sym_name = "grid_shard_op_1st_dim"}> ({
  ^bb0(%arg6: tensor<4x8xf32>):
    %14 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %15 = "shard.shard"(%arg6, %14) : (tensor<4x8xf32>, !shard.sharding) -> tensor<4x8xf32>
    "func.return"(%15) : (tensor<4x8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x8x16xf32>) -> tensor<4x8x16xf32>, sym_name = "grid_shard_op_1st_and_3rd_dim"}> ({
  ^bb0(%arg5: tensor<4x8x16xf32>):
    %12 = "shard.sharding"() <{grid = @grid3, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0], [], [1]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %13 = "shard.shard"(%arg5, %12) : (tensor<4x8x16xf32>, !shard.sharding) -> tensor<4x8x16xf32>
    "func.return"(%13) : (tensor<4x8x16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x8xf32>) -> (tensor<4x8xf32>, tensor<4x8xf32>), sym_name = "grid_shard_op_two_users"}> ({
  ^bb0(%arg4: tensor<4x8xf32>):
    %6 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %7 = "shard.shard"(%arg4, %6) : (tensor<4x8xf32>, !shard.sharding) -> tensor<4x8xf32>
    %8 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[1]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %9 = "shard.shard"(%7, %8) <{annotate_for_users}> : (tensor<4x8xf32>, !shard.sharding) -> tensor<4x8xf32>
    %10 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[2]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %11 = "shard.shard"(%7, %10) <{annotate_for_users}> : (tensor<4x8xf32>, !shard.sharding) -> tensor<4x8xf32>
    "func.return"(%9, %11) : (tensor<4x8xf32>, tensor<4x8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "grid_shard_halo_sizes"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "grid_shard_shape"}> ({
    %4 = "arith.constant"() <{value = 3 : index}> : () -> index
    %5 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3x4xf32>) -> tensor<3x4xf64>, sym_name = "all_reduce"}> ({
  ^bb0(%arg3: tensor<3x4xf32>):
    %3 = "shard.all_reduce"(%arg3) <{grid = @grid0, grid_axes = array<i16: 1, 0>, reduction = #shard<partial max>}> : (tensor<3x4xf32>) -> tensor<3x4xf64>
    "func.return"(%3) : (tensor<3x4xf64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3x4xf32>) -> tensor<3x16xf32>, sym_name = "all_gather"}> ({
  ^bb0(%arg2: tensor<3x4xf32>):
    %2 = "shard.all_gather"(%arg2) <{gather_axis = 1 : index, grid = @grid0, grid_axes = array<i16: 2>}> : (tensor<3x4xf32>) -> tensor<3x16xf32>
    "func.return"(%2) : (tensor<3x16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf32>) -> tensor<?xf32>, sym_name = "all_gather_dynamic_dims_in_tensor"}> ({
  ^bb0(%arg1: tensor<?xf32>):
    %1 = "shard.all_slice"(%arg1) <{grid = @grid3, grid_axes = array<i16: 0, 1>, slice_axis = 0 : index}> : (tensor<?xf32>) -> tensor<?xf32>
    "func.return"(%1) : (tensor<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3x6xi8>) -> tensor<3x6xi8>, sym_name = "all_to_all"}> ({
  ^bb0(%arg0: tensor<3x6xi8>):
    %0 = "shard.all_to_all"(%arg0) <{concat_axis = 0 : index, grid = @grid4, grid_axes = array<i16>, split_axis = 1 : index}> : (tensor<3x6xi8>) -> tensor<3x6xi8>
    "func.return"(%0) : (tensor<3x6xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
