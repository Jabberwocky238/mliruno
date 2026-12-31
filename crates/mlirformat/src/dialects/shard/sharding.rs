use super::*;

use mlircontext::{Attr, Context};

use crate::Const;

/// Define a sharding of a tensor.
#[mlir::op(
    "shard.sharding",
    format = "$grid `split_axes` `=` $split_axes (`halo_sizes` `=` index_list($dynamic_halo_sizes, $static_halo_sizes)^)? (`sharded_dims_offsets` `=` index_list($dynamic_sharded_dims_offsets, $static_sharded_dims_offsets)^)? attr-dict `:` type($result)",
    traits(Pure, I64(dynamic_sharded_dims_offsets, dynamic_halo_sizes), AnyTypeOf<Shard_Sharding>(result), Sharding(split_axes, static_halo_sizes, static_sharded_dims_offsets), DynamicMarkers(dynamic_halo_sizes, static_halo_sizes), DynamicMarkers(dynamic_sharded_dims_offsets, static_sharded_dims_offsets))
)]
pub struct ShardingOp {
    pub grid: Attr,
    pub split_axes: Attr,
    #[attr(dense = "i64", default = "{}")]
    pub static_sharded_dims_offsets: Option<Attr>,
    #[dtype(is = i64)]
    pub dynamic_sharded_dims_offsets: Vec<ValueId>,
    #[attr(dense = "i64", default = "{}")]
    pub static_halo_sizes: Option<Attr>,
    #[dtype(is = i64)]
    pub dynamic_halo_sizes: Vec<ValueId>,
    #[dtype(stripped = ShardingType)]
    pub result: Ty,
}

impl ShardingOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

impl ShardingOp {
    /// `split_axes` 的各组网格轴号（张量第 i 维切在哪些网格轴上）；读不出时为 `None`
    pub fn axes(&self, ctx: &Context) -> Option<Vec<Vec<i64>>> {
        crate::traits::Sharding::split_axes(ctx, self.split_axes)
    }

    /// `static_halo_sizes` 的值（没有为空）
    pub fn halo_sizes(&self, ctx: &Context) -> Vec<i64> {
        self.static_halo_sizes.and_then(|a| Const::ints_of(ctx, a)).unwrap_or_default()
    }

    /// `static_sharded_dims_offsets` 的值（没有为空）
    pub fn sharded_dims_offsets(&self, ctx: &Context) -> Vec<i64> {
        self.static_sharded_dims_offsets.and_then(|a| Const::ints_of(ctx, a)).unwrap_or_default()
    }
}

/// MLIR 的 `ShardingOp::getAsmResultNames`
fn names(_: &ShardingOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("sharding"))]
}
