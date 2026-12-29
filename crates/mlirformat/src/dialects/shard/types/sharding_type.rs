use crate::mlir;

/// 张量在网格上的切分
#[mlir::ty(
    "shard.sharding",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShardingType;
