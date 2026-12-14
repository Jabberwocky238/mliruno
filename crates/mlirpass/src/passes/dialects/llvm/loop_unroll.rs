//! `LoopUnroll`：次数是常量的循环整个展开（LLVM `LoopUnrollPass` 的完全展开；mliruno 专有，`llvm-loop-unroll`）。
//!
//! - 循环：一条回边、从循环外只有一个前驱进头。
//! - 归纳变量：头的块参数，入口边上传常量 `c0`、回边上传 `iv + step`（`step` 为常量）。
//! - 计数出口：循环里支配回边起点的块以 `llvm.cond_br (icmp pred (iv + off), K)` 结束（`off`、`K` 为常量），一个后继在循环外。
//!   按位宽逐轮算出第几轮走出口；别的出口（`break`、panic）只会更早离开，不影响。
//! - 展开：循环体复制成"轮数"份首尾相接，第 k 份的回边接第 k+1 份的头，最后一份的回边接只有 `llvm.unreachable` 的块；
//!   常量折叠、删死块留给之后的 instcombine。轮数不超过 `max-trip`；轮数 × 循环里 op 数不超过 `threshold`（缺省 200）的直接展开，
//!   不超过 `trial-threshold`（缺省 600）的先在函数的副本上展开并跑 instcombine，展开后不超过原来的 1.25 倍或多 200 个 op
//!   （取宽的）才展开（同 LLVM 完全展开时估算化简后的大小；门限接近 LLVM 的 UnrollThreshold 300 打折）。
//! - 循环外直接用到的循环里的值：改由出口块的块参数传出（各份传各自的值；出口块别的前驱须被它支配，传这个参数自己）；
//!   做不到（出口块有别的循环外前驱、定义不支配出口边）
//!   就不展开。循环里有 `noduplicate` / `convergent` 调用的不展开。

use alloc::vec::Vec;

use mlircontext::{BlockId, IdSet, OpId, RegionId, Traits, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::{Exec, Mapping, SsaCfg, Use};

use super::super::super::conversions::Build;
use super::instcombine::{cint, compare, mask, width};
use super::loops::{block_in, edge_operands, loops, offset_from, pointer_exit, Cfg, Loop};
use crate::passes::manager::{isolated_children, run_each};
use crate::{BranchTable, InstCombine, Pass, PassCx, PassError};

/// 完全展开常量次数的循环
pub struct LoopUnroll {
    max_trip: u64,
    threshold: usize,
    trial_threshold: usize,
    branches: BranchTable,
    combine: InstCombine,
}

impl Default for LoopUnroll {
    fn default() -> Self {
        Self { max_trip: 32, threshold: 200, trial_threshold: 600, branches: BranchTable::upstream(), combine: InstCombine::new() }
    }
}

impl LoopUnroll {
    /// 最多 32 轮；展开后不超过 32 个 op 的直接展开，不超过 1024 个的试展开
    pub fn new() -> Self {
        Self::default()
    }

    /// 试展开的上限（轮数 × 循环里的 op 数）
    pub fn trial_threshold(mut self, ops: usize) -> Self {
        self.trial_threshold = ops;
        self
    }

    /// 最多展开几轮
    pub fn max_trip(mut self, n: u64) -> Self {
        self.max_trip = n;
        self
    }

    /// 直接展开的上限（轮数 × 循环里的 op 数）
    pub fn threshold(mut self, ops: usize) -> Self {
        self.threshold = ops;
        self
    }
}

impl Pass for LoopUnroll {
    fn name(&self) -> &str {
        "llvm-loop-unroll"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            let children = isolated_children(ctx, ssa, op);
            return run_each(self, cx, ssa, children, exec);
        }
        for r in ssa.op(op).regions().to_vec() {
            // 每次展开一个循环后重算控制流图；外层循环可能因此成为可展开的。试过不划算的循环（按头块）不再试
            let mut rejected = IdSet::default();
            for _ in 0..64 {
                if !self.unroll_one(cx, ssa, op, r, &mut rejected, exec) {
                    break;
                }
            }
        }
        Ok(())
    }
}

