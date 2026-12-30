//! linalg 方言的分区（上游 `Linalg/Transforms/ShardingInterfaceImpl.cpp`）：结构化 op（`linalg.generic` 与全部命名 op）。
//!
//! - indexing map 都得是投影置换；按操作数 / 结果的分片定出每个循环轴切在哪些网格轴上；
//! - 归约轴没被切：克隆后结果换成切后的类型；
//! - 归约轴被切了：只让归约组里的第一个进程用原来的 init，其余进程的 init 填归约单位元（`scf.if` + `linalg.fill`），
//!   克隆后每个结果再沿这些网格轴 `shard.all_reduce`。

use mlircontext::AttrTrait;
use crate::consts::CtxBuild;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::{AttrData, Op, OpId, RegionId, Ty, ValueId, Context};
use mlirformat::{AffineExpr, AffineMap, ApInt, Const, Shaped};
use mlirformat::dialects::linalg::{NamedParts, NamedStructured};
use mlirformat::dialects::{arith, linalg, scf, shard, tensor};
use mlircontext::StaticSingleAssignment;
use mlirformat::Typed;

use super::{trivially_shardable, Handler, IteratorType, Partition, PartitionTable, Partitioner, Sharding};
use crate::behaviors::Combiner;
use crate::passes::{upstream_named, NamedOps};

pub(super) fn register(t: &mut PartitionTable) {
    t.add::<linalg::Generic>();
    upstream_named(t);
}

impl NamedOps for PartitionTable {
    fn named<T: Op + NamedStructured + 'static>(&mut self) {
        self.table.push(Typed::<T>::name(), Box::new(Named::<T>(PhantomData)));
    }
}

/// 命名 op 的表项：经 `NamedStructured` 取结构化部件（上游 `StructuredOpShardingInterface<Op>`）
struct Named<T>(PhantomData<fn() -> T>);

impl<T: Op + NamedStructured> Handler for Named<T> {
    fn partition(&self, ctx: &Context, p: &mut Partitioner<'_, '_>, op: OpId, operands: &[ValueId], operand_shardings: &[Sharding], result_shardings: &[Sharding]) -> Option<Result<Vec<ValueId>, String>> {
        let t = p.ssa().op(op).get::<T>()?;
        let v = View::named(p.ssa(), t.parts(p.ssa()));
        Some(partition(ctx, p, op, &v, operands, operand_shardings, result_shardings))
    }
}

/// 结构化 op 分区要用的部分（上游 `LinalgOp`）
struct View {
    inputs: usize,
    outputs: Vec<ValueId>,
    /// 各操作数（`ins` 再 `outs`）的 indexing map
    maps: Vec<AffineMap>,
    iterators: Vec<IteratorType>,
    region: RegionId,
}

