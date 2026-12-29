//! tensor 方言的分区（上游 `Tensor/Extensions/ShardingExtensions.cpp`）：`tensor.empty` / `tensor.splat` 这类按形状造张量的 op
//! （上游 `CreatorOpShardingInterface`）

use crate::consts::CtxBuild;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, OpId, Sym, Ty, TypeData, ValueId, Context};
use mlirformat::{AffineMap, Shaped};
use mlirformat::dialects::{shard, tensor};
use mlircontext::StaticSingleAssignment;

use super::{IteratorType, PartitionTable, Partition, Partitioner, Sharding};

pub(super) fn register(t: &mut PartitionTable) {
    t.add::<tensor::EmptyOp>().add::<tensor::SplatOp>();
}

fn rank(ctx: &Context, ty: Ty) -> usize {
    Shaped::dims_of(ty, ctx).map_or(0, |d| d.len())
}

/// 结果每一维一个并行轴
fn creator_iterators(ctx: &Context, ty: Ty) -> Vec<IteratorType> {
    vec![IteratorType::Parallel; rank(ctx, ty)]
}

/// 每个操作数与结果都是结果秩的恒等映射
fn creator_maps(ssa: &StaticSingleAssignment<'_>, op: OpId, ty: Ty) -> Vec<AffineMap> {
    let ctx = ssa.ctx();
    if !Shaped::tensor(ty, ctx).is_some() {
        return Vec::new();
    }
    let n = ssa.op(op).operands().len() + ssa.op(op).results().len();
    vec![AffineMap::identity(u32::try_from(rank(ctx, ty)).unwrap_or(0)); n]
}

/// 上游 `CreatorOpShardingInterface::partition`：结果按分片换成切后的类型；切出了新的动态维时，
/// 那一维的大小由 `shard.shard_shape` 按本设备的下标算出。`dynamic`：原 op 的动态维大小（分区后的值）；
/// `make`：用（动态维大小，结果类型）建出新 op
fn creator(ctx: &Context, p: &mut Partitioner<'_, '_>, op: OpId, res: Ty, dynamic: &[ValueId], result_shardings: &[Sharding], make: impl FnOnce(&mut Partitioner<'_, '_>, Vec<ValueId>, Ty) -> OpId) -> Result<Vec<ValueId>, String> {
    let s = result_shardings.first().cloned().unwrap_or_default();
    let new_ty = if rank(ctx, res) > 0 { p.shard_type(ctx, res, &s) } else { res.clone() };
    let (old, new) = (Shaped::dims_of(res, ctx).unwrap_or_default(), Shaped::dims_of(new_ty, ctx).unwrap_or_default());
    if !new.contains(&Shaped::DYNAMIC) {
        let c = p.clone_mapped(op);
        let h_ty = new_ty;
        p.set_result_type(c, 0, h_ty);
        return Ok(p.ssa().op(c).results().to_vec());
    }
    let grid_name = s.grid().map(String::from).ok_or_else(|| String::from("a sharding with a grid is required"))?;
    let grid = p.grid(&grid_name).unwrap_or_default();
    let mut shape: Option<OpId> = None;
    let mut sizes = Vec::new();
    let mut next = dynamic.iter();
    for i in 0..old.len() {
        if old[i] != Shaped::DYNAMIC && new.get(i) == Some(&Shaped::DYNAMIC) {
            let sh = match shape {
                Some(sh) => sh,
                None => {
                    let src = s.source().ok_or_else(|| String::from("the result sharding has no defining shard.sharding"))?;
                    let def = p.ssa().value(src).defining_op().ok_or_else(|| String::from("the result sharding has no defining shard.sharding"))?;
                    let sharding = p.clone_mapped(def);
                    let sharding = p.ssa().op(sharding).results()[0];
                    let symbol = AttrData::SymbolRef((vec![ctx.sym(&grid_name.clone())]).into());
                    let device = p.create(&shard::ProcessMultiIndexOp { grid: ctx.attr(symbol), result: vec![Ty::INDEX; grid.len()], ..Default::default() });
                    let device: Vec<ValueId> = p.ssa().op(device).results().to_vec();
                    let sh = p.create(&shard::ShardShapeOp {
                        dims: ctx.dense_i64(&old),
                        dims_dynamic: dynamic.to_vec(),
                        sharding,
                        device: ctx.dense_i64(&vec![Shaped::DYNAMIC; device.len()]),
                        device_dynamic: device,
                        result: vec![Ty::INDEX; old.len()],
                        ..Default::default()
                    });
                    shape = Some(sh);
                    sh
                }
            };
            sizes.push(p.ssa().op(sh).results()[i]);
        } else if old[i] == Shaped::DYNAMIC {
            if let Some(&v) = next.next() {
                sizes.push(v);
            }
        }
    }
    let c = make(p, sizes, new_ty);
    Ok(p.ssa().op(c).results().to_vec())
}

impl<'a> Partition<'a> for tensor::EmptyOp {
    fn loop_iterators(&self, ssa: &StaticSingleAssignment<'_>, _: OpId) -> Vec<IteratorType> {
        let ctx = ssa.ctx();
        creator_iterators(ctx, self.result)
    }

    fn indexing_maps(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Vec<AffineMap> {
        creator_maps(ssa, op, self.result)
    }

    fn partition(&self, ctx: &Context, p: &mut Partitioner<'_, 'a>, op: OpId, operands: &[ValueId], _: &[Sharding], result_shardings: &[Sharding]) -> Result<Vec<ValueId>, String> {
        let result_ty = self.result.clone();
        creator(ctx, p, op, result_ty, operands, result_shardings, |p, dynamic_sizes, result| p.create(&tensor::EmptyOp { dynamic_sizes, result: result, ..Default::default() }))
    }
}

impl<'a> Partition<'a> for tensor::SplatOp {
    fn loop_iterators(&self, ssa: &StaticSingleAssignment<'_>, _: OpId) -> Vec<IteratorType> {
        let ctx = ssa.ctx();
        creator_iterators(ctx, self.aggregate)
    }

    fn indexing_maps(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Vec<AffineMap> {
        creator_maps(ssa, op, self.aggregate)
    }

    fn partition(&self, ctx: &Context, p: &mut Partitioner<'_, 'a>, op: OpId, operands: &[ValueId], _: &[Sharding], result_shardings: &[Sharding]) -> Result<Vec<ValueId>, String> {
        let input = operands.first().copied().unwrap_or(self.input);
        let dynamic = operands.get(1..).unwrap_or(&[]).to_vec();
        let aggregate_ty = self.aggregate.clone();
        creator(ctx, p, op, aggregate_ty, &dynamic, result_shardings, move |p, dynamic_sizes, aggregate| p.create(&tensor::SplatOp { input, dynamic_sizes, aggregate: aggregate, ..Default::default() }))
    }
}
