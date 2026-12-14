//! bufferization 方言的分区（上游 `Bufferization/Extensions/ShardingExtensions.cpp`）

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{AffineMap, OpId, ValueId};
use mlirformat::dialects::bufferization;
use mlirformat::SsaCfg;

use super::{elementwise_iterators, identity_maps, parallel_iterators, trivially_shardable, IteratorType, Partition, Partitioner, Sharding};

/// 各维独立并行（上游 `IndependentParallelIteratorDomainShardingInterface`）
impl<'a> Partition<'a> for bufferization::AllocTensorOp {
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

/// 各维独立并行（上游 `IndependentParallelIteratorDomainShardingInterface`）
impl<'a> Partition<'a> for bufferization::DeallocTensorOp {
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

/// 逐元素（上游 `ElementwiseShardingInterface`）
impl<'a> Partition<'a> for bufferization::MaterializeInDestinationOp {
    fn loop_iterators(&self, ssa: &SsaCfg<'a>, op: OpId) -> Vec<IteratorType> {
        elementwise_iterators(ssa, op)
    }

    fn indexing_maps(&self, ssa: &SsaCfg<'a>, op: OpId) -> Vec<AffineMap> {
        identity_maps(ssa, op)
    }

    fn partition(&self, p: &mut Partitioner<'_, 'a>, op: OpId, _: &[ValueId], _: &[Sharding], result_shardings: &[Sharding]) -> Result<Vec<ValueId>, String> {
        Ok(trivially_shardable(p, op, result_shardings))
    }
}
