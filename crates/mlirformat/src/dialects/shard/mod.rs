//! The `shard` dialect, as upstream's `ShardOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use mlirformat::mlir;
use mlirformat::Attribute;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::Str;
use mlirformat::Type;
use mlirformat::ValueId;
use mlirformat::__Vec as Vec;

mod all_gather;
pub use all_gather::*;
mod all_reduce;
pub use all_reduce::*;
mod all_slice;
pub use all_slice::*;
mod all_to_all;
pub use all_to_all::*;
mod broadcast;
pub use broadcast::*;
mod gather;
pub use gather::*;
mod get_sharding;
pub use get_sharding::*;
mod grid;
pub use grid::*;
mod grid_shape;
pub use grid_shape::*;
mod neighbors_linear_indices;
pub use neighbors_linear_indices::*;
mod process_linear_index;
pub use process_linear_index::*;
mod process_multi_index;
pub use process_multi_index::*;
mod recv;
pub use recv::*;
mod reduce;
pub use reduce::*;
mod reduce_scatter;
pub use reduce_scatter::*;
mod scatter;
pub use scatter::*;
mod send;
pub use send::*;
mod shard;
pub use shard::*;
mod shard_shape;
pub use shard_shape::*;
mod sharding;
pub use sharding::*;
mod shift;
pub use shift::*;
mod update_halo;
pub use update_halo::*;

/// The `shard` dialect.
#[mlir::dialect(
    "shard",
    ops = [
        AllGatherOp<'a>,
        AllReduceOp<'a>,
        AllSliceOp<'a>,
        AllToAllOp<'a>,
        BroadcastOp<'a>,
        GatherOp<'a>,
        GetShardingOp<'a>,
        GridOp<'a>,
        GridShapeOp<'a>,
        NeighborsLinearIndicesOp<'a>,
        ProcessLinearIndexOp<'a>,
        ProcessMultiIndexOp<'a>,
        RecvOp<'a>,
        ReduceOp<'a>,
        ReduceScatterOp<'a>,
        ScatterOp<'a>,
        SendOp<'a>,
        ShardOp<'a>,
        ShardShapeOp<'a>,
        ShardingOp<'a>,
        ShiftOp<'a>,
        UpdateHaloOp<'a>
    ],
    interfaces = [
        SymbolOpInterface(
            GridOp
        )
    ]
)]
pub enum ShardDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept shard_combined_0 {
            input: r#"shard.grid @grid0(shape = 3x4x5)
func.func @process_multi_index() -> (index, index, index) {
  %0:3 = shard.process_multi_index on @grid0 axes = [] : index, index, index
  return %0#0, %0#1, %0#2 : index, index, index
}

func.func @process_multi_index_reorder() -> (index, index) {
  %0:2 = shard.process_multi_index on @grid0 axes = [2, 0] : index, index
  return %0#0, %0#1 : index, index
}

func.func @process_linear_index() -> index {
  %0 = shard.process_linear_index on @grid0 : index
  return %0 : index
}

func.func @neighbors_dim0(%arg0 : tensor<120x120x120xi8>) -> (index, index) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c4 = arith.constant 4 : index
  %idx:2 = shard.neighbors_linear_indices on @grid0[%c1, %c0, %c4] split_axes = [0] : index, index
  return %idx#0, %idx#1 : index, index
}

func.func @neighbors_dim1(%arg0 : tensor<120x120x120xi8>) -> (index, index) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c4 = arith.constant 4 : index
  %idx:2 = shard.neighbors_linear_indices on @grid0[%c1, %c0, %c4] split_axes = [1] : index, index
  return %idx#0, %idx#1 : index, index
}