fn rank_of(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> u32 {
    let ctx = ssa.ctx();
    Shaped::of(ssa.value(v).ty(), ctx).and_then(|s| s.shape).map_or(0, |d| u32::try_from(d.len()).unwrap_or(0))
}

impl View {
    /// 命名 op：没有 maps 的逐元素 op 按秩取恒等（标量、0 维取空）；输出的 map 用到的维为并行轴，其余为归约轴（同 OpDSL）
    fn named(ssa: &StaticSingleAssignment<'_>, p: NamedParts<'_>) -> Self {
        let maps = p.maps.clone().unwrap_or_else(|| {
            let n = p.outputs.first().map_or(0, |&o| rank_of(ssa, o));
            p.inputs.iter().chain(p.outputs).map(|&v| if rank_of(ssa, v) == 0 { AffineMap { dims: n, syms: 0, results: Vec::new() } } else { AffineMap::identity(n) }).collect()
        });
        let dims = maps.first().map_or(0, |m| m.dims);
        let outs = &maps[p.inputs.len().min(maps.len())..];
        let iterators = (0..dims).map(|d| if outs.iter().any(|m| m.uses_dim(d)) { IteratorType::Parallel } else { IteratorType::Reduction }).collect();
        Self { inputs: p.inputs.len(), outputs: p.outputs.to_vec(), maps, iterators, region: p.region }
    }

    fn generic(ctx: &Context, g: &linalg::Generic) -> Self {
        let maps = NamedParts::maps_of(ctx, g.indexing_maps).unwrap_or_default();
        let iterators = match ctx.attr_data(g.iterator_types) {
            AttrData::Array(xs) => xs
                .iter()
                .map(|x| if mlirformat::dialects::linalg::IteratorType::of(*x, ctx) == Some(mlirformat::dialects::linalg::IteratorType::reduction) { IteratorType::Reduction } else { IteratorType::Parallel })
                .collect(),
            _ => Vec::new(),
        };
        Self { inputs: g.inputs.len(), outputs: g.outputs.clone(), maps, iterators, region: g.region }
    }
}

impl<'a> Partition<'a> for linalg::Generic {
    fn loop_iterators(&self, ssa: &StaticSingleAssignment<'_>, _: OpId) -> Vec<IteratorType> {
        let ctx = ssa.ctx();
        View::generic(ctx, self).iterators
    }

    /// 上游：操作数的 maps 再接上各 init 的 map（作为结果的 map）
    fn indexing_maps(&self, ssa: &StaticSingleAssignment<'_>, _: OpId) -> Vec<AffineMap> {
        let ctx = ssa.ctx();
        let v = View::generic(ctx, self);
        let mut maps = v.maps.clone();
        maps.extend_from_slice(&v.maps[v.inputs.min(v.maps.len())..]);
        maps
    }

    fn partition(&self, ctx: &Context, p: &mut Partitioner<'_, 'a>, op: OpId, operands: &[ValueId], operand_shardings: &[Sharding], result_shardings: &[Sharding]) -> Result<Vec<ValueId>, String> {
        partition(ctx, p, op, &View::generic(ctx, self), operands, operand_shardings, result_shardings)
    }
}

/// 上游 `getGridAxisAssignmentForLoopIterators`：每个循环轴切在哪些网格轴上（没有的为空）
fn loop_axes(v: &View, operand_shardings: &[Sharding], result_shardings: &[Sharding]) -> Vec<Vec<i64>> {
    let mut assign: Vec<Option<Vec<i64>>> = vec![None; v.iterators.len()];
    let result_maps = &v.maps[v.inputs.min(v.maps.len())..];
    let pairs = operand_shardings.iter().zip(&v.maps).chain(result_shardings.iter().zip(result_maps));
    for (s, m) in pairs {
        if s.grid().is_none() {
            continue;
        }
        for (axes, e) in s.split_axes.iter().zip(&m.results) {
            if let AffineExpr::Dim(d) = e {
                let slot = &mut assign[*d as usize];
                if slot.is_none() {
                    *slot = Some(axes.clone());
                }
            }
        }
    }
    assign.into_iter().map(Option::unwrap_or_default).collect()
}

/// 归约的合并 op（上游 `matchReduction` 只有一个合并 op 时）：`linalg.yield` 的第 0 个值由它算出，且它直接用输出块参数
fn combiner(ssa: &StaticSingleAssignment<'_>, v: &View) -> Option<OpId> {
    let &b = ssa.region(v.region).blocks().first()?;
    let out = *ssa.block(b).args().get(v.inputs)?;
    let y = ssa.block(b).last_op()?;
    let c = ssa.value(*ssa.op(y).operands().first()?).defining_op()?;
    let uses = ssa.value(out).uses();
    (ssa.op(c).operands().contains(&out) && uses.len() == 1 && uses[0].op == c).then_some(c)
}

fn index_const(ctx: &Context, p: &mut Partitioner<'_, '_>, x: i64) -> ValueId {
    let value = Const::int(ApInt::new(64, i128::from(x)), Ty::INDEX).into_attr(ctx);
    let c = p.create(&arith::Constant { value, result: Ty::INDEX, ..Default::default() });
    p.ssa().op(c).results()[0]
}

/// 上游 `StructuredOpShardingInterface::partition`
fn partition(ctx: &Context, p: &mut Partitioner<'_, '_>, op: OpId, v: &View, operands: &[ValueId], os: &[Sharding], rs: &[Sharding]) -> Result<Vec<ValueId>, String> {
    if !v.maps.iter().all(AffineMap::is_projected_permutation) {
        return Err(String::from("supports indexing maps that are only projected permutation."));
    }
    let axes = loop_axes(v, os, rs);
    let reduction_axes: Vec<i64> = v.iterators.iter().zip(&axes).filter(|(it, _)| **it == IteratorType::Reduction).flat_map(|(_, a)| a.iter().copied()).collect();
    if reduction_axes.is_empty() {
        return Ok(trivially_shardable(ctx, p, op, rs));
    }
    sharded_reduction(ctx, p, op, v, operands, os, rs, &reduction_axes)
}

/// 上游 `partitionLinalgOpWithShardedReduction`
fn sharded_reduction(ctx: &Context, p: &mut Partitioner<'_, '_>, op: OpId, v: &View, operands: &[ValueId], os: &[Sharding], rs: &[Sharding], reduction_axes: &[i64]) -> Result<Vec<ValueId>, String> {
    let [_] = v.outputs[..] else { return Err(String::from("Multiple initial values not supported.")) };
    let grid = os.iter().chain(rs).find_map(|s| s.grid().map(String::from)).ok_or_else(|| String::from("a sharding with a grid is required"))?;
    let symbol = AttrData::SymbolRef((vec![ctx.sym(&grid.clone())]).into());
    let axes_attr = ctx.dense_array(16, reduction_axes);
    let n = reduction_axes.len();
    // 归约组里的线性进程号（上游 createProcessLinearIndex：本进程在这些网格轴上的下标按网格形状线性化）
    let mi = p.create(&shard::ProcessMultiIndexOp { grid: ctx.attr(symbol.clone()), axes: Some(axes_attr.clone()), result: vec![Ty::INDEX; n], ..Default::default() });
    let mi: Vec<ValueId> = p.ssa().op(mi).results().to_vec();
    let shape = p.create(&shard::GridShapeOp { grid: ctx.attr(symbol.clone()), axes: Some(axes_attr.clone()), result: vec![Ty::INDEX; n], ..Default::default() });
    let shape: Vec<ValueId> = p.ssa().op(shape).results().to_vec();
    let mut linear = *mi.first().ok_or_else(|| String::from("no reduction grid axes"))?;
    for k in 1..n {
        let m = p.create(&arith::MulI { lhs: linear, rhs: shape[k], result: Ty::INDEX, ..Default::default() });
        let m = p.ssa().op(m).results()[0];
        let a = p.create(&arith::AddI { lhs: m, rhs: mi[k], result: Ty::INDEX, ..Default::default() });
        linear = p.ssa().op(a).results()[0];
    }
    let zero = index_const(ctx, p, 0);
    let lead = p.create(&arith::CmpI { predicate: arith::CmpIPredicate::eq, lhs: linear, rhs: zero, result: Ty::I1, ..Default::default() });
    let lead = p.ssa().op(lead).results()[0];
    // init：领头进程用原来的，其余填单位元
    let init_index = v.inputs;
    let part_init = *operands.get(init_index).ok_or_else(|| String::from("missing init operand"))?;
    let init_ty = p.ssa().value(part_init).ty().clone();
    let elem = ctx.elem(init_ty).clone();
    let c = combiner(p.ssa(), v).ok_or_else(|| String::from("expected a single combiner op in the reduction"))?;
    let comb = p.combiner(c);
    let value = comb.and_then(|k| k.identity_attr(ctx, elem)).ok_or_else(|| format!("no neutral element for {}", p.ssa().op(c).name()))?;
    let results_ty: Vec<Ty> = vec![init_ty.clone()];
    let if_op = p.create(&scf::If { condition: lead, results: results_ty, ..Default::default() });
    let (then_r, else_r) = (p.ssa().op(if_op).regions()[0], p.ssa().op(if_op).regions()[1]);
    let tb = p.new_block(then_r);
    p.create_in(tb, &scf::YieldOp { results: vec![part_init], ..Default::default() });
    let eb = p.new_block(else_r);
    let dims = Shaped::dims_of(init_ty, ctx).unwrap_or_default();
    let mut dynamic = Vec::new();
    for (i, &d) in dims.iter().enumerate() {
        if d == Shaped::DYNAMIC {
            let idx = {
                let value = Const::int(ApInt::new(64, i as i128), Ty::INDEX).into_attr(ctx);
                let k = p.create_in(eb, &arith::Constant { value, result: Ty::INDEX, ..Default::default() });
                p.ssa().op(k).results()[0]
            };
            let dop = p.create_in(eb, &tensor::DimOp { source: part_init, index: idx, result: Ty::INDEX, ..Default::default() });
            dynamic.push(p.ssa().op(dop).results()[0]);
        }
    }
    let result_ty = init_ty.clone();
    let empty = p.create_in(eb, &tensor::EmptyOp { dynamic_sizes: dynamic, result: result_ty, ..Default::default() });
    let empty = p.ssa().op(empty).results()[0];
    let h_result = elem.clone();
    let k = p.create_in(eb, &arith::Constant { value, result: h_result, ..Default::default() });
    let k = p.ssa().op(k).results()[0];
    let fill = p.create_in(eb, &linalg::Fill { inputs: vec![k], outputs: vec![empty], result_tensors: vec![init_ty.clone()], ..Default::default() });
    let fill = p.ssa().op(fill).results()[0];
    p.create_in(eb, &scf::YieldOp { results: vec![fill], ..Default::default() });
    let new_init = p.ssa().op(if_op).results()[0];
    // 克隆时 init 换成新的；克隆完恢复映射（上游用单独的 internalPartitionMap）
    let orig_init = p.ssa().op(op).operands()[init_index];
    p.map_value(orig_init, new_init);
    let results = trivially_shardable(ctx, p, op, rs);
    p.map_value(orig_init, part_init);
    // 各结果沿归约网格轴 all_reduce
    let kind = comb.map_or(shard::ReductionKind::generic, Combiner::shard_kind);
    let reduction = (kind != shard::ReductionKind::sum).then_some(kind);
    let mut out = Vec::with_capacity(results.len());
    for r in results {
        let ty = p.ssa().value(r).ty();
        let ar = p.create(&shard::AllReduceOp { grid: ctx.attr(symbol.clone()), grid_axes: Some(axes_attr.clone()), input: r, reduction, result: ty, ..Default::default() });
        out.push(p.ssa().op(ar).results()[0]);
    }
    Ok(out)
}