/// 计数出口
struct Counted {
    c0: u64,
    step: u64,
    w: u32,
    /// 出口条件 `icmp pred (iv + off), k`
    pred: llvm::ICmpPredicate,
    off: u64,
    k: u64,
    /// 条件为真时走出口
    exit_on_true: bool,
    /// 整数归纳变量是循环头第几个块参数（指针计数的为 `None`）
    iv: Option<usize>,
}

impl Counted {
    /// 头执行的次数（最后一轮走出口）；`max` 轮内不出去时为 `None`
    fn iterations(&self, max: u64) -> Option<u64> {
        let mut v = self.c0;
        for t in 0..max {
            let x = mask(v.wrapping_add(self.off), self.w);
            if compare(self.pred, x, self.k, self.w) == self.exit_on_true {
                return Some(t + 1);
            }
            v = mask(v.wrapping_add(self.step), self.w);
        }
        None
    }
}

/// 整数归纳变量 `iv` 在循环 `l` 里只用作 `getelementptr` 的动态下标（基址一路经 gep 追到 `llvm.alloca`）、
/// 自身的比较与加常量（计数），且至少当过一次下标
fn indexes_stack(ssa: &SsaCfg<'_>, cfg: &Cfg, l: &Loop, iv: ValueId) -> bool {
    let in_loop = |o: OpId| ssa.op(o).parent_block().and_then(|b| cfg.index(b)).is_some_and(|b| l.contains(b));
    let on_stack = |mut p: ValueId| {
        for _ in 0..16 {
            let Some(d) = ssa.value(p).defining_op() else { return false };
            if ssa.op(d).is::<llvm::AllocaOp>() {
                return true;
            }
            let Some(g) = ssa.op(d).get::<llvm::GEPOp>() else { return false };
            p = g.base;
        }
        false
    };
    let mut indexed = false;
    for u in ssa.value(iv).uses() {
        if !in_loop(u.op) {
            continue;
        }
        let x = ssa.op(u.op);
        if let Some(g) = x.get::<llvm::GEPOp>() {
            if g.base == iv || !on_stack(g.base) {
                return false;
            }
            indexed = true;
        } else if !(x.is::<llvm::ICmpOp>() || x.is::<llvm::AddOp>() || x.is::<llvm::BrOp>() || x.is::<llvm::CondBrOp>()) {
            return false;
        }
    }
    indexed
}

/// 从 `x` 出发走得到 `l` 里的块
fn reaches_loop(cfg: &Cfg, x: usize, l: &Loop) -> bool {
    let mut seen = alloc::vec![false; cfg.blocks.len()];
    let mut stack = alloc::vec![x];
    while let Some(b) = stack.pop() {
        if l.contains(b) {
            return true;
        }
        if core::mem::replace(&mut seen[b], true) {
            continue;
        }
        stack.extend(cfg.succs[b].iter().copied());
    }
    false
}

/// 指针归纳变量的计数出口（切片迭代器）：见 [`pointer_exit`]；当作从 0 起、步长 `c`、比到 `n` 的整数计数
fn pointer_counted(ssa: &SsaCfg<'_>, cmp: &llvm::ICmpOp, args: &[ValueId], init: &[ValueId], next: &[ValueId], exit_on_true: bool) -> Option<Counted> {
    let (_, step, n) = pointer_exit(ssa, cmp, args, init, next)?;
    Some(Counted { c0: 0, step, w: 64, pred: cmp.predicate, off: 0, k: n, exit_on_true, iv: None })
}

impl LoopUnroll {
    /// 展开 region `r` 里一个可展开的循环（里层先）；展开了返回真
    fn unroll_one(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, func: OpId, r: RegionId, rejected: &mut IdSet<BlockId>, exec: &dyn Exec) -> bool {
        let Some(cfg) = Cfg::new(ssa, r) else { return false };
        for l in loops(&cfg) {
            if rejected.contains(&cfg.blocks[l.header]) {
                continue;
            }
            if self.try_unroll(cx, ssa, func, r, &cfg, &l, rejected, exec) {
                return true;
            }
        }
        false
    }

