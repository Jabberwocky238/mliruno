//! 行为"分区"（Partition）：经 shard-partition 检验——登记了才按分片切结果类型，没登记的全复制。
//! 每个用例一个检验点。

use mlircontext::{Context, OpId, ValueId};
use mlirformat::AffineMap;
use mlircontext::StaticSingleAssignment;
use mlirpass::{Behaviors, IteratorType, Partition, Partitioner, ShardPartition, SharedPartition, Sharding, trivially_shardable};

use crate::run_with;
use crate::test_dialect::{Clamp, Copy};

/// test.clamp：逐元素，按结果分片切
impl<'a> Partition<'a> for Clamp {
    fn loop_iterators(&self, _: &StaticSingleAssignment<'_>, _: OpId) -> Vec<IteratorType> {
        vec![IteratorType::Parallel]
    }

    fn indexing_maps(&self, _: &StaticSingleAssignment<'_>, _: OpId) -> Vec<AffineMap> {
        vec![AffineMap::identity(1), AffineMap::identity(1)]
    }

    fn partition(&self, ctx: &Context, p: &mut Partitioner<'_, 'a>, op: OpId, _: &[ValueId], _: &[Sharding], result_shardings: &[Sharding]) -> Result<Vec<ValueId>, String> {
        Ok(trivially_shardable(ctx, p, op, result_shardings))
    }
}

/// `op` 夹在按第 0 维切成两片的 shard.shard 之间
fn partition(op: &str, setup: impl FnOnce(&mut Behaviors)) -> String {
    let src = format!(
        "module {{
shard.grid @grid_1d(shape = 2)
func.func @f(%arg0: tensor<2xi32>) -> tensor<2xi32> {{
  %s = shard.sharding @grid_1d split_axes = [[0]] : !shard.sharding
  %a0 = shard.shard %arg0 to %s : tensor<2xi32>
  %a = shard.shard %a0 to %s annotate_for_users : tensor<2xi32>
  %b = {op} %a : tensor<2xi32>
  %c0 = shard.shard %b to %s : tensor<2xi32>
  %c = shard.shard %c0 to %s annotate_for_users : tensor<2xi32>
  return %c : tensor<2xi32>
}}
}}
"
    );
    run_with(ShardPartition::new(), setup, &src)
}

#[test]
fn unregistered_op_fully_replicated() {
    let out = partition("test.copy", |_| {});
    assert!(out.contains(": tensor<2xi32>") && out.contains("test.copy"), "{out}");
    assert!(!out.contains("test.copy %arg0 : tensor<1xi32>"), "{out}");
}

#[test]
fn shared_trivial_shards_result() {
    let out = partition("test.copy", |b| {
        b.op::<Copy>().partition_shared(SharedPartition::Trivial);
    });
    assert!(out.contains("test.copy %arg0 : tensor<1xi32>"), "{out}");
}

#[test]
fn shared_replicated_keeps_full_result() {
    let out = partition("test.copy", |b| {
        b.op::<Copy>().partition_shared(SharedPartition::Replicated);
    });
    assert!(!out.contains("test.copy %arg0 : tensor<1xi32>"), "{out}");
}

#[test]
fn registered_partition_shards_result() {
    let out = partition("test.clamp", |b| {
        b.op::<Clamp>().partition();
    });
    assert!(out.contains("test.clamp %arg0 : tensor<1xi32>"), "{out}");
}

#[test]
fn unregistered_partition_fully_replicated() {
    let out = partition("test.clamp", |_| {});
    assert!(!out.contains("test.clamp %arg0 : tensor<1xi32>"), "{out}");
}
