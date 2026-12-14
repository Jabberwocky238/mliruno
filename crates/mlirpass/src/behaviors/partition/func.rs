//! func 方言的分区（上游 `Func/Extensions/ShardingExtensions.cpp`）

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{AffineMap, OpId, ValueId};
use mlirformat::dialects::func;
use mlirformat::SsaCfg;

use super::{parallel_iterators, trivially_shardable, IteratorType, Partition, Partitioner, Sharding};

/// 各维独立并行（上游 `IndependentParallelIteratorDomainShardingInterface`）
impl<'a> Partition<'a> for func::Return {
    fn loop_iterators(&self, ssa: &SsaCfg<'a>, op: OpId) -> Vec<IteratorType> {
        parallel_iterators(ssa, op)
    }

    fn indexing_maps(&self, _: &SsaCfg<'a>, _: OpId) -> Vec<AffineMap> {
        Vec::new()
    }

    fn partition(&self, p: &mut Partitioner<'_, 'a>, op: OpId, _: &[ValueId], _: &[Sharding], result_shardings: &[Sharding]) -> Result<Vec<ValueId>, String> {
        Ok(trivially_shardable(p, op, result_shardings))
    }
}
