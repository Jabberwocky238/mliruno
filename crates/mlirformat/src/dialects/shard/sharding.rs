use super::*;

/// Define a sharding of a tensor.
#[mlir::op(
    "shard.sharding",
    asm_names = names,
    format = "$grid `split_axes` `=` $split_axes (`halo_sizes` `=` index_list($dynamic_halo_sizes, $static_halo_sizes)^)? (`sharded_dims_offsets` `=` index_list($dynamic_sharded_dims_offsets, $static_sharded_dims_offsets)^)? attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, NoMemoryEffect, I64(dynamic_sharded_dims_offsets, dynamic_halo_sizes), AnyTypeOf<Shard_Sharding>(result), Sharding(split_axes, static_halo_sizes, static_sharded_dims_offsets))
)]
pub struct ShardingOp {
    pub grid: Attribute<'static>,
    pub split_axes: Attribute<'static>,
    #[attr(dense = "i64", default = "{}")]
    pub static_sharded_dims_offsets: Option<Attribute<'static>>,
    #[dtype(is = i64)]
    pub dynamic_sharded_dims_offsets: Vec<ValueId>,
    #[attr(dense = "i64", default = "{}")]
    pub static_halo_sizes: Option<Attribute<'static>>,
    #[dtype(is = i64)]
    pub dynamic_halo_sizes: Vec<ValueId>,
    #[dtype(stripped = "!shard.sharding")]
    pub result: Type<'static>,
}

impl ShardingOp {
    /// `split_axes` 的各组网格轴号（张量第 i 维切在哪些网格轴上）；读不出时为 `None`
    pub fn axes(&self) -> Option<Vec<Vec<i64>>> {
        super::constraints::split_axes(&self.split_axes)
    }

    /// `static_halo_sizes` 的值（没有为空）
    pub fn halo_sizes(&self) -> Vec<i64> {
        self.static_halo_sizes.as_ref().and_then(Attribute::dense_values).unwrap_or_default()
    }

    /// `static_sharded_dims_offsets` 的值（没有为空）
    pub fn sharded_dims_offsets(&self) -> Vec<i64> {
        self.static_sharded_dims_offsets.as_ref().and_then(Attribute::dense_values).unwrap_or_default()
    }
}

/// MLIR 的 `ShardingOp::getAsmResultNames`
fn names(_: &ShardingOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("sharding"))]
}
