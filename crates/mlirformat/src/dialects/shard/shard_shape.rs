#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.shard_shape`: Get the shard shape for a given process/device.
///
/// The device/process id is a multi-index of the device/process in the shard.
/// This operation might be used during partition when the shard shape depends
/// on (non-constant) values used in `shard.sharding`.
#[mlir::op(
    "shard.shard_shape",
    asm_name = "shard_shape",
    format = "`dims` `=` custom<DynamicIndexList>($dims_dynamic, $dims) `sharding` `=` $sharding `device` `=` custom<DynamicIndexList>($device_dynamic, $device) attr-dict `:` qualified(type($result))",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        AttrSizedOperandSegments,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "dims" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "device" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        }
    ),
    types(
        "dims_dynamic" = Tp::Index,
        "sharding" = Tp::Dialect("shard.sharding"),
        "device_dynamic" = Tp::Index,
        "result" = Tp::Index
    )
)]
pub struct ShardShapeOp<'a> {
    #[slot(dims_dynamic_ty)]
    pub dims_dynamic: Vec<ValueId>,
    #[slot(sharding_ty)]
    pub sharding: ValueId,
    #[slot(device_dynamic_ty)]
    pub device_dynamic: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub dims: Attribute<'a>,
    #[attr(dense = "i64")]
    pub device: Attribute<'a>,
    #[dtype(is = index)]
    pub dims_dynamic_ty: Type<'a>,
    #[dtype(is = "!shard.sharding")]
    pub sharding_ty: Type<'a>,
    #[dtype(is = index)]
    pub device_dynamic_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept shard_shape_upstream {
            input: r#"module attributes { mpi.dlti = #dlti.map<"MPI:comm_world_rank" = 24> } {

  shard.grid @grid0(shape = 3x4x5)
  
  // Notice: comm_world_rank/linear index 24 is multiindex [1, 0, 4] in @grid0

  // all shards are equal
  func.func @shard_shape_equal() -> (index, index, index) {
    %sharding = shard.sharding @grid0 split_axes = [[0], [1], [2]] : !shard.sharding
    %0:3 = shard.process_multi_index on @grid0 : index, index, index
    %c9 = arith.constant 9 : index
    %c12 = arith.constant 12 : index
    %1:3 = shard.shard_shape dims = [%c9, %c12, 15] sharding = %sharding device = [%0#0, %0#1, %0#2] : index, index, index
    return %1#0, %1#1, %1#2 : index, index, index
  }

  // last shard in last dim gets an extra element
  func.func @shard_shape_odd_1() -> (index, index, index) {
    %sharding = shard.sharding @grid0 split_axes = [[0], [1], [2]] : !shard.sharding
    %0:3 = shard.process_multi_index on @grid0 : index, index, index
    %c9 = arith.constant 9 : index
    %c12 = arith.constant 12 : index
    %1:3 = shard.shard_shape dims = [%c9, %c12, 16] sharding = %sharding device = [%0#0, %0#1, %0#2] : index, index, index
    return %1#0, %1#1, %1#2 : index, index, index
  }

  // In the second dimension the shard sizes are now [3 4 4 4]
  func.func @shard_shape_odd_2() -> (index, index, index) {
    %sharding = shard.sharding @grid0 split_axes = [[0], [1], [2]] : !shard.sharding
    %0:3 = shard.process_multi_index on @grid0 : index, index, index
    %c9 = arith.constant 9 : index
    %1:3 = shard.shard_shape dims = [%c9, 15, 15] sharding = %sharding device = [%0#0, %0#1, %0#2] : index, index, index
    return %1#0, %1#1, %1#2 : index, index, index
  }

  // In the first dimension the shard sizes are now [3 4 4]
  func.func @shard_shape_odd_3() -> (index, index, index) {
    %sharding = shard.sharding @grid0 split_axes = [[0], [1], [2]] : !shard.sharding
    %0:3 = shard.process_multi_index on @grid0 : index, index, index
    %1:3 = shard.shard_shape dims = [11, 12, 15] sharding = %sharding device = [%0#0, %0#1, %0#2] : index, index, index
    return %1#0, %1#1, %1#2 : index, index, index
  }

  // extract from sharded_dims_offsets
  func.func @shard_shape_sharded_dims_offs() -> (index, index, index) {
    %sharding = shard.sharding @grid0 split_axes = [[0], [1], [2]]
        sharded_dims_offsets = [0, 1, 4, 9, 0, 2, 6, 12, 12, 0, 3, 6, 9, 12, 15]: !shard.sharding
    %0:3 = shard.process_multi_index on @grid0 : index, index, index
    %c9 = arith.constant 9 : index
    %c12 = arith.constant 12 : index
    %1:3 = shard.shard_shape dims = [%c9, %c12, 15] sharding = %sharding device = [%0#0, %0#1, %0#2] : index, index, index
    return %1#0, %1#1, %1#2 : index, index, index
  }
}
"#,
            custom: r#"module attributes {mpi.dlti = #dlti.map<"MPI:comm_world_rank" = 24 : i64>} {
  shard.grid @grid0(shape = 3x4x5)
  func.func @shard_shape_equal() -> (index, index, index) {
    %sharding = shard.sharding @grid0 split_axes = [[0], [1], [2]] : !shard.sharding
    %proc_linear_idx:3 = shard.process_multi_index on @grid0 : index, index, index
    %c9 = arith.constant 9 : index
    %c12 = arith.constant 12 : index
    %shard_shape:3 = shard.shard_shape dims = [%c9, %c12, 15] sharding = %sharding device = [%proc_linear_idx#0, %proc_linear_idx#1, %proc_linear_idx#2] : index, index, index
    return %shard_shape#0, %shard_shape#1, %shard_shape#2 : index, index, index
  }
  func.func @shard_shape_odd_1() -> (index, index, index) {
    %sharding = shard.sharding @grid0 split_axes = [[0], [1], [2]] : !shard.sharding
    %proc_linear_idx:3 = shard.process_multi_index on @grid0 : index, index, index
    %c9 = arith.constant 9 : index
    %c12 = arith.constant 12 : index
    %shard_shape:3 = shard.shard_shape dims = [%c9, %c12, 16] sharding = %sharding device = [%proc_linear_idx#0, %proc_linear_idx#1, %proc_linear_idx#2] : index, index, index
    return %shard_shape#0, %shard_shape#1, %shard_shape#2 : index, index, index
  }
  func.func @shard_shape_odd_2() -> (index, index, index) {
    %sharding = shard.sharding @grid0 split_axes = [[0], [1], [2]] : !shard.sharding
    %proc_linear_idx:3 = shard.process_multi_index on @grid0 : index, index, index
    %c9 = arith.constant 9 : index
    %shard_shape:3 = shard.shard_shape dims = [%c9, 15, 15] sharding = %sharding device = [%proc_linear_idx#0, %proc_linear_idx#1, %proc_linear_idx#2] : index, index, index
    return %shard_shape#0, %shard_shape#1, %shard_shape#2 : index, index, index
  }
  func.func @shard_shape_odd_3() -> (index, index, index) {
    %sharding = shard.sharding @grid0 split_axes = [[0], [1], [2]] : !shard.sharding
    %proc_linear_idx:3 = shard.process_multi_index on @grid0 : index, index, index
    %shard_shape:3 = shard.shard_shape dims = [11, 12, 15] sharding = %sharding device = [%proc_linear_idx#0, %proc_linear_idx#1, %proc_linear_idx#2] : index, index, index
    return %shard_shape#0, %shard_shape#1, %shard_shape#2 : index, index, index
  }
  func.func @shard_shape_sharded_dims_offs() -> (index, index, index) {
    %sharding = shard.sharding @grid0 split_axes = [[0], [1], [2]] sharded_dims_offsets = [0, 1, 4, 9, 0, 2, 6, 12, 12, 0, 3, 6, 9, 12, 15] : !shard.sharding
    %proc_linear_idx:3 = shard.process_multi_index on @grid0 : index, index, index
    %c9 = arith.constant 9 : index
    %c12 = arith.constant 12 : index
    %shard_shape:3 = shard.shard_shape dims = [%c9, %c12, 15] sharding = %sharding device = [%proc_linear_idx#0, %proc_linear_idx#1, %proc_linear_idx#2] : index, index, index
    return %shard_shape#0, %shard_shape#1, %shard_shape#2 : index, index, index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 3, 4, 5>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = () -> (index, index, index), sym_name = "shard_shape_equal"}> ({
    %17 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0], [1], [2]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %18:3 = "shard.process_multi_index"() <{axes = array<i16>, grid = @grid0}> : () -> (index, index, index)
    %19 = "arith.constant"() <{value = 9 : index}> : () -> index
    %20 = "arith.constant"() <{value = 12 : index}> : () -> index
    %21:3 = "shard.shard_shape"(%19, %20, %17, %18#0, %18#1, %18#2) <{device = array<i64: -9223372036854775808, -9223372036854775808, -9223372036854775808>, dims = array<i64: -9223372036854775808, -9223372036854775808, 15>, operandSegmentSizes = array<i32: 2, 1, 3>}> : (index, index, !shard.sharding, index, index, index) -> (index, index, index)
    "func.return"(%21#0, %21#1, %21#2) : (index, index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (index, index, index), sym_name = "shard_shape_odd_1"}> ({
    %12 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0], [1], [2]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %13:3 = "shard.process_multi_index"() <{axes = array<i16>, grid = @grid0}> : () -> (index, index, index)
    %14 = "arith.constant"() <{value = 9 : index}> : () -> index
    %15 = "arith.constant"() <{value = 12 : index}> : () -> index
    %16:3 = "shard.shard_shape"(%14, %15, %12, %13#0, %13#1, %13#2) <{device = array<i64: -9223372036854775808, -9223372036854775808, -9223372036854775808>, dims = array<i64: -9223372036854775808, -9223372036854775808, 16>, operandSegmentSizes = array<i32: 2, 1, 3>}> : (index, index, !shard.sharding, index, index, index) -> (index, index, index)
    "func.return"(%16#0, %16#1, %16#2) : (index, index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (index, index, index), sym_name = "shard_shape_odd_2"}> ({
    %8 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0], [1], [2]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %9:3 = "shard.process_multi_index"() <{axes = array<i16>, grid = @grid0}> : () -> (index, index, index)
    %10 = "arith.constant"() <{value = 9 : index}> : () -> index
    %11:3 = "shard.shard_shape"(%10, %8, %9#0, %9#1, %9#2) <{device = array<i64: -9223372036854775808, -9223372036854775808, -9223372036854775808>, dims = array<i64: -9223372036854775808, 15, 15>, operandSegmentSizes = array<i32: 1, 1, 3>}> : (index, !shard.sharding, index, index, index) -> (index, index, index)
    "func.return"(%11#0, %11#1, %11#2) : (index, index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (index, index, index), sym_name = "shard_shape_odd_3"}> ({
    %5 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0], [1], [2]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %6:3 = "shard.process_multi_index"() <{axes = array<i16>, grid = @grid0}> : () -> (index, index, index)
    %7:3 = "shard.shard_shape"(%5, %6#0, %6#1, %6#2) <{device = array<i64: -9223372036854775808, -9223372036854775808, -9223372036854775808>, dims = array<i64: 11, 12, 15>, operandSegmentSizes = array<i32: 0, 1, 3>}> : (!shard.sharding, index, index, index) -> (index, index, index)
    "func.return"(%7#0, %7#1, %7#2) : (index, index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (index, index, index), sym_name = "shard_shape_sharded_dims_offs"}> ({
    %0 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0], [1], [2]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64: 0, 1, 4, 9, 0, 2, 6, 12, 12, 0, 3, 6, 9, 12, 15>}> : () -> !shard.sharding
    %1:3 = "shard.process_multi_index"() <{axes = array<i16>, grid = @grid0}> : () -> (index, index, index)
    %2 = "arith.constant"() <{value = 9 : index}> : () -> index
    %3 = "arith.constant"() <{value = 12 : index}> : () -> index
    %4:3 = "shard.shard_shape"(%2, %3, %0, %1#0, %1#1, %1#2) <{device = array<i64: -9223372036854775808, -9223372036854775808, -9223372036854775808>, dims = array<i64: -9223372036854775808, -9223372036854775808, 15>, operandSegmentSizes = array<i32: 2, 1, 3>}> : (index, index, !shard.sharding, index, index, index) -> (index, index, index)
    "func.return"(%4#0, %4#1, %4#2) : (index, index, index) -> ()
  }) : () -> ()
}) {mpi.dlti = #dlti.map<"MPI:comm_world_rank" = 24 : i64>} : () -> ()

"#,
        }
        accept shard_shape_cover_0 {
            input: r#"shard.grid @grid0(shape = 2x2x4)
func.func @grid_shard_shape() {
  %c3 = arith.constant 3 : index
  %s = shard.sharding @grid0 split_axes = [[]] : !shard.sharding
  %shp:2 = shard.shard_shape dims = [8, %c3] sharding = %s device = [%c3] : index, index
  %shp1:2 = shard.shard_shape dims = [8, 4] sharding = %s device = [3] : index, index
  return
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x2x4)
  func.func @grid_shard_shape() {
    %c3 = arith.constant 3 : index
    %sharding = shard.sharding @grid0 split_axes = [[]] : !shard.sharding
    %shard_shape:2 = shard.shard_shape dims = [8, %c3] sharding = %sharding device = [%c3] : index, index
    %shard_shape_0:2 = shard.shard_shape dims = [8, 4] sharding = %sharding device = [3] : index, index
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 2, 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "grid_shard_shape"}> ({
    %0 = "arith.constant"() <{value = 3 : index}> : () -> index
    %1 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %2:2 = "shard.shard_shape"(%0, %1, %0) <{device = array<i64: -9223372036854775808>, dims = array<i64: 8, -9223372036854775808>, operandSegmentSizes = array<i32: 1, 1, 1>}> : (index, !shard.sharding, index) -> (index, index)
    %3:2 = "shard.shard_shape"(%1) <{device = array<i64: 3>, dims = array<i64: 8, 4>, operandSegmentSizes = array<i32: 0, 1, 0>}> : (!shard.sharding) -> (index, index)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
