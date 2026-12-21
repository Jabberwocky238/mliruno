use super::*;

/// Get the sharding of the given tensor.
#[mlir::op(
    "shard.get_sharding",
    format = "$source attr-dict `:` type($source) `->` type($result)",
    traits(Pure, AnyRankedTensor(source), AnyTypeOf<Shard_Sharding>(result))
)]
pub struct GetShardingOp {
    pub source: ValueId,
    #[dtype(stripped = "!shard.sharding")]
    pub result: Ty,
}
