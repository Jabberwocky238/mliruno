//! tensor 方言的分区（上游 `Tensor/Extensions/ShardingExtensions.cpp`）：`tensor.empty` / `tensor.splat` 这类按形状造张量的 op
//! （上游 `CreatorOpShardingInterface`）

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, OpId, Sym, Ty, TypeData, ValueId};
use mlirformat::AffineMap;
use mlirformat::dialects::{shard, tensor};
use StaticSingleAssignment;

use super::{IteratorType, PartitionTable, Partition, Partitioner, Sharding};

pub(super) fn register(t: &mut PartitionTable) {
    t.add::<tensor::EmptyOp>().add::<tensor::SplatOp>();
}

fn rank(ty: Ty) -> usize {
    ty.dims().map_or(0, |d| d.len())
}

/// 结果每一维一个并行轴
fn creator_iterators(ty: Ty) -> Vec<IteratorType> {
    vec![IteratorType::Parallel; rank(ty)]
}

/// 每个操作数与结果都是结果秩的恒等映射
fn creator_maps(ssa: &StaticSingleAssignment<'_>, op: OpId, ty: Ty) -> Vec<AffineMap> {
    if !matches!(ty, TypeData::Shaped(s) if s.kind == mlircontext::ShapedKind::Tensor) {
        return Vec::new();
    }
    let n = ssa.op(op).operands().len() + ssa.op(op).results().len();
    vec![AffineMap::identity(u32::try_from(rank(ty)).unwrap_or(0)); n]
}

/// 上游 `CreatorOpShardingInterface::partition`：结果按分片换成切后的类型；切出了新的动态维时，
/// 那一维的大小由 `shard.shard_shape` 按本设备的下标算出。`dynamic`：原 op 的动态维大小（分区后的值）；
/// `make`：用（动态维大小，结果类型）建出新 op
fn creator(p: &mut Partitioner<'_, '_>, op: OpId, res: Ty, dynamic: &[ValueId], result_shardings: &[Sharding], make: impl FnOnce(&mut Partitioner<'_, '_>, Vec<ValueId>, Ty) -> OpId) -> Result<Vec<ValueId>, String> {
    use IntoStatic;
    let s = result_shardings.first().cloned().unwrap_or_default();
    let new_ty = if rank(res) > 0 { p.shard_type(res, &s) } else { res.clone().into_static() };
    let (old, new) = (res.dims().unwrap_or_default(), new_ty.dims().unwrap_or_default());
    if !new.contains(&Dim::DYNAMIC) {
        let c = p.clone_mapped(op);
        let h_ty = p.ssa().cfg().interners().legacy_ty(&new_ty);
        p.set_result_type(c, 0, h_ty);
        return Ok(p.ssa().op(c).results().to_vec());
    }
    let grid_name = s.grid().map(String::from).ok_or_else(|| String::from("a sharding with a grid is required"))?;
    let grid = p.grid(&grid_name).unwrap_or_default();
    let mut shape: Option<OpId> = None;
    let mut sizes = Vec::new();
    let mut next = dynamic.iter();
    for i in 0..old.len() {
        if old[i] != Dim::DYNAMIC && new.get(i) == Some(&Dim::DYNAMIC) {
            let sh = match shape {
                Some(sh) => sh,
                None => {
                    let src = s.source().ok_or_else(|| String::from("the result sharding has no defining shard.sharding"))?;
                    let def = p.ssa().value(src).defining_op().ok_or_else(|| String::from("the result sharding has no defining shard.sharding"))?;
                    let sharding = p.clone_mapped(def);
                    let sharding = p.ssa().op(sharding).result(0);
                    let symbol = AttrData::SymbolRef(vec![Str::from(grid_name.clone())]);
                    let device = p.create(&shard::ProcessMultiIndexOp { grid: symbol, result: vec![Ty::INDEX; grid.len()], ..Default::default() });
                    let device: Vec<ValueId> = p.ssa().op(device).results().to_vec();
                    let sh = p.create(&shard::ShardShapeOp {
                        dims: Attribute::dense_i64(&old),
                        dims_dynamic: dynamic.to_vec(),
                        sharding,
                        device: Attribute::dense_i64(&vec![Dim::DYNAMIC; device.len()]),
                        device_dynamic: device,
                        result: vec![Ty::INDEX; old.len()],
                        ..Default::default()
                    });
                    shape = Some(sh);
                    sh
                }
            };
            sizes.push(p.ssa().op(sh).result(i));
        } else if old[i] == Dim::DYNAMIC {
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
        creator_iterators(ssa.cfg().interners().legacy_type(self.result))
    }

    fn indexing_maps(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Vec<AffineMap> {
        creator_maps(ssa, op, ssa.cfg().interners().legacy_type(self.result))
    }

    fn partition(&self, p: &mut Partitioner<'_, 'a>, op: OpId, operands: &[ValueId], _: &[Sharding], result_shardings: &[Sharding]) -> Result<Vec<ValueId>, String> {
        let result_ty = p.ssa().cfg().interners().legacy_type(self.result).clone();
        creator(p, op, &result_ty, operands, result_shardings, |p, dynamic_sizes, result| p.create(&tensor::EmptyOp { dynamic_sizes, result: p.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }))
    }
}

impl<'a> Partition<'a> for tensor::SplatOp {
    fn loop_iterators(&self, ssa: &StaticSingleAssignment<'_>, _: OpId) -> Vec<IteratorType> {
        creator_iterators(ssa.cfg().interners().legacy_type(self.aggregate))
    }

    fn indexing_maps(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Vec<AffineMap> {
        creator_maps(ssa, op, ssa.cfg().interners().legacy_type(self.aggregate))
    }

    fn partition(&self, p: &mut Partitioner<'_, 'a>, op: OpId, operands: &[ValueId], _: &[Sharding], result_shardings: &[Sharding]) -> Result<Vec<ValueId>, String> {
        let input = operands.first().copied().unwrap_or(self.input);
        let dynamic = operands.get(1..).unwrap_or(&[]).to_vec();
        let aggregate_ty = p.ssa().cfg().interners().legacy_type(self.aggregate).clone();
        creator(p, op, &aggregate_ty, &dynamic, result_shardings, move |p, dynamic_sizes, aggregate| p.create(&tensor::SplatOp { input, dynamic_sizes, aggregate: p.ssa().cfg().interners().legacy_ty(&aggregate), ..Default::default() }))
    }
}
