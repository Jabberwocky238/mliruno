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

/// MLIR 的 `ShardingOp::getAsmResultNames`
fn names(_: &ShardingOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("sharding"))]
}
