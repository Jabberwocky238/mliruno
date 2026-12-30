//! `LinalgToLoops`：缓冲区语义的 linalg 结构化 op 下降成循环（MLIR `Loops.cpp` 的 `-convert-linalg-to-loops`、
//! `-convert-linalg-to-affine-loops`、`-convert-linalg-to-parallel-loops`）。
//!
//! - 各循环的范围：`[0, 大小)` 步长 1，大小取第一个直接以该循环为下标的操作数维（按操作数、维的次序；静态的为常量，
//!   动态的建 `memref.dim`）（上游 `createLoopRanges`）；
//! - 循环：`scf.for` 逐层嵌套 / `affine.for` 逐层嵌套 / 相邻的并行维合成一个 `scf.parallel`、归约维各自 `scf.for`
//!   （上游 `GenerateLoopNest`）；
//! - 最内层：按各操作数的 indexing map 取下标读入（纯维度下标直接用归纳变量，其余建只含用到的维的 `affine.apply`），
//!   克隆函数体，`linalg.yield` 的值写回各输出；`linalg.index` 换成对应的归纳变量；
//! - 最后同上游跑一遍贪心驱动（这里只折叠：常量合并上提、死 op 删掉、纯维度的 `affine.apply` 折掉）。

use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{AttrData, OpId, RegionId, Ty, ValueId, AttrTrait, Context};
use mlirformat::{AffineExpr, AffineMap, ApInt, Const, Shaped};
use mlirformat::dialects::{affine, arith, linalg, memref, scf};
use mlircontext::{At, Mapping, StaticSingleAssignment};

use super::linalg_generalize::{GeneralizeTable, maps_of};
use super::Canonicalize;
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter, RuleTable};

/// 下降成哪种循环
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LoopKind {
    For,
    Affine,
    Parallel,
}

/// linalg 结构化 op 下降成循环
pub struct LinalgToLoops {
    kind: LoopKind,
    table: GeneralizeTable,
    behaviors: Behaviors,
    tidy: Canonicalize,
}

impl LinalgToLoops {
    pub fn new(kind: LoopKind) -> Self {
        let mut tidy = Canonicalize::new();
        *tidy.rules_mut() = RuleTable::new();
        Self { kind, table: GeneralizeTable::upstream(), behaviors: Behaviors::upstream(), tidy }
    }
}

impl Pass for LinalgToLoops {
    fn name(&self) -> &str {
        match self.kind {
            LoopKind::For => "convert-linalg-to-loops",
            LoopKind::Affine => "convert-linalg-to-affine-loops",
            LoopKind::Parallel => "convert-linalg-to-parallel-loops",
        }
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ops: Vec<OpId> = ssa.op(op).preorder().filter(|&o| o != op).collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        for o in ops {
            if !rw.ssa().op(o).exists() {
                continue;
            }
            if let Some(s) = self.structured(rw.ssa(), o) {
                Lower { rw: &mut rw, kind: self.kind, op: o, s }.run();
            }
        }
        self.tidy.run(cx, ssa, op, exec)
    }
}

/// 结构化 op 的部件：迭代器 `true` 为 parallel
struct Structured {
    inputs: Vec<ValueId>,
    outputs: Vec<ValueId>,
    maps: Vec<AffineMap>,
    iters: Vec<bool>,
    region: RegionId,
}

fn is_memref(ctx: &Context, t: Ty) -> bool {
    Shaped::memref(t, ctx).is_some()
}

