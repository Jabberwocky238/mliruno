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
#[mlir::op("shard.sharding", asm_name = "sharding", format = "$grid `split_axes` `=` $split_axes (`halo_sizes` `=` custom<DynamicIndexList>($dynamic_halo_sizes, $static_halo_sizes)^)? (`sharded_dims_offsets` `=` custom<DynamicIndexList>($dynamic_sharded_dims_offsets, $static_sharded_dims_offsets)^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable), effects(), ods("grid" = C::FlatSymbolRef, "static_sharded_dims_offsets" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "static_halo_sizes" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }))]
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
