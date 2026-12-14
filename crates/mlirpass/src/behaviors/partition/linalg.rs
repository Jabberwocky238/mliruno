//! linalg 方言的分区（上游 `Linalg/Transforms/ShardingInterfaceImpl.cpp`）：结构化 op（`linalg.generic` 与全部命名 op）。
//!
//! - indexing map 都得是投影置换；按操作数 / 结果的分片定出每个循环轴切在哪些网格轴上；
//! - 归约轴没被切：克隆后结果换成切后的类型；
//! - 归约轴被切了：只让归约组里的第一个进程用原来的 init，其余进程的 init 填归约单位元（`scf.if` + `linalg.fill`），
//!   克隆后每个结果再沿这些网格轴 `shard.all_reduce`。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::{AffineExpr, AffineMap, ApInt, Attribute, Const, Dim, Extended, IntoStatic, Op, OpId, RegionId, Str, Type, ValueId};
use mlirformat::dialects::linalg::{NamedParts, NamedStructured};
use mlirformat::dialects::{arith, linalg, scf, shard, tensor};
use mlirformat::{SsaCfg, Typed};

use super::{trivially_shardable, Handler, IteratorType, Partition, PartitionTable, Partitioner, Sharding};
use crate::passes::{upstream_named, NamedOps};

pub(super) fn register(t: &mut PartitionTable) {
    t.add::<linalg::Generic>();
    upstream_named(t);
}

impl NamedOps for PartitionTable {
    fn named<T: for<'a> Op<'a> + NamedStructured + 'static>(&mut self) {
        self.table.push(Typed::<T>::name(), Box::new(Named::<T>(PhantomData)));
    }
}

/// 命名 op 的表项：经 `NamedStructured` 取结构化部件（上游 `StructuredOpShardingInterface<Op>`）
struct Named<T>(PhantomData<fn() -> T>);

