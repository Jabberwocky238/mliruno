//! `ScfParallelLoopTiling`：把最内层的 `scf.parallel` 分块成两层（MLIR 的 `-scf-parallel-loop-tiling`，`ParallelLoopTiling.cpp`）。
//!
//! 对每个最内层、没有归约的 `scf.parallel`（上游 `getInnermostParallelLoops`，按后序）：
//! - 外层：原上下界，步长 = 原步长 × 块大小（`parallel-loop-tile-sizes`，不够的维取 1）；
//! - 内层：从 0 到块的长度，原步长。块的长度：上下界、步长都是常量且迭代次数是块大小的倍数时就是外层步长；否则
//!   `affine.min(外层步长, 上界 - 外层变量)`；选项 `no-min-max-bounds` 时也用外层步长，改在内层体里加越界判断
//!   （`scf.if`，条件是各维 `内层变量 × 步长 + 外层变量 < 上界`），原来的体放进 `scf.if`。
//! - 原循环体挪进内层（或 `scf.if`），原来的归纳变量换成 `内层变量 + 外层变量`。
//!
//! 常量都现建，不复用已有的（同上游 `arith::ConstantIndexOp::create`）。块大小为 0 时报错。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AffineExpr, AffineMap, ApInt, Attribute, BlockId, Const, OpId, Type, ValueId};
use mlirformat::dialects::{affine, arith, scf};
use mlirformat::{At, Exec, SsaCfg};

use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// 分块最内层的 `scf.parallel`
pub struct ScfParallelLoopTiling {
    behaviors: Behaviors,
    tile_sizes: Vec<i64>,
    no_min_max_bounds: bool,
}

impl Default for ScfParallelLoopTiling {
    fn default() -> Self {
        Self { behaviors: Behaviors::upstream(), tile_sizes: Vec::new(), no_min_max_bounds: false }
    }
}

impl ScfParallelLoopTiling {
    pub fn new() -> Self {
        Self::default()
    }

    /// `parallel-loop-tile-sizes`
    pub fn tile_sizes(mut self, sizes: Vec<i64>) -> Self {
        self.tile_sizes = sizes;
        self
    }

    /// `no-min-max-bounds`：内层上界不用 `affine.min`，改做越界判断
    pub fn no_min_max_bounds(mut self, on: bool) -> Self {
        self.no_min_max_bounds = on;
        self
    }
}

/// 上游 `getInnermostParallelLoops`：返回 `op` 之下有没有 `scf.parallel`
fn innermost(ssa: &SsaCfg<'_>, op: OpId, out: &mut Vec<OpId>) -> bool {
    let mut any = false;
    for &r in ssa.op(op).regions() {
        for &b in ssa.region(r).blocks() {
            for o in ssa.block(b).ops() {
                let inner = innermost(ssa, o, out);
                any |= inner;
                if ssa.op(o).is::<scf::ParallelOp>() {
                    any = true;
                    if !inner {
                        out.push(o);
                    }
                }
            }
        }
    }
    any
}

impl Pass for ScfParallelLoopTiling {
    fn name(&self) -> &str {
        "scf-parallel-loop-tiling"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, root: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        if self.tile_sizes.contains(&0) {
            return Err(PassError::new(self.name(), "tile size cannot be 0"));
        }
        let mut loops = Vec::new();
        innermost(ssa, root, &mut loops);
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        for p in loops {
            let Some(x) = rw.ssa().op(p).get::<scf::ParallelOp>() else { continue };
            if x.init_vals.is_empty() {
                tile(&mut rw, p, &x, &self.tile_sizes, self.no_min_max_bounds);
            }
        }
        Ok(())
    }
}

fn index_const(rw: &mut Rewriter<'_, '_>, k: i64, at: At) -> ValueId {
    let c = Const::int(ApInt::new(64, i128::from(k)), Type::Index);
    let o = rw.create_at(&arith::Constant { value: Attribute::from(c), result: Type::Index, ..Default::default() }, at);
    rw.ssa().op(o).results()[0]
}

fn value<'a, T: mlircontext::Op<'a>>(rw: &mut Rewriter<'_, 'a>, t: &T, at: At) -> ValueId {
    let o = rw.create_at(t, at);
    rw.ssa().op(o).results()[0]
}