    #[allow(clippy::too_many_arguments)]
    fn try_unroll(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, func: OpId, r: RegionId, cfg: &Cfg, l: &Loop, rejected: &mut IdSet<BlockId>, exec: &dyn Exec) -> bool {
        let [latch] = l.latches[..] else { return false };
        let Some(entering) = l.entering(cfg) else { return false };
        let (hb, lb, pb) = (cfg.blocks[l.header], cfg.blocks[latch], cfg.blocks[entering]);
        let Some((_, _, init)) = edge_operands(ssa, &self.branches, pb, hb) else { return false };
        let Some((_, _, next)) = edge_operands(ssa, &self.branches, lb, hb) else { return false };
        let args = ssa.block(hb).args().to_vec();
        if init.len() != args.len() || next.len() != args.len() {
            return false;
        }
        let Some(c) = self.counted(ssa, cfg, l, latch, &args, &init, &next) else { return false };
        let Some(iters) = c.iterations(self.max_trip) else { return false };
        // 大小、能否复制
        let mut size = 0usize;
        for &b in &l.body {
            for o in ssa.block(cfg.blocks[b]).ops() {
                for x in ssa.op(o).preorder() {
                    size += 1;
                    if let Some(call) = ssa.op(x).get::<llvm::CallOp>() {
                        if call.noduplicate || call.convergent {
                            return false;
                        }
                    }
                }
            }
        }
        let total = usize::try_from(iters).map_or(usize::MAX, |n| n.saturating_mul(size));
        if total > self.trial_threshold {
            return false;
        }
        // 归纳变量在循环里只当栈上数组（alloca）的下标：展开后下标成常量，之后的 SROA 把数组拆进寄存器（matmul4 的 4×4 数组）；
        // 这份收益 instcombine 试算看不到，同 LLVM 完全展开时对 alloca 的放宽，到试展开的上限都直接展开
        let stack = c.iv.is_some_and(|i| indexes_stack(ssa, cfg, l, args[i]));
        if total > self.threshold && !stack && !self.folds(cx, ssa, func, r, cfg, l, latch, iters, exec) {
            rejected.insert(hb);
            return false;
        }
        if !self.route_live_outs(ssa, r, cfg, l) {
            return false;
        }
        self.expand(cx, ssa, r, cfg, l, hb, lb, iters);
        true
    }

    /// 在函数的副本上展开、跑 instcombine：不比原来大
    #[allow(clippy::too_many_arguments)]
    fn folds(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, func: OpId, r: RegionId, cfg: &Cfg, l: &Loop, latch: usize, iters: u64, exec: &dyn Exec) -> bool {
        let Some(ri) = ssa.op(func).regions().iter().position(|&x| x == r) else { return false };
        let before = ssa.op(func).preorder().count();
        let mut map = Mapping::new();
        let copy = ssa.op_mut(func).clone_op(&mut map);
        let r2 = ssa.op(copy).regions()[ri];
        // 副本的块与原来的一一对应、次序相同：循环的块号照用
        let ok = match Cfg::new(ssa, r2) {
            Some(cfg2) if cfg2.blocks.len() == cfg.blocks.len() && self.route_live_outs(ssa, r2, &cfg2, l) => {
                let (hb, lb) = (cfg2.blocks[l.header], cfg2.blocks[latch]);
                self.expand(cx, ssa, r2, &cfg2, l, hb, lb, iters);
                self.combine.run(cx, ssa, copy, exec).is_ok()
            }
            _ => false,
        };
        let after = ssa.op(copy).preorder().count();
        ssa.op_mut(copy).erase();
        // 允许变大到原来的 1.25 倍或多 200 个 op，取宽的（产物速度优先，12.19；数字由 42 定）
        ok && after <= (before + before / 4).max(before + 200)
    }