impl<T: for<'a> Op<'a> + NamedStructured> Handler for Named<T> {
    fn partition(&self, p: &mut Partitioner<'_, '_>, op: OpId, operands: &[ValueId], operand_shardings: &[Sharding], result_shardings: &[Sharding]) -> Option<Result<Vec<ValueId>, String>> {
        let t = p.ssa().op(op).get::<T>()?;
        let v = View::named(p.ssa(), t.parts(p.ssa()));
        Some(partition(p, op, &v, operands, operand_shardings, result_shardings))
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

fn rank_of(ssa: &SsaCfg<'_>, v: ValueId) -> u32 {
    ssa.value(v).ty().shape().map_or(0, |d| u32::try_from(d.len()).unwrap_or(0))
}

impl View {
    /// 命名 op：没有 maps 的逐元素 op 按秩取恒等（标量、0 维取空）；输出的 map 用到的维为并行轴，其余为归约轴（同 OpDSL）
    fn named(ssa: &SsaCfg<'_>, p: NamedParts<'_>) -> Self {
        let maps = p.maps.clone().unwrap_or_else(|| {
            let n = p.outputs.first().map_or(0, |&o| rank_of(ssa, o));
            p.inputs.iter().chain(p.outputs).map(|&v| if rank_of(ssa, v) == 0 { AffineMap { dims: n, syms: 0, results: Vec::new() } } else { AffineMap::identity(n) }).collect()
        });
        let dims = maps.first().map_or(0, |m| m.dims);
        let outs = &maps[p.inputs.len().min(maps.len())..];
        let iterators = (0..dims).map(|d| if outs.iter().any(|m| m.uses_dim(d)) { IteratorType::Parallel } else { IteratorType::Reduction }).collect();
        Self { inputs: p.inputs.len(), outputs: p.outputs.to_vec(), maps, iterators, region: p.region }
    }

    fn generic(g: &linalg::Generic) -> Self {
        let maps = NamedParts::maps_of(&g.indexing_maps).unwrap_or_default();
        let iterators = match &g.iterator_types {
            Attribute::Array(xs) => xs
                .iter()
                .map(|x| {
                    let s = format!("{x}");
                    if s.contains("reduction") { IteratorType::Reduction } else { IteratorType::Parallel }
                })
                .collect(),
            _ => Vec::new(),
        };
        Self { inputs: g.inputs.len(), outputs: g.outputs.clone(), maps, iterators, region: g.region }
    }
}

impl<'a> Partition<'a> for linalg::Generic {
    fn loop_iterators(&self, _: &SsaCfg<'a>, _: OpId) -> Vec<IteratorType> {
        View::generic(self).iterators
    }

    /// 上游：操作数的 maps 再接上各 init 的 map（作为结果的 map）
    fn indexing_maps(&self, _: &SsaCfg<'a>, _: OpId) -> Vec<AffineMap> {
        let v = View::generic(self);
        let mut maps = v.maps.clone();
        maps.extend_from_slice(&v.maps[v.inputs.min(v.maps.len())..]);
        maps
    }

    fn partition(&self, p: &mut Partitioner<'_, 'a>, op: OpId, operands: &[ValueId], operand_shardings: &[Sharding], result_shardings: &[Sharding]) -> Result<Vec<ValueId>, String> {
        partition(p, op, &View::generic(self), operands, operand_shardings, result_shardings)
    }
}

/// 每个结果都是不重复的维（上游 `isProjectedPermutation`）
fn projected_permutation(m: &AffineMap) -> bool {
    let mut seen = Vec::new();
    m.results.iter().all(|r| match r {
        AffineExpr::Dim(d) if !seen.contains(d) => {
            seen.push(*d);
            true
        }
        _ => false,
    })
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
fn combiner(ssa: &SsaCfg<'_>, v: &View) -> Option<OpId> {
    let &b = ssa.region(v.region).blocks().first()?;
    let out = *ssa.block(b).args().get(v.inputs)?;
    let y = ssa.block(b).last_op()?;
    let c = ssa.value(*ssa.op(y).operands().first()?).defining_op()?;
    let uses = ssa.value(out).uses();
    (ssa.op(c).operands().contains(&out) && uses.len() == 1 && uses[0].op == c).then_some(c)
}

/// 合并 op 对应的归约种类（上游 `getReductionKind`，`shard` 方言的 `ReductionKind` 助记符）
fn reduction_kind(name: &str) -> &'static str {
    match name {
        "arith.addf" | "arith.addi" => "sum",
        "arith.mulf" | "arith.muli" => "product",
        "arith.maximumf" | "arith.maxui" | "arith.maxsi" => "max",
        "arith.minimumf" | "arith.minui" | "arith.minsi" => "min",
        "arith.ori" => "bitwise_or",
        "arith.xori" => "bitwise_xor",
        "arith.andi" => "bitwise_and",
        _ => "generic",
    }
}

/// 合并 op 的归约单位元（上游 `arith::getNeutralElement`）
fn neutral(name: &str, ty: &Type<'_>) -> Option<Attribute<'static>> {
    crate::behaviors::Combiner::of(name)?.identity_attr(ty)
}

fn index_const(p: &mut Partitioner<'_, '_>, x: i64) -> ValueId {
    let value = Attribute::from(Const::int(ApInt::new(64, i128::from(x)), Type::Index));
    let c = p.create(&arith::Constant { value, result: Type::Index, ..Default::default() });
    p.ssa().op(c).result(0)
}

/// 上游 `StructuredOpShardingInterface::partition`
fn partition(p: &mut Partitioner<'_, '_>, op: OpId, v: &View, operands: &[ValueId], os: &[Sharding], rs: &[Sharding]) -> Result<Vec<ValueId>, String> {
    if !v.maps.iter().all(projected_permutation) {
        return Err(String::from("supports indexing maps that are only projected permutation."));
    }
    let axes = loop_axes(v, os, rs);
    let reduction_axes: Vec<i64> = v.iterators.iter().zip(&axes).filter(|(it, _)| **it == IteratorType::Reduction).flat_map(|(_, a)| a.iter().copied()).collect();
    if reduction_axes.is_empty() {
        return Ok(trivially_shardable(p, op, rs));
    }
    sharded_reduction(p, op, v, operands, os, rs, &reduction_axes)
}

/// 上游 `partitionLinalgOpWithShardedReduction`
fn sharded_reduction(p: &mut Partitioner<'_, '_>, op: OpId, v: &View, operands: &[ValueId], os: &[Sharding], rs: &[Sharding], reduction_axes: &[i64]) -> Result<Vec<ValueId>, String> {
    let [_] = v.outputs[..] else { return Err(String::from("Multiple initial values not supported.")) };
    let grid = os.iter().chain(rs).find_map(|s| s.grid().map(String::from)).ok_or_else(|| String::from("a sharding with a grid is required"))?;
    let symbol = Attribute::SymbolRef(vec![Str::from(grid.clone())]);
    let axes_attr = Attribute::dense_array(16, reduction_axes);
    let n = reduction_axes.len();
    // 归约组里的线性进程号（上游 createProcessLinearIndex：本进程在这些网格轴上的下标按网格形状线性化）
    let mi = p.create(&shard::ProcessMultiIndexOp { grid: symbol.clone(), axes: Some(axes_attr.clone()), result: vec![Type::Index; n], ..Default::default() });
    let mi: Vec<ValueId> = p.ssa().op(mi).results().to_vec();
    let shape = p.create(&shard::GridShapeOp { grid: symbol.clone(), axes: Some(axes_attr.clone()), result: vec![Type::Index; n], ..Default::default() });
    let shape: Vec<ValueId> = p.ssa().op(shape).results().to_vec();
    let mut linear = *mi.first().ok_or_else(|| String::from("no reduction grid axes"))?;
    for k in 1..n {
        let m = p.create(&arith::MulI { lhs: linear, rhs: shape[k], result: Type::Index, ..Default::default() });
        let m = p.ssa().op(m).result(0);
        let a = p.create(&arith::AddI { lhs: m, rhs: mi[k], result: Type::Index, ..Default::default() });
        linear = p.ssa().op(a).result(0);
    }
    let zero = index_const(p, 0);
    let lead = p.create(&arith::CmpI { predicate: arith::CmpIPredicate::eq, lhs: linear, rhs: zero, result: Type::I1, ..Default::default() });
    let lead = p.ssa().op(lead).result(0);
    // init：领头进程用原来的，其余填单位元
    let init_index = v.inputs;
    let part_init = *operands.get(init_index).ok_or_else(|| String::from("missing init operand"))?;
    let init_ty = p.ssa().value(part_init).ty().clone();
    let elem = init_ty.element_type().clone();
    let c = combiner(p.ssa(), v).ok_or_else(|| String::from("expected a single combiner op in the reduction"))?;
    let cname = String::from(p.ssa().op(c).name());
    let value = neutral(&cname, &elem).ok_or_else(|| format!("no neutral element for {cname}"))?;
    let if_op = p.create(&scf::If { condition: lead, results: vec![init_ty.clone().into_static()], ..Default::default() });
    let (then_r, else_r) = (p.ssa().op(if_op).region(0), p.ssa().op(if_op).region(1));
    let tb = p.new_block(then_r);
    p.create_in(tb, &scf::YieldOp { results: vec![part_init], ..Default::default() });
    let eb = p.new_block(else_r);
    let dims = init_ty.dims().unwrap_or_default();
    let mut dynamic = Vec::new();
    for (i, &d) in dims.iter().enumerate() {
        if d == Dim::DYNAMIC {
            let idx = {
                let value = Attribute::from(Const::int(ApInt::new(64, i as i128), Type::Index));
                let k = p.create_in(eb, &arith::Constant { value, result: Type::Index, ..Default::default() });
                p.ssa().op(k).result(0)
            };
            let dop = p.create_in(eb, &tensor::DimOp { source: part_init, index: idx, result: Type::Index, ..Default::default() });
            dynamic.push(p.ssa().op(dop).result(0));
        }
    }
    let empty = p.create_in(eb, &tensor::EmptyOp { dynamic_sizes: dynamic, result: init_ty.clone().into_static(), ..Default::default() });
    let empty = p.ssa().op(empty).result(0);
    let k = p.create_in(eb, &arith::Constant { value, result: elem.clone().into_static(), ..Default::default() });
    let k = p.ssa().op(k).result(0);
    let fill = p.create_in(eb, &linalg::Fill { inputs: vec![k], outputs: vec![empty], result_tensors: vec![init_ty.clone().into_static()], ..Default::default() });
    let fill = p.ssa().op(fill).result(0);
    p.create_in(eb, &scf::YieldOp { results: vec![fill], ..Default::default() });
    let new_init = p.ssa().op(if_op).result(0);
    // 克隆时 init 换成新的；克隆完恢复映射（上游用单独的 internalPartitionMap）
    let orig_init = p.ssa().op(op).operands()[init_index];
    p.map_value(orig_init, new_init);
    let results = trivially_shardable(p, op, rs);
    p.map_value(orig_init, part_init);
    // 各结果沿归约网格轴 all_reduce
    let kind = reduction_kind(&cname);
    let reduction = (kind != "sum").then(|| Attribute::Extended { ext: Box::new(Extended { name: Str::from("shard"), body: Some(Str::from(format!("<partial {kind}>"))), params: Vec::new() }), ty: None });
    let mut out = Vec::with_capacity(results.len());
    for r in results {
        let ty = p.ssa().value(r).ty().clone().into_static();
        let ar = p.create(&shard::AllReduceOp { grid: symbol.clone(), grid_axes: Some(axes_attr.clone()), input: r, reduction: reduction.clone(), result: ty, ..Default::default() });
        out.push(p.ssa().op(ar).result(0));
    }
    Ok(out)
}