func.func @neighbors_dim2(%arg0 : tensor<120x120x120xi8>) -> (index, index) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c4 = arith.constant 4 : index
  %idx:2 = shard.neighbors_linear_indices on @grid0[%c1, %c0, %c4] split_axes = [2] : index, index
  return %idx#0, %idx#1 : index, index
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 3x4x5)
  func.func @process_multi_index() -> (index, index, index) {
    %proc_linear_idx:3 = shard.process_multi_index on @grid0 : index, index, index
    return %proc_linear_idx#0, %proc_linear_idx#1, %proc_linear_idx#2 : index, index, index
  }
  func.func @process_multi_index_reorder() -> (index, index) {
    %proc_linear_idx:2 = shard.process_multi_index on @grid0 axes = [2, 0] : index, index
    return %proc_linear_idx#0, %proc_linear_idx#1 : index, index
  }
  func.func @process_linear_index() -> index {
    %proc_linear_idx = shard.process_linear_index on @grid0 : index
    return %proc_linear_idx : index
  }
  func.func @neighbors_dim0(%arg0: tensor<120x120x120xi8>) -> (index, index) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %down_linear_idx, %up_linear_idx = shard.neighbors_linear_indices on @grid0[%c1, %c0, %c4] split_axes = [0] : index, index
    return %down_linear_idx, %up_linear_idx : index, index
  }
  func.func @neighbors_dim1(%arg0: tensor<120x120x120xi8>) -> (index, index) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %down_linear_idx, %up_linear_idx = shard.neighbors_linear_indices on @grid0[%c1, %c0, %c4] split_axes = [1] : index, index
    return %down_linear_idx, %up_linear_idx : index, index
  }
  func.func @neighbors_dim2(%arg0: tensor<120x120x120xi8>) -> (index, index) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %down_linear_idx, %up_linear_idx = shard.neighbors_linear_indices on @grid0[%c1, %c0, %c4] split_axes = [2] : index, index
    return %down_linear_idx, %up_linear_idx : index, index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 3, 4, 5>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = () -> (index, index, index), sym_name = "process_multi_index"}> ({
    %14:3 = "shard.process_multi_index"() <{axes = array<i16>, grid = @grid0}> : () -> (index, index, index)
    "func.return"(%14#0, %14#1, %14#2) : (index, index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (index, index), sym_name = "process_multi_index_reorder"}> ({
    %13:2 = "shard.process_multi_index"() <{axes = array<i16: 2, 0>, grid = @grid0}> : () -> (index, index)
    "func.return"(%13#0, %13#1) : (index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> index, sym_name = "process_linear_index"}> ({
    %12 = "shard.process_linear_index"() <{grid = @grid0}> : () -> index
    "func.return"(%12) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<120x120x120xi8>) -> (index, index), sym_name = "neighbors_dim0"}> ({
  ^bb0(%arg2: tensor<120x120x120xi8>):
    %8 = "arith.constant"() <{value = 0 : index}> : () -> index
    %9 = "arith.constant"() <{value = 1 : index}> : () -> index
    %10 = "arith.constant"() <{value = 4 : index}> : () -> index
    %11:2 = "shard.neighbors_linear_indices"(%9, %8, %10) <{grid = @grid0, split_axes = array<i16: 0>}> : (index, index, index) -> (index, index)
    "func.return"(%11#0, %11#1) : (index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<120x120x120xi8>) -> (index, index), sym_name = "neighbors_dim1"}> ({
  ^bb0(%arg1: tensor<120x120x120xi8>):
    %4 = "arith.constant"() <{value = 0 : index}> : () -> index
    %5 = "arith.constant"() <{value = 1 : index}> : () -> index
    %6 = "arith.constant"() <{value = 4 : index}> : () -> index
    %7:2 = "shard.neighbors_linear_indices"(%5, %4, %6) <{grid = @grid0, split_axes = array<i16: 1>}> : (index, index, index) -> (index, index)
    "func.return"(%7#0, %7#1) : (index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<120x120x120xi8>) -> (index, index), sym_name = "neighbors_dim2"}> ({
  ^bb0(%arg0: tensor<120x120x120xi8>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 4 : index}> : () -> index
    %3:2 = "shard.neighbors_linear_indices"(%1, %0, %2) <{grid = @grid0, split_axes = array<i16: 2>}> : (index, index, index) -> (index, index)
    "func.return"(%3#0, %3#1) : (index, index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shard_combined_1 {
            input: r#"module attributes { mpi.dlti = #dlti.map<"MPI:comm_world_rank" = 24> } {
  shard.grid @grid0(shape = 3x4x5)
  func.func @process_multi_index() -> (index, index, index) {
    %0:3 = shard.process_multi_index on @grid0 axes = [] : index, index, index
    return %0#0, %0#1, %0#2 : index, index, index
  }

  func.func @process_linear_index() -> index {
    %0 = shard.process_linear_index on @grid0 : index
    return %0 : index
  }
}
"#,
            custom: r#"module attributes {mpi.dlti = #dlti.map<"MPI:comm_world_rank" = 24 : i64>} {
  shard.grid @grid0(shape = 3x4x5)
  func.func @process_multi_index() -> (index, index, index) {
    %proc_linear_idx:3 = shard.process_multi_index on @grid0 : index, index, index
    return %proc_linear_idx#0, %proc_linear_idx#1, %proc_linear_idx#2 : index, index, index
  }
  func.func @process_linear_index() -> index {
    %proc_linear_idx = shard.process_linear_index on @grid0 : index
    return %proc_linear_idx : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 3, 4, 5>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = () -> (index, index, index), sym_name = "process_multi_index"}> ({
    %1:3 = "shard.process_multi_index"() <{axes = array<i16>, grid = @grid0}> : () -> (index, index, index)
    "func.return"(%1#0, %1#1, %1#2) : (index, index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> index, sym_name = "process_linear_index"}> ({
    %0 = "shard.process_linear_index"() <{grid = @grid0}> : () -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) {mpi.dlti = #dlti.map<"MPI:comm_world_rank" = 24 : i64>} : () -> ()

"#,
        }
        accept shard_combined_2 {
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
        accept shard_dialect_cover_0 {
            input: r#"shard.grid @grid0(shape = 2x2x4)

shard.grid @grid1(shape = 4x?)

shard.grid @grid2(shape = ?x4)

shard.grid @grid3(shape = ?x?)

shard.grid @grid4(shape = 3)

shard.grid @grid5(shape = ?)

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

func.func @grid_shard_op_2nd_dim(%arg0 : tensor<4x8xf32>) -> tensor<4x8xf32> {
  %s = shard.sharding @grid1 split_axes = [[], [0]] : !shard.sharding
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
  %c3 = arith.constant 3 : i64
  %sharding1 = shard.sharding @grid4 split_axes = [[0]] halo_sizes = [1, 4] : !shard.sharding
  %sharding2 = shard.sharding @grid4 split_axes = [[0]] halo_sizes = [4, %c3] : !shard.sharding
  return
}

func.func @grid_shard_dims_sizes() -> () {
  %c3 = arith.constant 3 : i64
  %sharding1 = shard.sharding @grid4 split_axes = [[0]] sharded_dims_offsets = [0, 1, 4, 6] : !shard.sharding
  %sharding2 = shard.sharding @grid4 split_axes = [[0]] sharded_dims_offsets = [0, 2, %c3, 5] : !shard.sharding
  return
}

func.func @grid_shard_shape() {
  %c3 = arith.constant 3 : index
  %s = shard.sharding @grid0 split_axes = [[]] : !shard.sharding
  %shp:2 = shard.shard_shape dims = [8, %c3] sharding = %s device = [%c3] : index, index
  %shp1:2 = shard.shard_shape dims = [8, 4] sharding = %s device = [3] : index, index
  return
}

func.func @grid_get_sharding(%arg0 : tensor<4x8xf32>) -> !shard.sharding {
  %0 = shard.get_sharding %arg0 : tensor<4x8xf32> -> !shard.sharding
  return %0 : !shard.sharding
}

func.func @grid_shape() -> (index, index) {
  %0:2 = shard.grid_shape @grid0 axes = [0, 1] : index, index
  return %0#0, %0#1 : index, index
}

func.func @grid_shape_default_axes() -> (index, index, index) {
  %0:3 = shard.grid_shape @grid0 : index, index, index
  return %0#0, %0#1, %0#2 : index, index, index
}

func.func @grid_shape_empty_axes() -> (index, index, index) {
  %0:3 = shard.grid_shape @grid0 axes = [] : index, index, index
  return %0#0, %0#1, %0#2 : index, index, index
}

func.func @process_multi_index() -> (index, index) {
  %0:2 = shard.process_multi_index on @grid0 axes = [0, 1] : index, index
  return %0#0, %0#1 : index, index
}

func.func @process_multi_index_default_axes() -> (index, index, index) {
  %0:3 = shard.process_multi_index on @grid0 : index, index, index
  return %0#0, %0#1, %0#2 : index, index, index
}

func.func @process_multi_index_empty_axes() -> (index, index, index) {
  %0:3 = shard.process_multi_index on @grid0 axes = [] : index, index, index
  return %0#0, %0#1, %0#2 : index, index, index
}

func.func @process_linear_index() -> index {
  %0 = shard.process_linear_index on @grid0 : index
  return %0 : index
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
    %arg0 : tensor<?x?xf32>) -> tensor<?x?xf32> {
  %0 = shard.all_gather %arg0 on @grid0 grid_axes = [2] gather_axis = 1
    : tensor<?x?xf32> -> tensor<?x?xf32>
  return %0 : tensor<?x?xf32>
}

func.func @all_gather_dynamic_dims_in_grid(
    %arg0 : tensor<5x6xf32>) -> tensor<5x?xf32> {
  %0 = shard.all_gather %arg0 on @grid3 grid_axes = [1] gather_axis = 1
    : tensor<5x6xf32> -> tensor<5x?xf32>
  return %0 : tensor<5x?xf32>
}

func.func @all_slice_static_dimensions(
    %arg0 : tensor<3x4xf32>) -> tensor<3x1xf32> {
  %0 = shard.all_slice %arg0 on @grid0 grid_axes = [2] slice_axis = 1
    : tensor<3x4xf32> -> tensor<3x1xf32>
  return %0 : tensor<3x1xf32>
}

func.func @all_slice_dynamic_dimensions(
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

func.func @all_to_all_dynamic_dims_in_result(
    %arg0 : tensor<3x6xi8>) -> tensor<3x?xi8> {
  %0 = shard.all_to_all %arg0 on @grid4
    split_axis = 1 concat_axis = 0
    : tensor<3x6xi8> -> tensor<3x?xi8>
  return %0 : tensor<3x?xi8>
}

func.func @all_to_all_same_split_concat_dim_with_dynamic_device_group_size(
    %arg0 : tensor<3xi8>) -> tensor<3xi8> {
  %0 = shard.all_to_all %arg0 on @grid4
    split_axis = 0 concat_axis = 0
    : tensor<3xi8> -> tensor<3xi8>
  return %0 : tensor<3xi8>
}

func.func @all_to_all_non_divisible_split_axis_size(
    %arg0 : tensor<2x3xi8>) -> tensor<?x12xi8> {
  %0 = shard.all_to_all %arg0 on @grid0 grid_axes = [0, 1]
    split_axis = 0 concat_axis = 1
    : tensor<2x3xi8> -> tensor<?x12xi8>
  return %0 : tensor<?x12xi8>
}

func.func @broadcast_static_root(
    %arg0 : tensor<3x6xi8>) -> tensor<3x6xi8> {
  %0 = shard.broadcast %arg0 on @grid0 grid_axes = [0, 2]
    root = [0, 1]
    : (tensor<3x6xi8>) -> tensor<3x6xi8>
  return %0 : tensor<3x6xi8>
}

func.func @broadcast_dynamic_root(
    %arg0 : tensor<3x6xi8>,
    %arg1 : index
    ) -> tensor<3x6xi8> {
  %0 = shard.broadcast %arg0 on @grid0 grid_axes = [0, 2]
    root = [1, %arg1]
    : (tensor<3x6xi8>, index) -> tensor<3x6xi8>
  return %0 : tensor<3x6xi8>
}

func.func @gather_static_root(
    %arg0 : tensor<3x6xi8>) -> tensor<24x6xi8> {
  %0 = shard.gather %arg0 on @grid0 grid_axes = [0, 2]
    gather_axis = 0
    root = [0, 1]
    : (tensor<3x6xi8>) -> tensor<24x6xi8>
  return %0 : tensor<24x6xi8>
}

func.func @gather_dynamic_root(
    %arg0 : tensor<3x6xi8>,
    %arg1 : index
    ) -> tensor<24x6xi8> {
  %0 = shard.gather %arg0 on @grid0 grid_axes = [0, 2]
    gather_axis = 0
    root = [1, %arg1]
    : (tensor<3x6xi8>, index) -> tensor<24x6xi8>
  return %0 : tensor<24x6xi8>
}

func.func @receive_static_source(
    %arg0 : tensor<2xi8>) -> tensor<2xi8> {
  %0 = shard.recv %arg0 on @grid0 grid_axes = [0, 2]
    source = [0, 1]
    : (tensor<2xi8>) -> tensor<2xi8>
  return %0 : tensor<2xi8>
}

func.func @receive_dynamic_source(
    %arg0 : tensor<2xi8>,
    %arg1 : index
    ) -> tensor<2xi8> {
  %0 = shard.recv %arg0 on @grid0 grid_axes = [0, 2]
    source = [1, %arg1]
    : (tensor<2xi8>, index) -> tensor<2xi8>
  return %0 : tensor<2xi8>
}

func.func @receive_no_source(
    %arg0 : tensor<2xi8>) -> tensor<2xi8> {
  %0 = shard.recv %arg0 on @grid0 grid_axes = [0, 2]
    : (tensor<2xi8>) -> tensor<2xi8>
  return %0 : tensor<2xi8>
}

func.func @reduce_static_root(
    %arg0 : tensor<2xi8>) -> tensor<2xi8> {
  %0 = shard.reduce %arg0 on @grid0 grid_axes = [0, 2]
    root = [0, 1]
    : (tensor<2xi8>) -> tensor<2xi8>
  return %0 : tensor<2xi8>
}

func.func @reduce_dynamic_root(
    %arg0 : tensor<2xi8>,
    %arg1 : index
    ) -> tensor<2xi8> {
  %0 = shard.reduce %arg0 on @grid0 grid_axes = [0, 2]
    root = [1, %arg1]
    : (tensor<2xi8>, index) -> tensor<2xi8>
  return %0 : tensor<2xi8>
}

func.func @reduce_different_return_element_type(
    %arg0 : tensor<2xi8>) -> tensor<2xi16> {
  %0 = shard.reduce %arg0 on @grid0 grid_axes = [0, 2]
    root = [0, 1]
    : (tensor<2xi8>) -> tensor<2xi16>
  return %0 : tensor<2xi16>
}

func.func @reduce_scatter_static_dimensions(
    %arg0 : tensor<3x4xf32>) -> tensor<3x1xf64> {
  %0 = shard.reduce_scatter %arg0 on @grid0 grid_axes = [2]
    reduction = max scatter_dim = 1
    : tensor<3x4xf32> -> tensor<3x1xf64>
  return %0 : tensor<3x1xf64>
}

func.func @reduce_scatter_dynamic_dimensions(
    %arg0 : tensor<?xf32>) -> tensor<?xf64> {
  %0 = shard.reduce_scatter %arg0 on @grid3 grid_axes = [0, 1] scatter_dim = 0
    : tensor<?xf32> -> tensor<?xf64>
  return %0 : tensor<?xf64>
}

func.func @scatter_static_dimensions(
    %arg0 : tensor<3x4xf32>) -> tensor<3x1xf32> {
  %0 = shard.scatter %arg0 on @grid0 grid_axes = [2]
    scatter_dim = 1 root = [1]
    : (tensor<3x4xf32>) -> tensor<3x1xf32>
  return %0 : tensor<3x1xf32>
}

func.func @scatter_dynamic_dimensions(
    %arg0 : tensor<?xf32>) -> tensor<?xf32> {
  %0 = shard.scatter %arg0 on @grid3 grid_axes = [0, 1]
    scatter_dim = 0 root = [1, 2]
    : (tensor<?xf32>) -> tensor<?xf32>
  return %0 : tensor<?xf32>
}

func.func @scatter_dynamic_root(
    %arg0 : tensor<8xi8>,
    %arg1 : index
    ) -> tensor<1xi8> {
  %0 = shard.scatter %arg0 on @grid0 grid_axes = [0, 2]
    scatter_dim = 0
    root = [1, %arg1]
    : (tensor<8xi8>, index) -> tensor<1xi8>
  return %0 : tensor<1xi8>
}

func.func @send_static_destination(
    %arg0 : tensor<2xi8>) -> tensor<2xi8> {
  %0 = shard.send %arg0 on @grid0 grid_axes = [0, 2]
    destination = [0, 1]
    : (tensor<2xi8>) -> tensor<2xi8>
  return %0 : tensor<2xi8>
}

func.func @send_dynamic_destination(
    %arg0 : tensor<2xi8>,
    %arg1 : index
    ) -> tensor<2xi8> {
  %0 = shard.send %arg0 on @grid0 grid_axes = [0, 2]
    destination = [1, %arg1]
    : (tensor<2xi8>, index) -> tensor<2xi8>
  return %0 : tensor<2xi8>
}

func.func @shift(
    %arg0 : tensor<2xi8>) -> tensor<2xi8> {
  %0 = shard.shift %arg0 on @grid0 grid_axes = [0, 2]
    shift_axis = 2 offset = -2 rotate
    : tensor<2xi8> -> tensor<2xi8>
  return %0 : tensor<2xi8>
}

func.func @update_halo(
    %arg0 : memref<12x12xi8>) {
  %c2 = arith.constant 2 : i64
  %uh1 = shard.update_halo %arg0 on @grid0 split_axes = [[0]]
    halo_sizes = [2, %c2] : memref<12x12xi8>
  %uh2 = shard.update_halo %uh1 on @grid0 split_axes = [[0], [1]]
    halo_sizes = [2, 2, %c2, 2] : memref<12x12xi8>
  return
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x2x4)
  shard.grid @grid1(shape = 4x?)
  shard.grid @grid2(shape = ?x4)
  shard.grid @grid3(shape = ?x?)
  shard.grid @grid4(shape = 3)
  shard.grid @grid5(shape = ?)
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
  func.func @grid_shard_op_2nd_dim(%arg0: tensor<4x8xf32>) -> tensor<4x8xf32> {
    %sharding = shard.sharding @grid1 split_axes = [[], [0]] : !shard.sharding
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
    %c3_i64 = arith.constant 3 : i64
    %sharding = shard.sharding @grid4 split_axes = [[0]] halo_sizes = [1, 4] : !shard.sharding
    %sharding_0 = shard.sharding @grid4 split_axes = [[0]] halo_sizes = [4, %c3_i64] : !shard.sharding
    return
  }
  func.func @grid_shard_dims_sizes() {
    %c3_i64 = arith.constant 3 : i64
    %sharding = shard.sharding @grid4 split_axes = [[0]] sharded_dims_offsets = [0, 1, 4, 6] : !shard.sharding
    %sharding_0 = shard.sharding @grid4 split_axes = [[0]] sharded_dims_offsets = [0, 2, %c3_i64, 5] : !shard.sharding
    return
  }
  func.func @grid_shard_shape() {
    %c3 = arith.constant 3 : index
    %sharding = shard.sharding @grid0 split_axes = [[]] : !shard.sharding
    %shard_shape:2 = shard.shard_shape dims = [8, %c3] sharding = %sharding device = [%c3] : index, index
    %shard_shape_0:2 = shard.shard_shape dims = [8, 4] sharding = %sharding device = [3] : index, index
    return
  }
  func.func @grid_get_sharding(%arg0: tensor<4x8xf32>) -> !shard.sharding {
    %0 = shard.get_sharding %arg0 : tensor<4x8xf32> -> !shard.sharding
    return %0 : !shard.sharding
  }
  func.func @grid_shape() -> (index, index) {
    %grid_shape:2 = shard.grid_shape @grid0 axes = [0, 1] : index, index
    return %grid_shape#0, %grid_shape#1 : index, index
  }
  func.func @grid_shape_default_axes() -> (index, index, index) {
    %grid_shape:3 = shard.grid_shape @grid0 : index, index, index
    return %grid_shape#0, %grid_shape#1, %grid_shape#2 : index, index, index
  }
  func.func @grid_shape_empty_axes() -> (index, index, index) {
    %grid_shape:3 = shard.grid_shape @grid0 : index, index, index
    return %grid_shape#0, %grid_shape#1, %grid_shape#2 : index, index, index
  }
  func.func @process_multi_index() -> (index, index) {
    %proc_linear_idx:2 = shard.process_multi_index on @grid0 axes = [0, 1] : index, index
    return %proc_linear_idx#0, %proc_linear_idx#1 : index, index
  }
  func.func @process_multi_index_default_axes() -> (index, index, index) {
    %proc_linear_idx:3 = shard.process_multi_index on @grid0 : index, index, index
    return %proc_linear_idx#0, %proc_linear_idx#1, %proc_linear_idx#2 : index, index, index
  }
  func.func @process_multi_index_empty_axes() -> (index, index, index) {
    %proc_linear_idx:3 = shard.process_multi_index on @grid0 : index, index, index
    return %proc_linear_idx#0, %proc_linear_idx#1, %proc_linear_idx#2 : index, index, index
  }
  func.func @process_linear_index() -> index {
    %proc_linear_idx = shard.process_linear_index on @grid0 : index
    return %proc_linear_idx : index
  }
  func.func @all_reduce(%arg0: tensor<3x4xf32>) -> tensor<3x4xf64> {
    %all_reduce = shard.all_reduce %arg0 on @grid0 grid_axes = [1, 0] reduction = max : tensor<3x4xf32> -> tensor<3x4xf64>
    return %all_reduce : tensor<3x4xf64>
  }
  func.func @all_gather(%arg0: tensor<3x4xf32>) -> tensor<3x16xf32> {
    %all_gather = shard.all_gather %arg0 on @grid0 grid_axes = [2] gather_axis = 1 : tensor<3x4xf32> -> tensor<3x16xf32>
    return %all_gather : tensor<3x16xf32>
  }
  func.func @all_gather_dynamic_dims_in_tensor(%arg0: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %all_gather = shard.all_gather %arg0 on @grid0 grid_axes = [2] gather_axis = 1 : tensor<?x?xf32> -> tensor<?x?xf32>
    return %all_gather : tensor<?x?xf32>
  }
  func.func @all_gather_dynamic_dims_in_grid(%arg0: tensor<5x6xf32>) -> tensor<5x?xf32> {
    %all_gather = shard.all_gather %arg0 on @grid3 grid_axes = [1] gather_axis = 1 : tensor<5x6xf32> -> tensor<5x?xf32>
    return %all_gather : tensor<5x?xf32>
  }
  func.func @all_slice_static_dimensions(%arg0: tensor<3x4xf32>) -> tensor<3x1xf32> {
    %all_slice = shard.all_slice %arg0 on @grid0 grid_axes = [2] slice_axis = 1 : tensor<3x4xf32> -> tensor<3x1xf32>
    return %all_slice : tensor<3x1xf32>
  }
  func.func @all_slice_dynamic_dimensions(%arg0: tensor<?xf32>) -> tensor<?xf32> {
    %all_slice = shard.all_slice %arg0 on @grid3 grid_axes = [0, 1] slice_axis = 0 : tensor<?xf32> -> tensor<?xf32>
    return %all_slice : tensor<?xf32>
  }
  func.func @all_to_all(%arg0: tensor<3x6xi8>) -> tensor<3x6xi8> {
    %all_to_all = shard.all_to_all %arg0 on @grid4 split_axis = 1 concat_axis = 0 : tensor<3x6xi8> -> tensor<3x6xi8>
    return %all_to_all : tensor<3x6xi8>
  }
  func.func @all_to_all_dynamic_dims_in_result(%arg0: tensor<3x6xi8>) -> tensor<3x?xi8> {
    %all_to_all = shard.all_to_all %arg0 on @grid4 split_axis = 1 concat_axis = 0 : tensor<3x6xi8> -> tensor<3x?xi8>
    return %all_to_all : tensor<3x?xi8>
  }
  func.func @all_to_all_same_split_concat_dim_with_dynamic_device_group_size(%arg0: tensor<3xi8>) -> tensor<3xi8> {
    %all_to_all = shard.all_to_all %arg0 on @grid4 split_axis = 0 concat_axis = 0 : tensor<3xi8> -> tensor<3xi8>
    return %all_to_all : tensor<3xi8>
  }
  func.func @all_to_all_non_divisible_split_axis_size(%arg0: tensor<2x3xi8>) -> tensor<?x12xi8> {
    %all_to_all = shard.all_to_all %arg0 on @grid0 grid_axes = [0, 1] split_axis = 0 concat_axis = 1 : tensor<2x3xi8> -> tensor<?x12xi8>
    return %all_to_all : tensor<?x12xi8>
  }
  func.func @broadcast_static_root(%arg0: tensor<3x6xi8>) -> tensor<3x6xi8> {
    %broadcast = shard.broadcast %arg0 on @grid0 grid_axes = [0, 2] root = [0, 1] : (tensor<3x6xi8>) -> tensor<3x6xi8>
    return %broadcast : tensor<3x6xi8>
  }
  func.func @broadcast_dynamic_root(%arg0: tensor<3x6xi8>, %arg1: index) -> tensor<3x6xi8> {
    %broadcast = shard.broadcast %arg0 on @grid0 grid_axes = [0, 2] root = [1, %arg1] : (tensor<3x6xi8>, index) -> tensor<3x6xi8>
    return %broadcast : tensor<3x6xi8>
  }
  func.func @gather_static_root(%arg0: tensor<3x6xi8>) -> tensor<24x6xi8> {
    %gather = shard.gather %arg0 on @grid0 grid_axes = [0, 2] gather_axis = 0 root = [0, 1] : (tensor<3x6xi8>) -> tensor<24x6xi8>
    return %gather : tensor<24x6xi8>
  }
  func.func @gather_dynamic_root(%arg0: tensor<3x6xi8>, %arg1: index) -> tensor<24x6xi8> {
    %gather = shard.gather %arg0 on @grid0 grid_axes = [0, 2] gather_axis = 0 root = [1, %arg1] : (tensor<3x6xi8>, index) -> tensor<24x6xi8>
    return %gather : tensor<24x6xi8>
  }
  func.func @receive_static_source(%arg0: tensor<2xi8>) -> tensor<2xi8> {
    %recv = shard.recv %arg0 on @grid0 grid_axes = [0, 2] source = [0, 1] : (tensor<2xi8>) -> tensor<2xi8>
    return %recv : tensor<2xi8>
  }
  func.func @receive_dynamic_source(%arg0: tensor<2xi8>, %arg1: index) -> tensor<2xi8> {
    %recv = shard.recv %arg0 on @grid0 grid_axes = [0, 2] source = [1, %arg1] : (tensor<2xi8>, index) -> tensor<2xi8>
    return %recv : tensor<2xi8>
  }
  func.func @receive_no_source(%arg0: tensor<2xi8>) -> tensor<2xi8> {
    %recv = shard.recv %arg0 on @grid0 grid_axes = [0, 2] : (tensor<2xi8>) -> tensor<2xi8>
    return %recv : tensor<2xi8>
  }
  func.func @reduce_static_root(%arg0: tensor<2xi8>) -> tensor<2xi8> {
    %reduce = shard.reduce %arg0 on @grid0 grid_axes = [0, 2] root = [0, 1] : (tensor<2xi8>) -> tensor<2xi8>
    return %reduce : tensor<2xi8>
  }
  func.func @reduce_dynamic_root(%arg0: tensor<2xi8>, %arg1: index) -> tensor<2xi8> {
    %reduce = shard.reduce %arg0 on @grid0 grid_axes = [0, 2] root = [1, %arg1] : (tensor<2xi8>, index) -> tensor<2xi8>
    return %reduce : tensor<2xi8>
  }
  func.func @reduce_different_return_element_type(%arg0: tensor<2xi8>) -> tensor<2xi16> {
    %reduce = shard.reduce %arg0 on @grid0 grid_axes = [0, 2] root = [0, 1] : (tensor<2xi8>) -> tensor<2xi16>
    return %reduce : tensor<2xi16>
  }
  func.func @reduce_scatter_static_dimensions(%arg0: tensor<3x4xf32>) -> tensor<3x1xf64> {
    %reduce_scatter = shard.reduce_scatter %arg0 on @grid0 grid_axes = [2] reduction = max scatter_dim = 1 : tensor<3x4xf32> -> tensor<3x1xf64>
    return %reduce_scatter : tensor<3x1xf64>
  }
  func.func @reduce_scatter_dynamic_dimensions(%arg0: tensor<?xf32>) -> tensor<?xf64> {
    %reduce_scatter = shard.reduce_scatter %arg0 on @grid3 grid_axes = [0, 1] scatter_dim = 0 : tensor<?xf32> -> tensor<?xf64>
    return %reduce_scatter : tensor<?xf64>
  }
  func.func @scatter_static_dimensions(%arg0: tensor<3x4xf32>) -> tensor<3x1xf32> {
    %scatter = shard.scatter %arg0 on @grid0 grid_axes = [2] scatter_dim = 1 root = [1] : (tensor<3x4xf32>) -> tensor<3x1xf32>
    return %scatter : tensor<3x1xf32>
  }
  func.func @scatter_dynamic_dimensions(%arg0: tensor<?xf32>) -> tensor<?xf32> {
    %scatter = shard.scatter %arg0 on @grid3 grid_axes = [0, 1] scatter_dim = 0 root = [1, 2] : (tensor<?xf32>) -> tensor<?xf32>
    return %scatter : tensor<?xf32>
  }
  func.func @scatter_dynamic_root(%arg0: tensor<8xi8>, %arg1: index) -> tensor<1xi8> {
    %scatter = shard.scatter %arg0 on @grid0 grid_axes = [0, 2] scatter_dim = 0 root = [1, %arg1] : (tensor<8xi8>, index) -> tensor<1xi8>
    return %scatter : tensor<1xi8>
  }
  func.func @send_static_destination(%arg0: tensor<2xi8>) -> tensor<2xi8> {
    %send = shard.send %arg0 on @grid0 grid_axes = [0, 2] destination = [0, 1] : (tensor<2xi8>) -> tensor<2xi8>
    return %send : tensor<2xi8>
  }
  func.func @send_dynamic_destination(%arg0: tensor<2xi8>, %arg1: index) -> tensor<2xi8> {
    %send = shard.send %arg0 on @grid0 grid_axes = [0, 2] destination = [1, %arg1] : (tensor<2xi8>, index) -> tensor<2xi8>
    return %send : tensor<2xi8>
  }
  func.func @shift(%arg0: tensor<2xi8>) -> tensor<2xi8> {
    %shift = shard.shift %arg0 on @grid0 grid_axes = [0, 2] shift_axis = 2 offset = -2 rotate : tensor<2xi8> -> tensor<2xi8>
    return %shift : tensor<2xi8>
  }
  func.func @update_halo(%arg0: memref<12x12xi8>) {
    %c2_i64 = arith.constant 2 : i64
    %0 = shard.update_halo %arg0 on @grid0 split_axes = [[0]] halo_sizes = [2, %c2_i64] : memref<12x12xi8>
    %1 = shard.update_halo %0 on @grid0 split_axes = [[0], [1]] halo_sizes = [2, 2, %c2_i64, 2] : memref<12x12xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 2, 4>, sym_name = "grid0"}> : () -> ()
  "shard.grid"() <{shape = array<i64: 4, -9223372036854775808>, sym_name = "grid1"}> : () -> ()
  "shard.grid"() <{shape = array<i64: -9223372036854775808, 4>, sym_name = "grid2"}> : () -> ()
  "shard.grid"() <{shape = array<i64: -9223372036854775808, -9223372036854775808>, sym_name = "grid3"}> : () -> ()
  "shard.grid"() <{shape = array<i64: 3>, sym_name = "grid4"}> : () -> ()
  "shard.grid"() <{shape = array<i64: -9223372036854775808>, sym_name = "grid5"}> : () -> ()
  "func.func"() <{function_type = (tensor<4x8xf32>) -> tensor<4x8xf32>, sym_name = "grid_shard_op_fully_replicated"}> ({
  ^bb0(%arg40: tensor<4x8xf32>):
    %61 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %62 = "shard.shard"(%arg40, %61) : (tensor<4x8xf32>, !shard.sharding) -> tensor<4x8xf32>
    "func.return"(%62) : (tensor<4x8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x8xf32>) -> tensor<4x8xf32>, sym_name = "grid_shard_op_1st_dim"}> ({
  ^bb0(%arg39: tensor<4x8xf32>):
    %59 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %60 = "shard.shard"(%arg39, %59) : (tensor<4x8xf32>, !shard.sharding) -> tensor<4x8xf32>
    "func.return"(%60) : (tensor<4x8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x8xf32>) -> tensor<4x8xf32>, sym_name = "grid_shard_op_2nd_dim"}> ({
  ^bb0(%arg38: tensor<4x8xf32>):
    %57 = "shard.sharding"() <{grid = @grid1, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[], [0]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %58 = "shard.shard"(%arg38, %57) : (tensor<4x8xf32>, !shard.sharding) -> tensor<4x8xf32>
    "func.return"(%58) : (tensor<4x8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x8x16xf32>) -> tensor<4x8x16xf32>, sym_name = "grid_shard_op_1st_and_3rd_dim"}> ({
  ^bb0(%arg37: tensor<4x8x16xf32>):
    %55 = "shard.sharding"() <{grid = @grid3, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0], [], [1]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %56 = "shard.shard"(%arg37, %55) : (tensor<4x8x16xf32>, !shard.sharding) -> tensor<4x8x16xf32>
    "func.return"(%56) : (tensor<4x8x16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x8xf32>) -> (tensor<4x8xf32>, tensor<4x8xf32>), sym_name = "grid_shard_op_two_users"}> ({
  ^bb0(%arg36: tensor<4x8xf32>):
    %49 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %50 = "shard.shard"(%arg36, %49) : (tensor<4x8xf32>, !shard.sharding) -> tensor<4x8xf32>
    %51 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[1]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %52 = "shard.shard"(%50, %51) <{annotate_for_users}> : (tensor<4x8xf32>, !shard.sharding) -> tensor<4x8xf32>
    %53 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[2]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %54 = "shard.shard"(%50, %53) <{annotate_for_users}> : (tensor<4x8xf32>, !shard.sharding) -> tensor<4x8xf32>
    "func.return"(%52, %54) : (tensor<4x8xf32>, tensor<4x8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "grid_shard_halo_sizes"}> ({
    %46 = "arith.constant"() <{value = 3 : i64}> : () -> i64
    %47 = "shard.sharding"() <{grid = @grid4, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0]]>, static_halo_sizes = array<i64: 1, 4>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %48 = "shard.sharding"(%46) <{grid = @grid4, operandSegmentSizes = array<i32: 0, 1>, split_axes = #shard<axisarray[[0]]>, static_halo_sizes = array<i64: 4, -9223372036854775808>, static_sharded_dims_offsets = array<i64>}> : (i64) -> !shard.sharding
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "grid_shard_dims_sizes"}> ({
    %43 = "arith.constant"() <{value = 3 : i64}> : () -> i64
    %44 = "shard.sharding"() <{grid = @grid4, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64: 0, 1, 4, 6>}> : () -> !shard.sharding
    %45 = "shard.sharding"(%43) <{grid = @grid4, operandSegmentSizes = array<i32: 1, 0>, split_axes = #shard<axisarray[[0]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64: 0, 2, -9223372036854775808, 5>}> : (i64) -> !shard.sharding
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "grid_shard_shape"}> ({
    %39 = "arith.constant"() <{value = 3 : index}> : () -> index
    %40 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %41:2 = "shard.shard_shape"(%39, %40, %39) <{device = array<i64: -9223372036854775808>, dims = array<i64: 8, -9223372036854775808>, operandSegmentSizes = array<i32: 1, 1, 1>}> : (index, !shard.sharding, index) -> (index, index)
    %42:2 = "shard.shard_shape"(%40) <{device = array<i64: 3>, dims = array<i64: 8, 4>, operandSegmentSizes = array<i32: 0, 1, 0>}> : (!shard.sharding) -> (index, index)
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x8xf32>) -> !shard.sharding, sym_name = "grid_get_sharding"}> ({
  ^bb0(%arg35: tensor<4x8xf32>):
    %38 = "shard.get_sharding"(%arg35) : (tensor<4x8xf32>) -> !shard.sharding
    "func.return"(%38) : (!shard.sharding) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (index, index), sym_name = "grid_shape"}> ({
    %37:2 = "shard.grid_shape"() <{axes = array<i16: 0, 1>, grid = @grid0}> : () -> (index, index)
    "func.return"(%37#0, %37#1) : (index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (index, index, index), sym_name = "grid_shape_default_axes"}> ({
    %36:3 = "shard.grid_shape"() <{axes = array<i16>, grid = @grid0}> : () -> (index, index, index)
    "func.return"(%36#0, %36#1, %36#2) : (index, index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (index, index, index), sym_name = "grid_shape_empty_axes"}> ({
    %35:3 = "shard.grid_shape"() <{axes = array<i16>, grid = @grid0}> : () -> (index, index, index)
    "func.return"(%35#0, %35#1, %35#2) : (index, index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (index, index), sym_name = "process_multi_index"}> ({
    %34:2 = "shard.process_multi_index"() <{axes = array<i16: 0, 1>, grid = @grid0}> : () -> (index, index)
    "func.return"(%34#0, %34#1) : (index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (index, index, index), sym_name = "process_multi_index_default_axes"}> ({
    %33:3 = "shard.process_multi_index"() <{axes = array<i16>, grid = @grid0}> : () -> (index, index, index)
    "func.return"(%33#0, %33#1, %33#2) : (index, index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (index, index, index), sym_name = "process_multi_index_empty_axes"}> ({
    %32:3 = "shard.process_multi_index"() <{axes = array<i16>, grid = @grid0}> : () -> (index, index, index)
    "func.return"(%32#0, %32#1, %32#2) : (index, index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> index, sym_name = "process_linear_index"}> ({
    %31 = "shard.process_linear_index"() <{grid = @grid0}> : () -> index
    "func.return"(%31) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3x4xf32>) -> tensor<3x4xf64>, sym_name = "all_reduce"}> ({
  ^bb0(%arg34: tensor<3x4xf32>):
    %30 = "shard.all_reduce"(%arg34) <{grid = @grid0, grid_axes = array<i16: 1, 0>, reduction = #shard<partial max>}> : (tensor<3x4xf32>) -> tensor<3x4xf64>
    "func.return"(%30) : (tensor<3x4xf64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3x4xf32>) -> tensor<3x16xf32>, sym_name = "all_gather"}> ({
  ^bb0(%arg33: tensor<3x4xf32>):
    %29 = "shard.all_gather"(%arg33) <{gather_axis = 1 : index, grid = @grid0, grid_axes = array<i16: 2>}> : (tensor<3x4xf32>) -> tensor<3x16xf32>
    "func.return"(%29) : (tensor<3x16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "all_gather_dynamic_dims_in_tensor"}> ({
  ^bb0(%arg32: tensor<?x?xf32>):
    %28 = "shard.all_gather"(%arg32) <{gather_axis = 1 : index, grid = @grid0, grid_axes = array<i16: 2>}> : (tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%28) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<5x6xf32>) -> tensor<5x?xf32>, sym_name = "all_gather_dynamic_dims_in_grid"}> ({
  ^bb0(%arg31: tensor<5x6xf32>):
    %27 = "shard.all_gather"(%arg31) <{gather_axis = 1 : index, grid = @grid3, grid_axes = array<i16: 1>}> : (tensor<5x6xf32>) -> tensor<5x?xf32>
    "func.return"(%27) : (tensor<5x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3x4xf32>) -> tensor<3x1xf32>, sym_name = "all_slice_static_dimensions"}> ({
  ^bb0(%arg30: tensor<3x4xf32>):
    %26 = "shard.all_slice"(%arg30) <{grid = @grid0, grid_axes = array<i16: 2>, slice_axis = 1 : index}> : (tensor<3x4xf32>) -> tensor<3x1xf32>
    "func.return"(%26) : (tensor<3x1xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf32>) -> tensor<?xf32>, sym_name = "all_slice_dynamic_dimensions"}> ({
  ^bb0(%arg29: tensor<?xf32>):
    %25 = "shard.all_slice"(%arg29) <{grid = @grid3, grid_axes = array<i16: 0, 1>, slice_axis = 0 : index}> : (tensor<?xf32>) -> tensor<?xf32>
    "func.return"(%25) : (tensor<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3x6xi8>) -> tensor<3x6xi8>, sym_name = "all_to_all"}> ({
  ^bb0(%arg28: tensor<3x6xi8>):
    %24 = "shard.all_to_all"(%arg28) <{concat_axis = 0 : index, grid = @grid4, grid_axes = array<i16>, split_axis = 1 : index}> : (tensor<3x6xi8>) -> tensor<3x6xi8>
    "func.return"(%24) : (tensor<3x6xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3x6xi8>) -> tensor<3x?xi8>, sym_name = "all_to_all_dynamic_dims_in_result"}> ({
  ^bb0(%arg27: tensor<3x6xi8>):
    %23 = "shard.all_to_all"(%arg27) <{concat_axis = 0 : index, grid = @grid4, grid_axes = array<i16>, split_axis = 1 : index}> : (tensor<3x6xi8>) -> tensor<3x?xi8>
    "func.return"(%23) : (tensor<3x?xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3xi8>) -> tensor<3xi8>, sym_name = "all_to_all_same_split_concat_dim_with_dynamic_device_group_size"}> ({
  ^bb0(%arg26: tensor<3xi8>):
    %22 = "shard.all_to_all"(%arg26) <{concat_axis = 0 : index, grid = @grid4, grid_axes = array<i16>, split_axis = 0 : index}> : (tensor<3xi8>) -> tensor<3xi8>
    "func.return"(%22) : (tensor<3xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2x3xi8>) -> tensor<?x12xi8>, sym_name = "all_to_all_non_divisible_split_axis_size"}> ({
  ^bb0(%arg25: tensor<2x3xi8>):
    %21 = "shard.all_to_all"(%arg25) <{concat_axis = 1 : index, grid = @grid0, grid_axes = array<i16: 0, 1>, split_axis = 0 : index}> : (tensor<2x3xi8>) -> tensor<?x12xi8>
    "func.return"(%21) : (tensor<?x12xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3x6xi8>) -> tensor<3x6xi8>, sym_name = "broadcast_static_root"}> ({
  ^bb0(%arg24: tensor<3x6xi8>):
    %20 = "shard.broadcast"(%arg24) <{grid = @grid0, grid_axes = array<i16: 0, 2>, root = array<i64: 0, 1>}> : (tensor<3x6xi8>) -> tensor<3x6xi8>
    "func.return"(%20) : (tensor<3x6xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3x6xi8>, index) -> tensor<3x6xi8>, sym_name = "broadcast_dynamic_root"}> ({
  ^bb0(%arg22: tensor<3x6xi8>, %arg23: index):
    %19 = "shard.broadcast"(%arg22, %arg23) <{grid = @grid0, grid_axes = array<i16: 0, 2>, root = array<i64: 1, -9223372036854775808>}> : (tensor<3x6xi8>, index) -> tensor<3x6xi8>
    "func.return"(%19) : (tensor<3x6xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3x6xi8>) -> tensor<24x6xi8>, sym_name = "gather_static_root"}> ({
  ^bb0(%arg21: tensor<3x6xi8>):
    %18 = "shard.gather"(%arg21) <{gather_axis = 0 : index, grid = @grid0, grid_axes = array<i16: 0, 2>, root = array<i64: 0, 1>}> : (tensor<3x6xi8>) -> tensor<24x6xi8>
    "func.return"(%18) : (tensor<24x6xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3x6xi8>, index) -> tensor<24x6xi8>, sym_name = "gather_dynamic_root"}> ({
  ^bb0(%arg19: tensor<3x6xi8>, %arg20: index):
    %17 = "shard.gather"(%arg19, %arg20) <{gather_axis = 0 : index, grid = @grid0, grid_axes = array<i16: 0, 2>, root = array<i64: 1, -9223372036854775808>}> : (tensor<3x6xi8>, index) -> tensor<24x6xi8>
    "func.return"(%17) : (tensor<24x6xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2xi8>) -> tensor<2xi8>, sym_name = "receive_static_source"}> ({
  ^bb0(%arg18: tensor<2xi8>):
    %16 = "shard.recv"(%arg18) <{grid = @grid0, grid_axes = array<i16: 0, 2>, source = array<i64: 0, 1>}> : (tensor<2xi8>) -> tensor<2xi8>
    "func.return"(%16) : (tensor<2xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2xi8>, index) -> tensor<2xi8>, sym_name = "receive_dynamic_source"}> ({
  ^bb0(%arg16: tensor<2xi8>, %arg17: index):
    %15 = "shard.recv"(%arg16, %arg17) <{grid = @grid0, grid_axes = array<i16: 0, 2>, source = array<i64: 1, -9223372036854775808>}> : (tensor<2xi8>, index) -> tensor<2xi8>
    "func.return"(%15) : (tensor<2xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2xi8>) -> tensor<2xi8>, sym_name = "receive_no_source"}> ({
  ^bb0(%arg15: tensor<2xi8>):
    %14 = "shard.recv"(%arg15) <{grid = @grid0, grid_axes = array<i16: 0, 2>}> : (tensor<2xi8>) -> tensor<2xi8>
    "func.return"(%14) : (tensor<2xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2xi8>) -> tensor<2xi8>, sym_name = "reduce_static_root"}> ({
  ^bb0(%arg14: tensor<2xi8>):
    %13 = "shard.reduce"(%arg14) <{grid = @grid0, grid_axes = array<i16: 0, 2>, reduction = #shard<partial sum>, root = array<i64: 0, 1>}> : (tensor<2xi8>) -> tensor<2xi8>
    "func.return"(%13) : (tensor<2xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2xi8>, index) -> tensor<2xi8>, sym_name = "reduce_dynamic_root"}> ({
  ^bb0(%arg12: tensor<2xi8>, %arg13: index):
    %12 = "shard.reduce"(%arg12, %arg13) <{grid = @grid0, grid_axes = array<i16: 0, 2>, reduction = #shard<partial sum>, root = array<i64: 1, -9223372036854775808>}> : (tensor<2xi8>, index) -> tensor<2xi8>
    "func.return"(%12) : (tensor<2xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2xi8>) -> tensor<2xi16>, sym_name = "reduce_different_return_element_type"}> ({
  ^bb0(%arg11: tensor<2xi8>):
    %11 = "shard.reduce"(%arg11) <{grid = @grid0, grid_axes = array<i16: 0, 2>, reduction = #shard<partial sum>, root = array<i64: 0, 1>}> : (tensor<2xi8>) -> tensor<2xi16>
    "func.return"(%11) : (tensor<2xi16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3x4xf32>) -> tensor<3x1xf64>, sym_name = "reduce_scatter_static_dimensions"}> ({
  ^bb0(%arg10: tensor<3x4xf32>):
    %10 = "shard.reduce_scatter"(%arg10) <{grid = @grid0, grid_axes = array<i16: 2>, reduction = #shard<partial max>, scatter_dim = 1 : index}> : (tensor<3x4xf32>) -> tensor<3x1xf64>
    "func.return"(%10) : (tensor<3x1xf64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf32>) -> tensor<?xf64>, sym_name = "reduce_scatter_dynamic_dimensions"}> ({
  ^bb0(%arg9: tensor<?xf32>):
    %9 = "shard.reduce_scatter"(%arg9) <{grid = @grid3, grid_axes = array<i16: 0, 1>, reduction = #shard<partial sum>, scatter_dim = 0 : index}> : (tensor<?xf32>) -> tensor<?xf64>
    "func.return"(%9) : (tensor<?xf64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3x4xf32>) -> tensor<3x1xf32>, sym_name = "scatter_static_dimensions"}> ({
  ^bb0(%arg8: tensor<3x4xf32>):
    %8 = "shard.scatter"(%arg8) <{grid = @grid0, grid_axes = array<i16: 2>, root = array<i64: 1>, scatter_dim = 1 : index}> : (tensor<3x4xf32>) -> tensor<3x1xf32>
    "func.return"(%8) : (tensor<3x1xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf32>) -> tensor<?xf32>, sym_name = "scatter_dynamic_dimensions"}> ({
  ^bb0(%arg7: tensor<?xf32>):
    %7 = "shard.scatter"(%arg7) <{grid = @grid3, grid_axes = array<i16: 0, 1>, root = array<i64: 1, 2>, scatter_dim = 0 : index}> : (tensor<?xf32>) -> tensor<?xf32>
    "func.return"(%7) : (tensor<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8xi8>, index) -> tensor<1xi8>, sym_name = "scatter_dynamic_root"}> ({
  ^bb0(%arg5: tensor<8xi8>, %arg6: index):
    %6 = "shard.scatter"(%arg5, %arg6) <{grid = @grid0, grid_axes = array<i16: 0, 2>, root = array<i64: 1, -9223372036854775808>, scatter_dim = 0 : index}> : (tensor<8xi8>, index) -> tensor<1xi8>
    "func.return"(%6) : (tensor<1xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2xi8>) -> tensor<2xi8>, sym_name = "send_static_destination"}> ({
  ^bb0(%arg4: tensor<2xi8>):
    %5 = "shard.send"(%arg4) <{destination = array<i64: 0, 1>, grid = @grid0, grid_axes = array<i16: 0, 2>}> : (tensor<2xi8>) -> tensor<2xi8>
    "func.return"(%5) : (tensor<2xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2xi8>, index) -> tensor<2xi8>, sym_name = "send_dynamic_destination"}> ({
  ^bb0(%arg2: tensor<2xi8>, %arg3: index):
    %4 = "shard.send"(%arg2, %arg3) <{destination = array<i64: 1, -9223372036854775808>, grid = @grid0, grid_axes = array<i16: 0, 2>}> : (tensor<2xi8>, index) -> tensor<2xi8>
    "func.return"(%4) : (tensor<2xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2xi8>) -> tensor<2xi8>, sym_name = "shift"}> ({
  ^bb0(%arg1: tensor<2xi8>):
    %3 = "shard.shift"(%arg1) <{grid = @grid0, grid_axes = array<i16: 0, 2>, offset = -2 : i64, rotate, shift_axis = 2 : index}> : (tensor<2xi8>) -> tensor<2xi8>
    "func.return"(%3) : (tensor<2xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<12x12xi8>) -> (), sym_name = "update_halo"}> ({
  ^bb0(%arg0: memref<12x12xi8>):
    %0 = "arith.constant"() <{value = 2 : i64}> : () -> i64
    %1 = "shard.update_halo"(%arg0, %0) <{grid = @grid0, split_axes = #shard<axisarray[[0]]>, static_halo_sizes = array<i64: 2, -9223372036854775808>}> : (memref<12x12xi8>, i64) -> memref<12x12xi8>
    %2 = "shard.update_halo"(%1, %0) <{grid = @grid0, split_axes = #shard<axisarray[[0], [1]]>, static_halo_sizes = array<i64: 2, 2, -9223372036854775808, 2>}> : (memref<12x12xi8>, i64) -> memref<12x12xi8>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