    /// 找归纳变量与计数出口
    #[allow(clippy::too_many_arguments)]
    fn counted(&self, ssa: &SsaCfg<'_>, cfg: &Cfg, l: &Loop, latch: usize, args: &[ValueId], init: &[ValueId], next: &[ValueId]) -> Option<Counted> {
        for &e in &l.body {
            if !cfg.dominates(e, latch) {
                continue;
            }
            let Some(term) = ssa.block(cfg.blocks[e]).last_op() else { continue };
            let Some(br) = ssa.op(term).get::<llvm::CondBrOp>() else { continue };
            let in_t = cfg.index(br.true_dest).is_some_and(|t| l.contains(t));
            let in_f = cfg.index(br.false_dest).is_some_and(|f| l.contains(f));
            if in_t == in_f {
                continue;
            }
            let Some(cmp) = ssa.value(br.condition).defining::<llvm::ICmpOp>() else { continue };
            if let Some(c) = pointer_counted(ssa, &cmp, args, init, next, !in_t) {
                return Some(c);
            }
            let Some(k) = cint(ssa, cmp.rhs) else { continue };
            for (j, &a) in args.iter().enumerate() {
                let Some(off) = offset_from(ssa, cmp.lhs, a) else { continue };
                let Some(w) = width(ssa.value(a).ty()) else { continue };
                let Some(c0) = cint(ssa, init[j]) else { continue };
                let Some(step) = offset_from(ssa, next[j], a).filter(|&s| s != 0) else { continue };
                return Some(Counted { c0, step, w, pred: cmp.predicate, off, k, exit_on_true: !in_t, iv: Some(j) });
            }
        }
        None
    }

    /// 循环外直接用到的循环里的值改由出口块的块参数传出；做不到返回假（IR 没动）
    fn route_live_outs(&self, ssa: &mut SsaCfg<'_>, r: RegionId, cfg: &Cfg, l: &Loop) -> bool {
        let exits = l.exits(cfg);
        // （值，所在块，出口，循环外的用处）
        let mut plan: Vec<(ValueId, usize, usize, Vec<Use>)> = Vec::new();
        for &b in &l.body {
            let blk = cfg.blocks[b];
            let mut defs: Vec<ValueId> = ssa.block(blk).args().to_vec();
            for o in ssa.block(blk).ops() {
                defs.extend_from_slice(ssa.op(o).results());
            }
            for v in defs {
                // 循环外的用处按所在的出口分组（同 LLVM 的 LCSSA：每个出口各一个 phi）——如边界检查的 panic 块
                // 各自是一个出口，同一个下标传给好几个
                let mut by_exit: Vec<(usize, Vec<Use>)> = Vec::new();
                for u in ssa.value(v).uses() {
                    let Some(ub) = block_in(ssa, u.op, r).and_then(|x| cfg.index(x)) else { return false };
                    if l.contains(ub) {
                        continue;
                    }
                    let Some(&x) = exits.iter().find(|&&x| cfg.dominates(x, ub)) else { return false };
                    match by_exit.iter_mut().find(|(e, _)| *e == x) {
                        Some((_, us)) => us.push(*u),
                        None => by_exit.push((x, alloc::vec![*u])),
                    }
                }
                for (x, outside) in by_exit {
                    // 出口的前驱：在循环里的（定义要支配它），或被出口支配的（如出口自己是另一个循环的头，传新参数自己）
                    if cfg.preds[x].iter().any(|&p| if l.contains(p) { !cfg.dominates(b, p) } else { !cfg.dominates(x, p) }) {
                        return false;
                    }
                    // 有后一种前驱时，从出口回不到这个循环（否则绕回来时值已变）
                    if cfg.preds[x].iter().any(|&p| !l.contains(p)) && reaches_loop(cfg, x, l) {
                        return false;
                    }
                    plan.push((v, b, x, outside));
                }
            }
        }
        // 先确认各出口边都能改操作数
        for (_, _, x, _) in &plan {
            for &p in &cfg.preds[*x] {
                let Some(term) = ssa.block(cfg.blocks[p]).last_op() else { return false };
                if self.branches.get(ssa.op(term).data().name()).is_none() {
                    return false;
                }
            }
        }
        for (v, _, x, outside) in plan {
            let xb = cfg.blocks[x];
            let ty = ssa.value(v).ty().clone();
            let a = ssa.block_mut(xb).add_arg(ty, None);
            for &p in &cfg.preds[x] {
                let term = ssa.block(cfg.blocks[p]).last_op().expect("checked");
                let slots: Vec<usize> = ssa.op(term).successors().iter().enumerate().filter(|&(_, &s)| s == xb).map(|(i, _)| i).collect();
                let h = self.branches.get(ssa.op(term).data().name()).expect("checked");
                let pass = if l.contains(p) { v } else { a };
                for i in slots {
                    let mut ops = h.operands(ssa, term, i).unwrap_or_default();
                    ops.push(pass);
                    h.set_operands(ssa, term, i, ops);
                }
            }
            for u in outside {
                ssa.op_mut(u.op).set_operand(u.index as usize, a);
            }
        }
        true
    }

