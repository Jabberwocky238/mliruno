#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.sharding`: Define a sharding of a tensor.
///
/// The Sharding specifies how a tensor is sharded and distributed across the
/// process shard. It is typically used in a `shard.shard` operation.
/// The operation has the following attributes and operands:
///
/// 1. `grid`: this attribute is a FlatSymbolRefAttr that refers to the device
/// grid where the distributed tensor is placed. The symbol must resolve to a
/// `shard.grid` operation.
///
/// 2. `split_axes`: is an array composed of int64_t sub-arrays. The outer array's
/// maximum size is the `rank` of the related tensor. For the i-th sub-array, if
/// its value is [x, y], it indicates that the tensor's i-th dimension is splitted
/// along the x and y axes of the device grid.
///
/// 3. [Optional] Sizes of halos to be added for each sharded tensor dimension.
/// `halo_sizes` is provided as a flattened 1d array of i64s, 2 values for each
/// sharded dimension. `halo_sizes = [1, 2]` means that the first sharded dimension
/// gets an additional halo of size 1 at the start of the first dimension and a halo
/// size is 2 at its end. `halo_sizes = [1, 2, 2, 3]` defines halos for the first 2
/// sharded dimensions e.g. the first sharded dimension gets `[1,2]` halos and the
/// seconds gets `[2,3]` halos. `?` indicates dynamic halo sizes.
///
/// 4. [Optional] Offsets for each shard and sharded tensor dimension.
/// `sharded_dims_offsets` is provided as a flattened 1d array of i64s. For each
/// sharded tensor dimension the offsets (starting index) of all shards in that
/// dimension and an additional value for the end of the last shard are provided.
/// For a 1d sharding this means that position `i` has the exclusive prefix sum for
/// shard `i`, and since only contiguous sharding is supported, its inclusive prefix
/// sum is at position 'i+1'.
///
/// Assuming a 3d-tensor of shape 32x32x32 with the first 2 dimensions being sharded,
/// `sharded_dims_offsets` = [0, 24, 32, 0, 20, 32] means that the first device of
/// the device-grid will get a shard of shape 24x20x32 and the second device will get
/// a shard of shape 8x12x32. `?` indicates dynamic shard dimensions.
///
/// `halo_sizes` and `sharded_dims_offsets` are mutually exclusive.
///
/// Examples:
///
/// ```text
/// shard.grid @grid0(shape = 2x2x4)
/// shard.grid @grid1d_4(shape = 4)
///
/// // The tensor is fully replicated on @grid0.
/// // Currently, there must be at least one sub-array present in axes, even
/// // if it's empty. Otherwise, a parsing error will occur.
/// %sharding0 = shard.sharding @grid0 split_axes = [[]]
///
/// // The tensor is sharded on the first dimension along axis 0 of @grid0
/// %sharding1 = shard.sharding @grid0 split_axes = [[0]]
///
/// // Could be used for a shard.shard op
/// %sharded0 = shard.shard %arg0 to %sharding3 : tensor<4x8xf32>
///
/// // The tensor is sharded on its first dimension along axis 0 of @grid0 and
/// // and it has halo-sizes of 1 and 2 on the sharded dim.
/// %halo_sharding = shard.sharding @grid0 split_axes = [[0]] halo_sizes = [1, 2]
/// %sharded1 = shard.shard %arg0 to %halo_sharding : tensor<4x8xf32>
///
/// // The tensor is sharded on its second dimension along axis 0 of @grid1d_4
/// // and it has pre-defined shard sizes. The shards of the devices will have
/// // the following shapes: [4x2, 4x3, 4x4, 4x5]
/// %sharding4 = shard.sharding @grid1d_4 split_axes = [[], [0]] sharded_dims_offsets = [0, 2, 5, 9, 14]
/// %sharded2 = shard.shard %arg0 to %sharding4 : tensor<4x14xf32>
/// ```
#[mlir::op(
    "shard.sharding",
    asm_name = "sharding",
    format = "$grid `split_axes` `=` $split_axes (`halo_sizes` `=` custom<DynamicIndexList>($dynamic_halo_sizes, $static_halo_sizes)^)? (`sharded_dims_offsets` `=` custom<DynamicIndexList>($dynamic_sharded_dims_offsets, $static_sharded_dims_offsets)^)? attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        AttrSizedOperandSegments,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "grid" = C::FlatSymbolRef,
        "static_sharded_dims_offsets" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "static_halo_sizes" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        }
    ),
    types(
        "dynamic_sharded_dims_offsets" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
        "dynamic_halo_sizes" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
        "result" = Tp::Dialect("shard.sharding")
    )
)]
pub struct ShardingOp<'a> {
    #[slot(dynamic_sharded_dims_offsets_ty)]
    pub dynamic_sharded_dims_offsets: Vec<ValueId>,
    #[slot(dynamic_halo_sizes_ty)]
    pub dynamic_halo_sizes: Vec<ValueId>,
    pub grid: Attribute<'a>,
    #[attr(dialect = "shard.axisarray")]
    pub split_axes: Attribute<'a>,
    #[attr(dense = "i64", default = "{}")]
    pub static_sharded_dims_offsets: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}")]
    pub static_halo_sizes: Option<Attribute<'a>>,
    #[dtype(is = i64)]
    pub dynamic_sharded_dims_offsets_ty: Type<'a>,
    #[dtype(is = i64)]
    pub dynamic_halo_sizes_ty: Type<'a>,
    #[dtype(is = "!shard.sharding")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sharding_accept_0 {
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
        accept sharding_accept_1 {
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
        accept sharding_accept_2 {
            input: r#"shard.grid @grid0(shape = 2x2x4)
func.func @return_sharding(%arg0: tensor<2x4xf32>) -> (tensor<2x4xf32>, !shard.sharding) {
  %sharding = shard.sharding @grid0 split_axes = [[0, 1], [2]] : !shard.sharding
  return %arg0, %sharding : tensor<2x4xf32>, !shard.sharding
}

func.func @return_sharding_halos(%arg0: tensor<6x8xf32>) -> (tensor<6x8xf32>, !shard.sharding) {
  %sharding = shard.sharding @grid0 split_axes = [[0, 1], [2]] halo_sizes = [0, 4, 3, 1] : !shard.sharding
  return %arg0, %sharding : tensor<6x8xf32>, !shard.sharding
}

func.func @return_sharding_offs(%arg0: tensor<?x?xf32>) -> (tensor<?x?xf32>, !shard.sharding) {
  %sharding = shard.sharding @grid0 split_axes = [[0, 1], [2]] sharded_dims_offsets = [0, 3, 5, 7, 8, 0, 0, 5, 10, 16] : !shard.sharding
  return %arg0, %sharding : tensor<?x?xf32>, !shard.sharding
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x2x4)
  func.func @return_sharding(%arg0: tensor<2x4xf32>) -> (tensor<2x4xf32>, !shard.sharding) {
    %sharding = shard.sharding @grid0 split_axes = [[0, 1], [2]] : !shard.sharding
    return %arg0, %sharding : tensor<2x4xf32>, !shard.sharding
  }
  func.func @return_sharding_halos(%arg0: tensor<6x8xf32>) -> (tensor<6x8xf32>, !shard.sharding) {
    %sharding = shard.sharding @grid0 split_axes = [[0, 1], [2]] halo_sizes = [0, 4, 3, 1] : !shard.sharding
    return %arg0, %sharding : tensor<6x8xf32>, !shard.sharding
  }
  func.func @return_sharding_offs(%arg0: tensor<?x?xf32>) -> (tensor<?x?xf32>, !shard.sharding) {
    %sharding = shard.sharding @grid0 split_axes = [[0, 1], [2]] sharded_dims_offsets = [0, 3, 5, 7, 8, 0, 0, 5, 10, 16] : !shard.sharding
    return %arg0, %sharding : tensor<?x?xf32>, !shard.sharding
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 2, 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (tensor<2x4xf32>) -> (tensor<2x4xf32>, !shard.sharding), sym_name = "return_sharding"}> ({
  ^bb0(%arg2: tensor<2x4xf32>):
    %2 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0, 1], [2]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    "func.return"(%arg2, %2) : (tensor<2x4xf32>, !shard.sharding) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<6x8xf32>) -> (tensor<6x8xf32>, !shard.sharding), sym_name = "return_sharding_halos"}> ({
  ^bb0(%arg1: tensor<6x8xf32>):
    %1 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0, 1], [2]]>, static_halo_sizes = array<i64: 0, 4, 3, 1>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    "func.return"(%arg1, %1) : (tensor<6x8xf32>, !shard.sharding) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf32>) -> (tensor<?x?xf32>, !shard.sharding), sym_name = "return_sharding_offs"}> ({
  ^bb0(%arg0: tensor<?x?xf32>):
    %0 = "shard.sharding"() <{grid = @grid0, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0, 1], [2]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64: 0, 3, 5, 7, 8, 0, 0, 5, 10, 16>}> : () -> !shard.sharding
    "func.return"(%arg0, %0) : (tensor<?x?xf32>, !shard.sharding) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sharding_cover_0 {
            input: r#"shard.grid @grid4x4(shape = 4x4)
func.func @test_halo_sizes() -> !shard.sharding {
  %c2_i64 = arith.constant 2 : i64
  %sharding = shard.sharding @grid4x4 split_axes = [[0], [1]] halo_sizes = [1, %c2_i64, %c2_i64, 22] : !shard.sharding
  return %sharding : !shard.sharding
}
"#,
            custom: r#"module {
  shard.grid @grid4x4(shape = 4x4)
  func.func @test_halo_sizes() -> !shard.sharding {
    %c2_i64 = arith.constant 2 : i64
    %sharding = shard.sharding @grid4x4 split_axes = [[0], [1]] halo_sizes = [1, %c2_i64, %c2_i64, 22] : !shard.sharding
    return %sharding : !shard.sharding
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 4, 4>, sym_name = "grid4x4"}> : () -> ()
  "func.func"() <{function_type = () -> !shard.sharding, sym_name = "test_halo_sizes"}> ({
    %0 = "arith.constant"() <{value = 2 : i64}> : () -> i64
    %1 = "shard.sharding"(%0, %0) <{grid = @grid4x4, operandSegmentSizes = array<i32: 0, 2>, split_axes = #shard<axisarray[[0], [1]]>, static_halo_sizes = array<i64: 1, -9223372036854775808, -9223372036854775808, 22>, static_sharded_dims_offsets = array<i64>}> : (i64, i64) -> !shard.sharding
    "func.return"(%1) : (!shard.sharding) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sharding_cover_1 {
            input: r#"shard.grid @grid4x4(shape = 4x4)
func.func @test_shard_offs() -> !shard.sharding {
  %c2_i64 = arith.constant 2 : i64
  %sharding = shard.sharding @grid4x4 split_axes = [[0], [1]] sharded_dims_offsets = [0, 1, %c2_i64, 3, 4, 0, %c2_i64, 3, 4, 22] : !shard.sharding
  return %sharding : !shard.sharding
}
"#,
            custom: r#"module {
  shard.grid @grid4x4(shape = 4x4)
  func.func @test_shard_offs() -> !shard.sharding {
    %c2_i64 = arith.constant 2 : i64
    %sharding = shard.sharding @grid4x4 split_axes = [[0], [1]] sharded_dims_offsets = [0, 1, %c2_i64, 3, 4, 0, %c2_i64, 3, 4, 22] : !shard.sharding
    return %sharding : !shard.sharding
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 4, 4>, sym_name = "grid4x4"}> : () -> ()
  "func.func"() <{function_type = () -> !shard.sharding, sym_name = "test_shard_offs"}> ({
    %0 = "arith.constant"() <{value = 2 : i64}> : () -> i64
    %1 = "shard.sharding"(%0, %0) <{grid = @grid4x4, operandSegmentSizes = array<i32: 2, 0>, split_axes = #shard<axisarray[[0], [1]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64: 0, 1, -9223372036854775808, 3, 4, 0, -9223372036854775808, 3, 4, 22>}> : (i64, i64) -> !shard.sharding
    "func.return"(%1) : (!shard.sharding) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