impl LinalgToLoops {
    /// 缓冲区语义的结构化 op（操作数里没有张量）
    fn structured(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Structured> {
        let ctx = ssa.ctx();
        let s = if let Some(g) = ssa.op(op).get::<linalg::Generic>() {
            let maps = linalg::NamedParts::maps_of(ctx, g.indexing_maps)?;
            let iters = match ctx.attr_data(g.iterator_types) {
                AttrData::Array(xs) => xs.iter().map(|x| linalg::IteratorType::of(*x, ctx) == Some(linalg::IteratorType::parallel)).collect(),
                _ => return None,
            };
            Structured { inputs: g.inputs, outputs: g.outputs, maps, iters, region: g.region }
        } else {
            let p = self.table.parts(ssa, op)?;
            let maps = maps_of(ssa, &p);
            let n = maps.first().map_or(0, |m| m.dims);
            let outs = &maps[p.inputs.len().min(maps.len())..];
            let iters = (0..n).map(|d| outs.iter().any(|m| m.uses_dim(d))).collect();
            Structured { inputs: p.inputs, outputs: p.outputs, maps, iters, region: p.region }
        };
        let all_buffers = s.inputs.iter().chain(&s.outputs).all(|&v| {
            let t = ssa.value(v).ty();
            Shaped::of(t, ctx).is_none() || is_memref(ctx, t)
        });
        (all_buffers && !s.outputs.is_empty()).then_some(s)
    }
}

/// 一个 op 的下降
struct Lower<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    kind: LoopKind,
    op: OpId,
    s: Structured,
}

