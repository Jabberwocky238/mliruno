//! shard 方言的类型；参数、写法同上游 ODS。

use crate::mlir;

/// 张量在网格上的切分
#[mlir::ty("shard.sharding")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShardingType;