    /// 复制循环体：共 `iters` 份（原来的算第 0 份）
    #[allow(clippy::too_many_arguments)]
    fn expand(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId, cfg: &Cfg, l: &Loop, hb: BlockId, lb: BlockId, iters: u64) {
        let order: Vec<BlockId> = cfg.dom_order(&l.body).into_iter().map(|b| cfg.blocks[b]).collect();
        let mut heads: Vec<BlockId> = alloc::vec![hb];
        let mut latches: Vec<BlockId> = alloc::vec![lb];
        for _ in 1..iters {
            let mut map = Mapping::new();
            for &b in &order {
                let nb = ssa.region_mut(r).add_block();
                map.map_block(b, nb);
                for v in ssa.block(b).args().to_vec() {
                    let ty = ssa.value(v).ty().clone();
                    let nv = ssa.block_mut(nb).add_arg(ty, None);
                    map.map_value(v, nv);
                }
            }
            for &b in &order {
                let nb = map.block(b);
                for o in ssa.block(b).ops().collect::<Vec<_>>() {
                    let c = ssa.op_mut(o).clone_op(&mut map);
                    ssa.op_mut(c).insert(mlirformat::At::End(nb));
                }
            }
            heads.push(map.block(hb));
            latches.push(map.block(lb));
        }
        // 最后一份的回边接走不到的块（参数同头）
        let dead = ssa.region_mut(r).add_block();
        for v in ssa.block(hb).args().to_vec() {
            let ty = ssa.value(v).ty().clone();
            ssa.block_mut(dead).add_arg(ty, None);
        }
        Build::new(ssa, cx.dialects()).op(&llvm::UnreachableOp::default(), mlirformat::At::End(dead));
        for (k, &lt) in latches.iter().enumerate() {
            let to = heads.get(k + 1).copied().unwrap_or(dead);
            let term = ssa.block(lt).last_op().expect("a latch ends in a branch");
            let n = ssa.op(term).successors().len();
            for i in 0..n {
                if ssa.op(term).successors()[i] == heads[k] {
                    ssa.op_mut(term).set_successor(i, to);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::{InstCombine, PassManager};

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(LoopUnroll::new()).add(InstCombine::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 0..4 求平方和：展开后折成常量；出口块直接用循环里的值（改由块参数传出）
    /// 归纳变量传给两个出口（rustc 边界检查各一个 panic 块，matmul4 的 i / j / k 循环）：每个出口各加一个块参数
    /// （LCSSA），照样展开；以前同一个值从两个出口用到就不展开
    #[test]
    fn iv_used_by_two_exits() {
        let src = r#"llvm.func @g(i64)
llvm.func @f(%p: !llvm.ptr, %a: i1, %b: i1) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c4 = llvm.mlir.constant(4 : i64) : i64
  llvm.br ^bb1(%c0, %c0 : i64, i64)
^bb1(%i: i64, %s: i64):
  %more = llvm.icmp "ult" %i, %c4 : i64
  llvm.cond_br %more, ^bb2, ^bb6
^bb2:
  llvm.cond_br %a, ^bb3, ^bb4
^bb3:
  llvm.cond_br %b, ^bb5, ^bb7
^bb4:
  llvm.call @g(%i) : (i64) -> ()
  llvm.unreachable
^bb7:
  llvm.call @g(%i) : (i64) -> ()
  llvm.unreachable
^bb5:
  %x = llvm.getelementptr %p[%i] : (!llvm.ptr, i64) -> !llvm.ptr, i64
  %v = llvm.load %x : !llvm.ptr -> i64
  %t = llvm.add %s, %v : i64
  %n = llvm.add %i, %c1 : i64
  llvm.br ^bb1(%n, %t : i64, i64)
^bb6:
  llvm.return %s : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("icmp"), "四轮全展开、计数比较折掉：{got}");
        assert_eq!(got.matches("llvm.load").count(), 4, "{got}");
    }

    /// 归纳变量只当栈上数组的下标（matmul4 的 j 循环）：16 轮 × 约 28 个 op 超过直接展开的 200，展开后 instcombine 也缩不回去
    /// （试展开会拒），但下标成常量后 SROA 能拆数组，照样展开
    #[test]
    fn stack_indexed_unrolls() {
        let src = r#"llvm.func @f() -> f32 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c16 = llvm.mlir.constant(16 : i64) : i64
  %n = llvm.mlir.constant(64 : i64) : i64
  %a0 = llvm.alloca %n x f32 : (i64) -> !llvm.ptr
  %a1 = llvm.alloca %n x f32 : (i64) -> !llvm.ptr
  llvm.br ^bb1(%c0 : i64)
^bb1(%i: i64):
  %more = llvm.icmp "ult" %i, %c16 : i64
  llvm.cond_br %more, ^bb2, ^bb3
^bb2:
  %g0 = llvm.getelementptr %a0[%i] : (!llvm.ptr, i64) -> !llvm.ptr, f32
  %x0 = llvm.load %g0 : !llvm.ptr -> f32
  %y0 = llvm.fmul %x0, %x0 : f32
  llvm.store %y0, %g0 : f32, !llvm.ptr
  %g1 = llvm.getelementptr %a1[%i] : (!llvm.ptr, i64) -> !llvm.ptr, f32
  %x1 = llvm.load %g1 : !llvm.ptr -> f32
  %y1 = llvm.fmul %x1, %x1 : f32
  llvm.store %y1, %g1 : f32, !llvm.ptr
  %g2 = llvm.getelementptr %a0[%i] : (!llvm.ptr, i64) -> !llvm.ptr, f32
  %x2 = llvm.load %g2 : !llvm.ptr -> f32
  %y2 = llvm.fmul %x2, %x2 : f32
  llvm.store %y2, %g2 : f32, !llvm.ptr
  %g3 = llvm.getelementptr %a1[%i] : (!llvm.ptr, i64) -> !llvm.ptr, f32
  %x3 = llvm.load %g3 : !llvm.ptr -> f32
  %y3 = llvm.fmul %x3, %x3 : f32
  llvm.store %y3, %g3 : f32, !llvm.ptr
  %g4 = llvm.getelementptr %a0[%i] : (!llvm.ptr, i64) -> !llvm.ptr, f32
  %x4 = llvm.load %g4 : !llvm.ptr -> f32
  %y4 = llvm.fmul %x4, %x4 : f32
  llvm.store %y4, %g4 : f32, !llvm.ptr
  %g5 = llvm.getelementptr %a1[%i] : (!llvm.ptr, i64) -> !llvm.ptr, f32
  %x5 = llvm.load %g5 : !llvm.ptr -> f32
  %y5 = llvm.fmul %x5, %x5 : f32
  llvm.store %y5, %g5 : f32, !llvm.ptr
  %nx = llvm.add %i, %c1 : i64
  llvm.br ^bb1(%nx : i64)
^bb3:
  %r = llvm.load %a0 : !llvm.ptr -> f32
  llvm.return %r : f32
}
"#;
        let got = run(src);
        assert!(!got.contains("icmp"), "{got}");
        assert_eq!(got.matches("llvm.fmul").count(), 96, "{got}");
    }

    #[test]
    fn constant_trip() {
        let src = r#"llvm.func @f() -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c4 = llvm.mlir.constant(4 : i64) : i64
  llvm.br ^bb1(%c0, %c0 : i64, i64)
^bb1(%i: i64, %s: i64):
  %sq = llvm.mul %i, %i : i64
  %t = llvm.add %s, %sq : i64
  %n = llvm.add %i, %c1 : i64
  %done = llvm.icmp "eq" %n, %c4 : i64
  llvm.cond_br %done, ^bb2, ^bb1(%n, %t : i64, i64)
^bb2:
  llvm.return %t : i64
}
"#;
        let want = r#"llvm.func @f() -> i64 {
  %0 = llvm.mlir.constant(14 : i64) : i64
  llvm.return %0 : i64
}
"#;
        let got = run(src);
        assert_eq!(got, want, "{got}");
    }

    /// 超过直接展开的大小（30 轮 × 约 11 个 op）：试展开后折不掉、变大超过 1.25 倍且多出 200 个 op 以上的不展开；
    /// 能折成常量的（20 轮平方和）照样展开
    #[test]
    fn trial() {
        let src = r#"llvm.func @g(i64)
llvm.func @f(%a: i64, %b: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c20 = llvm.mlir.constant(20 : i64) : i64
  %c30 = llvm.mlir.constant(30 : i64) : i64
  llvm.br ^bb1(%c0, %c0 : i64, i64)
^bb1(%i: i64, %s: i64):
  %sq = llvm.mul %i, %i : i64
  %x = llvm.xor %sq, %s : i64
  %t = llvm.add %x, %sq : i64
  %n = llvm.add %i, %c1 : i64
  %done = llvm.icmp "eq" %n, %c20 : i64
  llvm.cond_br %done, ^bb2(%c0 : i64), ^bb1(%n, %t : i64, i64)
^bb2(%j: i64):
  %a1 = llvm.mul %j, %a : i64
  %a2 = llvm.xor %a1, %b : i64
  %a3 = llvm.add %a2, %a : i64
  %a4 = llvm.mul %a3, %b : i64
  %a5 = llvm.xor %a4, %a1 : i64
  %a6 = llvm.add %a5, %a2 : i64
  %a7 = llvm.or %a6, %a3 : i64
  %y2 = llvm.xor %a7, %t : i64
  llvm.call @g(%y2) : (i64) -> ()
  %n2 = llvm.add %j, %c1 : i64
  %d2 = llvm.icmp "eq" %n2, %c30 : i64
  llvm.cond_br %d2, ^bb3, ^bb2(%n2 : i64)
^bb3:
  llvm.return %t : i64
}
"#;
        let got = run(src);
        // 第一个循环折成常量，第二个保留
        assert_eq!(got.matches("llvm.cond_br").count(), 1, "{got}");
        assert_eq!(got.matches("llvm.call").count(), 1, "{got}");
    }

    /// 次数不是常量、轮数太多的不展开
    #[test]
    fn not_counted() {
        let src = r#"llvm.func @f(%m: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %big = llvm.mlir.constant(1000 : i64) : i64
  llvm.br ^bb1(%c0 : i64)
^bb1(%i: i64):
  %n = llvm.add %i, %c1 : i64
  %d = llvm.icmp "ult" %n, %m : i64
  llvm.cond_br %d, ^bb1(%n : i64), ^bb2(%n : i64)
^bb2(%j: i64):
  llvm.br ^bb3(%c0 : i64)
^bb3(%k: i64):
  %k1 = llvm.add %k, %c1 : i64
  %e = llvm.icmp "ult" %k1, %big : i64
  llvm.cond_br %e, ^bb3(%k1 : i64), ^bb4
^bb4:
  %r = llvm.add %j, %k1 : i64
  llvm.return %r : i64
}
"#;
        let got = run(src);
        assert!(got.matches("llvm.cond_br").count() == 2, "{got}");
    }

    /// 切片迭代器式的指针循环：p 从 a 走到 a+16、每圈 +4，共 4 圈，展开后没有循环
    #[test]
    fn pointer_trip() {
        let src = r#"llvm.func @f(%a: !llvm.ptr) -> i32 {
  %c0 = llvm.mlir.constant(0 : i32) : i32
  %end = llvm.getelementptr %a[16] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%c0, %a : i32, !llvm.ptr)
^bb1(%s: i32, %p: !llvm.ptr):
  %done = llvm.icmp "eq" %p, %end : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %x = llvm.load %p : !llvm.ptr -> i32
  %s2 = llvm.add %s, %x : i32
  %q = llvm.getelementptr %p[4] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%s2, %q : i32, !llvm.ptr)
^bb3:
  llvm.return %s : i32
}
"#;
        let out = run(src);
        assert!(!out.contains("^bb1("), "{out}");
        assert_eq!(out.matches("llvm.load").count(), 4, "{out}");
    }
}