fn const_index(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<i64> {
    let mlirformat::Def::Result(o, _) = rw.ssa().value(v).def() else { return None };
    let c = rw.ssa().op(o).get::<arith::Constant>()?;
    if c.result != Type::Index {
        return None;
    }
    Const::try_from(&c.value).ok()?.scalar_i64()
}

/// 建一个 `scf.parallel`，体是一个带归纳变量的块（终结符 `scf.reduce` 由调用方决定是否补）
fn parallel(rw: &mut Rewriter<'_, '_>, lb: Vec<ValueId>, ub: Vec<ValueId>, step: Vec<ValueId>, at: At) -> (OpId, BlockId, Vec<ValueId>) {
    let n = lb.len();
    let o = rw.create_at(&scf::ParallelOp { lower_bound: lb, upper_bound: ub, step, ..Default::default() }, at);
    let r = rw.ssa().op(o).regions()[0];
    let b = rw.add_block(r);
    let ivs = (0..n).map(|_| rw.add_arg(b, Type::Index)).collect();
    (o, b, ivs)
}

/// 把 `v` 的所有使用（`except` 这个 op 的除外）换成 `new`
fn replace_except(rw: &mut Rewriter<'_, '_>, v: ValueId, new: ValueId, except: OpId) {
    let uses: Vec<(OpId, usize)> = rw.ssa().value(v).uses().iter().map(|u| (u.op, u.index as usize)).collect();
    for (o, i) in uses {
        if o != except {
            rw.set_operand(o, i, new);
        }
    }
}

/// 上游 `tileParallelLoop`
fn tile(rw: &mut Rewriter<'_, '_>, op: OpId, x: &scf::ParallelOp, sizes: &[i64], no_min_max: bool) {
    let before = At::Before(op);
    let zero = index_const(rw, 0, before);
    let n = x.upper_bound.len();
    let tiles: Vec<(i64, ValueId)> = (0..n)
        .map(|i| {
            let k = sizes.get(i).copied().unwrap_or(1);
            (k, index_const(rw, k, before))
        })
        .collect();
    let new_steps: Vec<ValueId> =
        x.step.iter().zip(&tiles).map(|(&s, &(_, t))| value(rw, &arith::MulI { lhs: s, rhs: t, result: Type::Index, ..Default::default() }, before)).collect();
    let (_, outer_b, outer_ivs) = parallel(rw, x.lower_bound.clone(), x.upper_bound.clone(), new_steps.clone(), before);
    let outer_term = rw.create_at(&scf::ReduceOp::default(), At::End(outer_b));
    let at = At::Before(outer_term);
    let min_map = AffineMap { dims: 3, syms: 0, results: vec![AffineExpr::Dim(0), AffineExpr::Dim(1).sub(AffineExpr::Dim(2))] };
    let mut bounds = Vec::with_capacity(n);
    let mut need_check = false;
    for i in 0..n {
        let (lb, ub, step) = (x.lower_bound[i], x.upper_bound[i], x.step[i]);
        if let (Some(l), Some(u), Some(s)) = (const_index(rw, lb), const_index(rw, ub), const_index(rw, step))
            && s != 0
        {
            let iters = (u - l + s - 1).div_euclid(s);
            if iters % tiles[i].0 == 0 {
                bounds.push(new_steps[i]);
                continue;
            }
        }
        if no_min_max {
            bounds.push(new_steps[i]);
            need_check = true;
            continue;
        }
        bounds.push(value(rw, &affine::MinOp { map: Attribute::from(&min_map), operands: vec![new_steps[i], ub, outer_ivs[i]], result: Type::Index, ..Default::default() }, at));
    }
    let inner = rw.create_at(&scf::ParallelOp { lower_bound: vec![zero; n], upper_bound: bounds, step: x.step.clone(), ..Default::default() }, at);
    let inner_r = rw.ssa().op(inner).regions()[0];
    let Some(&body) = rw.ssa().region(x.region).blocks().first() else { return };
    let old_ivs = rw.ssa().block(body).args().to_vec();
    let (inner_b, inner_ivs) = if no_min_max && need_check {
        let b = rw.add_block(inner_r);
        let ivs: Vec<ValueId> = (0..n).map(|_| rw.add_arg(b, Type::Index)).collect();
        let term = rw.create_at(&scf::ReduceOp::default(), At::End(b));
        let at = At::Before(term);
        let mut inbound = value(rw, &arith::Constant { value: Attribute::Bool(true), result: Type::I1, ..Default::default() }, at);
        for i in 0..n {
            let m = value(rw, &arith::MulI { lhs: ivs[i], rhs: x.step[i], result: Type::Index, ..Default::default() }, at);
            let idx = value(rw, &arith::AddI { lhs: m, rhs: outer_ivs[i], result: Type::Index, ..Default::default() }, at);
            let c = value(rw, &arith::CmpI { predicate: arith::CmpIPredicate::ult, lhs: idx, rhs: x.upper_bound[i], result: Type::I1, ..Default::default() }, at);
            inbound = value(rw, &arith::AndI { lhs: inbound, rhs: c, result: Type::I1, ..Default::default() }, at);
        }
        let iff = rw.create_at(&scf::If { condition: inbound, ..Default::default() }, at);
        let then_r = rw.ssa().op(iff).regions()[0];
        rw.inline_region(x.region, then_r);
        // 原来的 scf.reduce 换成 scf.yield
        if let Some(t) = rw.ssa().block(body).last_op() {
            rw.create_at(&scf::YieldOp::default(), At::End(body));
            rw.erase(t);
        }
        (b, ivs)
    } else {
        // 原来的体（连同归纳变量与 scf.reduce）整个挪进内层
        rw.inline_region(x.region, inner_r);
        (body, old_ivs.clone())
    };
    // 原来的归纳变量换成 内层变量 + 外层变量
    let mut at = At::Start(inner_b);
    let mut adds = Vec::with_capacity(n);
    for i in 0..n {
        let o = rw.create_at(&arith::AddI { lhs: inner_ivs[i], rhs: outer_ivs[i], result: Type::Index, ..Default::default() }, at);
        at = At::After(o);
        adds.push(o);
    }
    for (i, &o) in adds.iter().enumerate() {
        let v = rw.ssa().op(o).results()[0];
        replace_except(rw, old_ivs[i], v, o);
    }
    if inner_b != body {
        let all: Vec<usize> = (0..old_ivs.len()).collect();
        rw.erase_block_args(body, &all);
    }
    rw.erase(op);
}