impl Lower<'_, '_, '_> {
    fn index(&mut self, k: i64) -> ValueId {
        let ctx = self.rw.ctx();
        let value = Const::int(ApInt::new(64, i128::from(k)), Ty::INDEX).into_attr(ctx);
        self.rw.create_value(&arith::Constant { value, result: Ty::INDEX, ..Default::default() }, self.op)
    }

    /// 各循环的大小（上游 `createLoopRanges`：按操作数、维的次序取第一个直接以该循环为下标的维）
    fn loop_sizes(&mut self) -> Option<Vec<crate::passes::Ofr>> {
        let ctx = self.rw.ctx();
        let operands: Vec<ValueId> = self.s.inputs.iter().chain(&self.s.outputs).copied().collect();
        let n = self.s.iters.len();
        // 每个循环取哪个（操作数, 维）
        let mut chosen: Vec<Option<(usize, usize)>> = vec![None; n];
        for (k, m) in self.s.maps.iter().enumerate() {
            for (i, e) in m.results.iter().enumerate() {
                if let AffineExpr::Dim(d) = e
                    && chosen[*d as usize].is_none()
                {
                    chosen[*d as usize] = Some((k, i));
                }
            }
        }
        // 按操作数、维的次序建出来
        // 动态维此时建 `memref.dim`，静态维先记下（同上游，常量等建循环时才建）
        let mut built: Vec<((usize, usize), crate::passes::Ofr)> = Vec::new();
        for (k, &v) in operands.iter().enumerate() {
            let Some(shape) = Shaped::dims_of(self.rw.ssa().value(v).ty(), ctx) else { continue };
            for (i, &d) in shape.iter().enumerate() {
                if !chosen.contains(&Some((k, i))) {
                    continue;
                }
                let size = if d == i64::MIN {
                    let c = self.index(i as i64);
                    crate::passes::Ofr::V(self.rw.create_value(&memref::DimOp { source: v, index: c, result: Ty::INDEX, ..Default::default() }, self.op))
                } else {
                    crate::passes::Ofr::C(d)
                };
                built.push(((k, i), size));
            }
        }
        chosen.iter().map(|c| built.iter().find(|(x, _)| Some(*x) == *c).map(|(_, v)| *v)).collect()
    }

    fn run(&mut self) {
        let Some(sizes) = self.loop_sizes() else { return };
        // 同上游各循环依次建下界、上界、步长（之后整理时去重）
        let zero = self.index(0);
        let ubs: Vec<ValueId> = sizes
            .into_iter()
            .map(|x| match x {
                crate::passes::Ofr::V(v) => v,
                crate::passes::Ofr::C(k) => self.index(k),
            })
            .collect();
        let one = self.index(1);
        let (ivs, at) = match self.kind {
            LoopKind::For => self.for_nest(&ubs, zero, one),
            LoopKind::Affine => self.affine_nest(&ubs, zero),
            LoopKind::Parallel => {
                let mut ivs = Vec::new();
                let iters = self.s.iters.clone();
                let at = self.parallel_nest(&ubs, &iters, zero, one, At::Before(self.op), &mut ivs);
                (ivs, at)
            }
        };
        self.body(&ivs, at);
        self.rw.erase(self.op);
    }

    /// 逐层 `scf.for`；返回（归纳变量, 最内层的插入点）
    fn for_nest(&mut self, ubs: &[ValueId], zero: ValueId, one: ValueId) -> (Vec<ValueId>, At) {
        let mut at = At::Before(self.op);
        let mut ivs = Vec::new();
        for &ub in ubs {
            let (iv, inner) = self.scf_for(zero, ub, one, at);
            ivs.push(iv);
            at = inner;
        }
        (ivs, at)
    }

    fn scf_for(&mut self, lb: ValueId, ub: ValueId, step: ValueId, at: At) -> (ValueId, At) {
        let l = self.rw.create_at(&scf::For { lower_bound: lb, upper_bound: ub, step, ..Default::default() }, at);
        let region = self.rw.ssa().op(l).regions()[0];
        let b = self.rw.add_block(region);
        let iv = self.rw.add_arg(b, mlircontext::Ty::INDEX);
        let y = self.rw.create_at(&scf::YieldOp::default(), At::End(b));
        (iv, At::Before(y))
    }

    /// 逐层 `affine.for`（上下界是恒等映射套值）
    fn affine_nest(&mut self, ubs: &[ValueId], zero: ValueId) -> (Vec<ValueId>, At) {
        let ctx = self.rw.ctx();
        let mut at = At::Before(self.op);
        let mut ivs = Vec::new();
        let id = AffineMap::identity(1).attr(ctx);
        for &ub in ubs {
            let f = affine::ForOp {
                lower_bound_operands: vec![zero],
                upper_bound_operands: vec![ub],
                lower_bound_map: id.clone(),
                upper_bound_map: id.clone(),
                step: ctx.attr(AttrData::int(1, Some(Ty::INDEX))),
                ..Default::default()
            };
            let l = self.rw.create_at(&f, at);
            let region = self.rw.ssa().op(l).regions()[0];
            let b = self.rw.add_block(region);
            ivs.push(self.rw.add_arg(b, mlircontext::Ty::INDEX));
            let y = self.rw.create_at(&affine::YieldOp::default(), At::End(b));
            at = At::Before(y);
        }
        (ivs, at)
    }

    /// 上游 `generateParallelLoopNest`：开头是归约维时一层 `scf.for`，否则把相邻的并行维合成一个 `scf.parallel`
    fn parallel_nest(&mut self, ubs: &[ValueId], iters: &[bool], zero: ValueId, one: ValueId, at: At, ivs: &mut Vec<ValueId>) -> At {
        let Some(&first) = iters.first() else { return at };
        if !first {
            let (iv, inner) = self.scf_for(zero, ubs[0], one, at);
            ivs.push(iv);
            return self.parallel_nest(&ubs[1..], &iters[1..], zero, one, inner, ivs);
        }
        let n = iters.iter().take_while(|&&p| p).count();
        let p = self.rw.create_at(&scf::ParallelOp { lower_bound: vec![zero; n], upper_bound: ubs[..n].to_vec(), step: vec![one; n], ..Default::default() }, at);
        let region = self.rw.ssa().op(p).regions()[0];
        let b = self.rw.add_block(region);
        for _ in 0..n {
            ivs.push(self.rw.add_arg(b, mlircontext::Ty::INDEX));
        }
        let r = self.rw.create_at(&scf::ReduceOp::default(), At::End(b));
        self.parallel_nest(&ubs[n..], &iters[n..], zero, one, At::Before(r), ivs)
    }

    /// map 各结果的下标：纯维度直接用归纳变量，其余建只含用到的维的 `affine.apply`（上游 `makeCanonicalAffineApplies`
    /// 之后再被 `FoldAffineOp` 折掉纯维度的那些）
    fn indices(&mut self, m: &AffineMap, ivs: &[ValueId], at: At) -> Vec<ValueId> {
        let ctx = self.rw.ctx();
        let mut out = Vec::new();
        for e in &m.results {
            if let AffineExpr::Dim(d) = e {
                out.push(ivs[*d as usize]);
                continue;
            }
            let used: Vec<u32> = (0..m.dims).filter(|&d| e.is_function_of_dim(d)).collect();
            let renum: Vec<AffineExpr> = (0..m.dims).map(|d| AffineExpr::Dim(used.iter().position(|&u| u == d).unwrap_or(0) as u32)).collect();
            let map = AffineMap { dims: used.len() as u32, syms: 0, results: vec![e.replace(&renum, &[])] };
            let operands = used.iter().map(|&d| ivs[d as usize]).collect();
            let apply = affine::ApplyOp { map: map.attr(ctx), map_operands: operands, result: Ty::INDEX, ..Default::default() };
            let a = self.rw.create_at(&apply, at);
            out.push(self.rw.ssa().op(a).results()[0]);
        }
        out
    }

    fn load(&mut self, buf: ValueId, indices: Vec<ValueId>, at: At) -> ValueId {
        let ctx = self.rw.ctx();
        let elem = ctx.elem(self.rw.ssa().value(buf).ty());
        let o = if self.kind == LoopKind::Affine {
            let map = AffineMap::identity(indices.len() as u32).attr(ctx);
            let result = elem;
            self.rw.create_at(&affine::LoadOp { memref: buf, indices, map, result, ..Default::default() }, at)
        } else {
            self.rw.create_at(&memref::LoadOp { memref: buf, indices, result: elem, ..Default::default() }, at)
        };
        self.rw.ssa().op(o).results()[0]
    }

    fn store(&mut self, value: ValueId, buf: ValueId, indices: Vec<ValueId>, at: At) {
        let ctx = self.rw.ctx();
        if self.kind == LoopKind::Affine {
            let map = AffineMap::identity(indices.len() as u32).attr(ctx);
            self.rw.create_at(&affine::StoreOp { value, memref: buf, indices, map, ..Default::default() }, at);
        } else {
            self.rw.create_at(&memref::StoreOp { value, memref: buf, indices, ..Default::default() }, at);
        }
    }

    /// 最内层：读入、克隆函数体、写回（上游 `emitScalarImplementation`）
    fn body(&mut self, ivs: &[ValueId], at: At) {
        let ctx = self.rw.ctx();
        let operands: Vec<ValueId> = self.s.inputs.iter().chain(&self.s.outputs).copied().collect();
        let mut values = Vec::new();
        for (k, &v) in operands.iter().enumerate() {
            let is_input = k < self.s.inputs.len();
            if is_input && Shaped::of(self.rw.ssa().value(v).ty(), ctx).is_none() {
                values.push(v);
                continue;
            }
            let m = self.s.maps[k].clone();
            let idx = self.indices(&m, ivs, at);
            values.push(self.load(v, idx, at));
        }
        let Some(&blk) = self.rw.ssa().region(self.s.region).blocks().first() else { return };
        let mut map = Mapping::default();
        for (&a, &v) in self.rw.ssa().block(blk).args().to_vec().iter().zip(&values) {
            map.map_value(a, v);
        }
        let ops: Vec<OpId> = self.rw.ssa().block(blk).ops().collect();
        let Some((&term, body)) = ops.split_last() else { return };
        let mut cloned = Vec::new();
        for &o in body {
            cloned.push(self.rw.clone(o, &mut map, at));
        }
        let yielded: Vec<ValueId> = self.rw.ssa().op(term).operands().iter().map(|&v| map.value(v)).collect();
        let ins = self.s.inputs.len();
        for (j, v) in yielded.into_iter().enumerate() {
            let Some(&out) = self.s.outputs.get(j) else { continue };
            if !is_memref(ctx, self.rw.ssa().value(out).ty()) {
                continue;
            }
            let m = self.s.maps[ins + j].clone();
            let idx = self.indices(&m, ivs, at);
            self.store(v, out, idx, at);
        }
        // 克隆出来的 `linalg.index` 换成归纳变量（含嵌套 region 里的）
        for c in cloned {
            let nested: Vec<OpId> = self.rw.ssa().op(c).preorder().collect();
            for o in nested {
                if let Some(ix) = self.rw.ssa().op(o).get::<linalg::IndexOp>()
                    && let Some(d) = ctx.attr_data(ix.dim).as_i64()
                    && let Some(&iv) = ivs.get(d as usize)
                {
                    self.rw.replace(o, &[iv]);
                }
            }
        }
    }
}
