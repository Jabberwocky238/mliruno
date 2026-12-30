//! `LoopUnroll`：次数是常量的循环整个展开（LLVM `LoopUnrollPass` 的完全展开；mliruno 专有，`llvm-loop-unroll`）。
//!
//! - 循环：一条回边、从循环外只有一个前驱进头。
//! - 归纳变量：头的块参数，入口边上传常量 `c0`、回边上传 `iv + step`（`step` 为常量）。
//! - 计数出口：循环里支配回边起点的块以 `llvm.cond_br (icmp pred (iv + off), K)` 结束（`off`、`K` 为常量），一个后继在循环外。
//!   按位宽逐轮算出第几轮走出口；别的出口（`break`、panic）只会更早离开，不影响。
//! - 展开：循环体复制成"轮数"份首尾相接，第 k 份的回边接第 k+1 份的头，最后一份的回边接只有 `llvm.unreachable` 的块；
//!   常量折叠、删死块留给之后的 instcombine。轮数不超过 `max-trip`；轮数 × 循环里 op 数不超过 `threshold`（缺省 300，同 LLVM -O3 的 UnrollThresholdAggressive）的直接展开，
//!   不超过 `trial-threshold`（缺省 600）的先在函数的副本上展开并跑 instcombine，展开后不超过原来的 1.25 倍或多 200 个 op
//!   （取宽的）才展开（同 LLVM 完全展开时估算化简后的大小）。
//! - 循环外直接用到的循环里的值：改由出口块的块参数传出（各份传各自的值；出口块别的前驱须被它支配，传这个参数自己）；
//!   做不到（出口块有别的循环外前驱、定义不支配出口边）
//!   就不展开。循环里有 `noduplicate` / `convergent` 调用的不展开。
//! - 按运行时次数展开（LLVM `UnrollRuntimeLoopRemainder` 的简化，余数在后）：完全展开不了的内层循环，形状是"头判 `iv <u n`、
//!   一个循环体块回到头"，`iv` 每圈加循环不变的步长 `st`、`n` 循环不变，循环体（含头）至多 [`RUNTIME_MAX_OPS`] 个 op、没有调用：
//!   前面加一个主循环——头判 `iv <u n` 且 `n - iv >u 3·st`（3·st 在入口算好，溢出时取全 1，主循环不进），成立时连做
//!   [`RUNTIME_FACTOR`] 圈（中间不判出口：前面的条件保证这几圈都在界内、iv 也不回绕），否则进原循环做完余下的圈（原循环即余数循环）。
//! - 剥第一圈（LLVM `computePeelCount` 里"头的 phi 过一圈就不变"的情形）：最里层循环的头参数从第二圈起是同一个常量、
//!   循环里又拿它判断（`serialize_seq` 的"首个 / 其余"、`intersperse`）：复制一份循环体放在前面只做第一圈，循环里这个参数
//!   换成常量，判断折掉。循环体至多 [`PEEL_MAX_OPS`] 个 op。
//!   回边的 `loop_annotation` 带 `disable` / `runtimeDisable`（同 LLVM 给向量化余数循环的标记）时不展开。

use crate::consts::CtxBuild;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{BlockId, IdSet, OpId, RegionId, Traits, ValueId, AttrData};
use mlirformat::ApInt;
use mlirformat::ConstQuery;
use mlirformat::dialects::llvm;
use mlircontext::{Mapping, StaticSingleAssignment, Use};

use crate::passes::conversions::Build;

use crate::analysis::{block_in, edge_operands, loops, offset_from, pointer_exit, Cfg, Loop};
use crate::passes::manager::{isolated_children, run_each};
use crate::{BranchTable, InstCombine, Pass, PassCx, PassError};

/// 完全展开常量次数的循环
pub struct LoopUnroll<E> {
    max_trip: u64,
    threshold: usize,
    trial_threshold: usize,
    branches: BranchTable,
    combine: InstCombine,
    /// 完全展开不了的内层循环按运行时次数展开（[`LoopUnroll::full_only`] 关掉）
    runtime: bool,
    /// 真展开过循环的函数接着跑的 pass（[`LoopUnroll::then`]；没展开的函数不跑，省编译时间）
    then: Vec<alloc::boxed::Box<dyn Pass<E>>>,
}

impl<E> Default for LoopUnroll<E> {
    fn default() -> Self {
        Self { max_trip: 32, threshold: 300, trial_threshold: 600, branches: BranchTable::upstream(), combine: InstCombine::new(), runtime: true, then: Vec::new() }
    }
}

impl<E: Executor + Sync> LoopUnroll<E> {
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

    /// 真展开过循环的函数接着跑 `p`（按加的次序；没展开的函数跳过）：展开后才有用的清理（SROA 拆只剩常量下标的数组等）
    pub fn then(mut self, p: alloc::boxed::Box<dyn Pass<E>>) -> Self {
        self.then.push(p);
        self
    }

    /// 只完全展开，不按运行时次数展开（循环向量化之前用，同 LLVM 函数化简管线里的 LoopFullUnrollPass）
    pub fn full_only(mut self) -> Self {
        self.runtime = false;
        self
    }
}

impl<E: Executor + Sync> Pass<E> for LoopUnroll<E> {
    fn name(&self) -> &str {
        "llvm-loop-unroll"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            let children = isolated_children(ctx, ssa, op);
            return run_each((exec, cx), self, ssa, children);
        }
        let mut unrolled = false;
        for r in ssa.op(op).regions().to_vec() {
            // 每次展开一个循环后重算控制流图；外层循环可能因此成为可展开的。试过不划算的循环（按头块）不再试
            let mut rejected = IdSet::default();
            for _ in 0..64 {
                if !self.unroll_one((exec, cx), ssa, op, r, &mut rejected) {
                    break;
                }
                unrolled = true;
                // 展开出的各份里出口判断都是常量（同 LLVM simplifyLoopAfterUnroll）：先折掉，外层循环才只剩一条回边
                // （matmul4 的 k 展开后每份的 k < 4 判断都连回 j 的头，j 有 5 条回边、展开不了）
                if self.combine.run((exec, cx), ssa, op).is_err() {
                    break;
                }
            }
            // 剥过的循环里那个参数已换成常量，不会再剥
            for _ in 0..64 {
                if !self.peel_one(ssa, r) {
                    break;
                }
                unrolled = true;
            }
            // 完全展开不了的内层循环按运行时次数展开；做过的（按原循环的头，它成了余数循环）不再做
            let mut done = IdSet::default();
            for _ in 0..if self.runtime { 64 } else { 0 } {
                if !self.runtime_one(cx, ssa, r, &mut done) {
                    break;
                }
                unrolled = true;
            }
        }
        if unrolled {
            for p in &self.then {
                p.run((exec, cx), ssa, op)?;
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
            let x = ApInt::low_bits(v.wrapping_add(self.off), self.w);
            if self.pred.holds(x, self.k, self.w) == self.exit_on_true {
                return Some(t + 1);
            }
            v = ApInt::low_bits(v.wrapping_add(self.step), self.w);
        }
        None
    }
}

/// [`simulate`] 里表达式求值的深度上限
const SIM_DEPTH: u32 = 12;

/// `v` 在块参数取 `env` 时的值（w 位，按位宽截断）：常量、块参数、纯整数运算；别的为 `None`
fn sim_eval(ssa: &StaticSingleAssignment<'_>, v: ValueId, args: &[ValueId], env: &[Option<u64>], depth: u32) -> Option<u64> {
    let ctx = ssa.ctx();
    let w = ctx.scalar_int_width(ssa.value(v).ty()).filter(|&w| w <= 64)?;
    if let Some(i) = args.iter().position(|&a| a == v) {
        return env[i].map(|x| ApInt::low_bits(x, w));
    }
    if let Some(c) = ssa.const_u64(v) {
        return Some(ApInt::low_bits(c, w));
    }
    if depth == 0 {
        return None;
    }
    let d = ssa.value(v).defining_op()?;
    let op = ssa.op(d);
    let ev = |x: ValueId| sim_eval(ssa, x, args, env, depth - 1);
    let r = if let Some(o) = op.get::<llvm::AddOp>() {
        ev(o.lhs)?.wrapping_add(ev(o.rhs)?)
    } else if let Some(o) = op.get::<llvm::SubOp>() {
        ev(o.lhs)?.wrapping_sub(ev(o.rhs)?)
    } else if let Some(o) = op.get::<llvm::MulOp>() {
        ev(o.lhs)?.wrapping_mul(ev(o.rhs)?)
    } else if let Some(o) = op.get::<llvm::AndOp>() {
        ev(o.lhs)? & ev(o.rhs)?
    } else if let Some(o) = op.get::<llvm::OrOp>() {
        ev(o.lhs)? | ev(o.rhs)?
    } else if let Some(o) = op.get::<llvm::XOrOp>() {
        ev(o.lhs)? ^ ev(o.rhs)?
    } else if let Some(o) = op.get::<llvm::ShlOp>() {
        let k = ev(o.rhs)?;
        if k >= u64::from(w) {
            return None;
        }
        ev(o.lhs)? << k
    } else if let Some(o) = op.get::<llvm::LShrOp>() {
        let k = ev(o.rhs)?;
        if k >= u64::from(w) {
            return None;
        }
        ev(o.lhs)? >> k
    } else {
        return None;
    };
    Some(ApInt::low_bits(r, w))
}

/// 归纳变量不是仿射的计数循环：计数出口的比较两边、及它们用到的头参数在回边上的新值，都能由常量初值经纯整数运算算出时，
/// 逐圈算出第几圈走出口（同 LLVM 的 computeExitCountExhaustively）；`max` 圈内不出去或算不出为 `None`
#[allow(clippy::too_many_arguments)]
fn simulate(ssa: &StaticSingleAssignment<'_>, cfg: &Cfg, l: &Loop, latch: usize, args: &[ValueId], init: &[ValueId], next: &[ValueId], max: u64) -> Option<u64> {
    let ctx = ssa.ctx();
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
        let out = if in_t { br.false_dest } else { br.true_dest };
        if ssa.block(out).last_op().is_some_and(|t| ssa.op(t).is::<llvm::UnreachableOp>()) {
            continue;
        }
        let Some(cmp) = ssa.value(br.condition).defining::<llvm::ICmpOp>() else { continue };
        let Some(w) = ctx.scalar_int_width(ssa.value(cmp.lhs).ty()).filter(|&w| w <= 64) else { continue };
        // 初值：常量的参数有值，其余 None（用到就算不出）
        let mut env: Vec<Option<u64>> = init.iter().map(|&v| ssa.const_u64(v)).collect();
        let mut ok = true;
        for t in 0..max {
            let (Some(a), Some(b)) = (sim_eval(ssa, cmp.lhs, args, &env, SIM_DEPTH), sim_eval(ssa, cmp.rhs, args, &env, SIM_DEPTH)) else {
                ok = false;
                break;
            };
            if cmp.predicate.holds(a, b, w) == !in_t {
                return Some(t + 1);
            }
            // 有值的参数按回边算下一圈（算不出的变 None：之后用到就停）
            let nenv: Vec<Option<u64>> = next.iter().enumerate().map(|(j, &n)| env[j].and_then(|_| sim_eval(ssa, n, args, &env, SIM_DEPTH))).collect();
            env = nenv;
        }
        if ok {
            return None;
        }
    }
    None
}

/// 整数归纳变量 `iv` 在循环 `l` 里只用作 `getelementptr` 的动态下标（基址一路经 gep 追到 `llvm.alloca`）、
/// 自身的比较与加常量（计数），且至少当过一次下标
fn indexes_stack(ssa: &StaticSingleAssignment<'_>, cfg: &Cfg, l: &Loop, iv: ValueId) -> bool {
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

/// 块参数 `a` 是指针归纳变量：初值落在 `alloca` 上，下一圈是 `a` 的常量偏移 getelementptr
fn ptr_walks_stack(ssa: &StaticSingleAssignment<'_>, a: ValueId, init: ValueId, next: ValueId) -> bool {
    let Some(g) = ssa.value(next).defining::<llvm::GEPOp>() else { return false };
    g.base == a && g.dynamic_indices.is_empty() && crate::analysis::root_alloca(ssa, init).is_some()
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
fn pointer_counted(ssa: &StaticSingleAssignment<'_>, cmp: &llvm::ICmpOp, args: &[ValueId], init: &[ValueId], next: &[ValueId], exit_on_true: bool) -> Option<Counted> {
    let (_, step, n) = pointer_exit(ssa, cmp, args, init, next)?;
    Some(Counted { c0: 0, step, w: 64, pred: cmp.predicate, off: 0, k: n, exit_on_true, iv: None })
}

impl<E: Executor + Sync> LoopUnroll<E> {
    /// 展开 region `r` 里一个可展开的循环（里层先）；展开了返回真
    fn unroll_one(&self, (exec, cx): (&(impl Executor + Sync), PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, func: OpId, r: RegionId, rejected: &mut IdSet<BlockId>) -> bool {
        let Some(cfg) = Cfg::new(ssa, r) else { return false };
        for l in loops(&cfg) {
            if rejected.contains(&cfg.blocks[l.header]) {
                continue;
            }
            if self.try_unroll((exec, cx), ssa, func, r, &cfg, &l, rejected) {
                return true;
            }
        }
        false
    }

    #[allow(clippy::too_many_arguments)]
    fn try_unroll(&self, (exec, cx): (&(impl Executor + Sync), PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, func: OpId, r: RegionId, cfg: &Cfg, l: &Loop, rejected: &mut IdSet<BlockId>) -> bool {
        let [latch] = l.latches[..] else { return false };
        let Some(entering) = l.entering(cfg) else { return false };
        let (hb, lb, pb) = (cfg.blocks[l.header], cfg.blocks[latch], cfg.blocks[entering]);
        let Some((_, _, init)) = edge_operands(ssa, &self.branches, pb, hb) else { return false };
        let Some((_, _, next)) = edge_operands(ssa, &self.branches, lb, hb) else { return false };
        let args = ssa.block(hb).args().to_vec();
        if init.len() != args.len() || next.len() != args.len() {
            return false;
        }
        let c = self.counted(ssa, cfg, l, latch, &args, &init, &next);
        // 不是仿射归纳变量时逐圈求值（同 LLVM computeExitCountExhaustively）：bsearch 的 size = size - size / 2
        let iters = match &c {
            Some(c) => c.iterations(self.max_trip),
            None => simulate(ssa, cfg, l, latch, &args, &init, &next, self.max_trip),
        };
        let Some(iters) = iters else { return false };
        let Some(size) = copy_size(ssa, cfg, l) else { return false };
        let total = usize::try_from(iters).map_or(usize::MAX, |n| n.saturating_mul(size));
        // 逐圈求值数出的圈数只在展开后不超过直接展开的门限时用（不试算、不按栈访问放宽）：放宽后 serde_json 的代码量涨了 10 倍
        if c.is_none() && total > self.threshold {
            return false;
        }
        // 归纳变量在循环里只当栈上数组（alloca）的下标：展开后下标成常量，之后的 SROA 把数组拆进寄存器（matmul4 的 4×4 数组）；
        // 这份收益 instcombine 试算看不到，同 LLVM 完全展开时对 alloca 的放宽（展开后能提升的栈访问算作省掉的代价）：
        // 上限放到试展开上限的 STACK_FACTOR 倍，直接展开。matmul4 的 i 循环（里面 j、k 已展开）约 900 个 op，原来被 600 挡住
        // 或者有一个指针归纳变量从栈上数组出发、每圈按常量偏移走（sha1 / sha256 填消息字 W[16] 的 iter_mut()）：展开后地址都是常量
        let stack = c.as_ref().and_then(|c| c.iv).is_some_and(|i| indexes_stack(ssa, cfg, l, args[i])) || (0..args.len()).any(|j| ptr_walks_stack(ssa, args[j], init[j], next[j]));
        if total > if stack { self.trial_threshold.saturating_mul(STACK_FACTOR) } else { self.trial_threshold } {
            return false;
        }
        if total > self.threshold && !stack && !self.folds((exec, cx), ssa, func, r, cfg, l, latch, iters) {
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
    fn folds(&self, (exec, cx): (&(impl Executor + Sync), PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, func: OpId, r: RegionId, cfg: &Cfg, l: &Loop, latch: usize, iters: u64) -> bool {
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
                self.combine.run((exec, cx), ssa, copy).is_ok()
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
    fn counted(&self, ssa: &StaticSingleAssignment<'_>, cfg: &Cfg, l: &Loop, latch: usize, args: &[ValueId], init: &[ValueId], next: &[ValueId]) -> Option<Counted> {
        let ctx = ssa.ctx();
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
            // 出到以 unreachable 收尾的块（越界检查的 panic）不是计数出口：先找真的出口，否则会多算圈数
            let out = if in_t { br.false_dest } else { br.true_dest };
            if ssa.block(out).last_op().is_some_and(|t| ssa.op(t).is::<llvm::UnreachableOp>()) {
                continue;
            }
            let Some(cmp) = ssa.value(br.condition).defining::<llvm::ICmpOp>() else { continue };
            if let Some(c) = pointer_counted(ssa, &cmp, args, init, next, !in_t) {
                return Some(c);
            }
            let Some(k) = ssa.const_u64(cmp.rhs) else { continue };
            for (j, &a) in args.iter().enumerate() {
                let Some(off) = offset_from(ssa, cmp.lhs, a) else { continue };
                let Some(w) = ctx.scalar_int_width(ssa.value(a).ty()) else { continue };
                let Some(c0) = ssa.const_u64(init[j]) else { continue };
                let Some(step) = offset_from(ssa, next[j], a).filter(|&s| s != 0) else { continue };
                return Some(Counted { c0, step, w, pred: cmp.predicate, off, k, exit_on_true: !in_t, iv: Some(j) });
            }
        }
        None
    }

    /// 循环外直接用到的循环里的值改由出口块的块参数传出；做不到返回假（IR 没动）
    fn route_live_outs(&self, ssa: &mut StaticSingleAssignment<'_>, r: RegionId, cfg: &Cfg, l: &Loop) -> bool {
        let ctx = &ssa.ctx().clone();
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
                    // 支配这个用处的出口里最近的那个（其余的都支配它）：外层循环的头也是出口、支配整个外层循环体，
                    // 不能把越界检查 panic 块里的用处算到它头上（xxh3 accumulate_512 的 lane 循环因此展开不了）
                    let mut doms = exits.iter().copied().filter(|&x| cfg.dominates(x, ub));
                    let Some(first) = doms.next() else { return false };
                    let x = doms.fold(first, |best, y| if cfg.dominates(best, y) { y } else { best });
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
                if self.branches.get(ctx.sym_str(ssa.op(term).data().name())).is_none() {
                    return false;
                }
            }
        }
        for (v, _, x, outside) in plan {
            let xb = cfg.blocks[x];
            let ty = ssa.value(v).ty();
            let a = ssa.block_mut(xb).add_arg(ty, None);
            for &p in &cfg.preds[x] {
                let term = ssa.block(cfg.blocks[p]).last_op().expect("checked");
                let slots: Vec<usize> = ssa.op(term).successors().iter().enumerate().filter(|&(_, &s)| s == xb).map(|(i, _)| i).collect();
                let h = self.branches.get(ctx.sym_str(ssa.op(term).data().name())).expect("checked");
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

    /// 在 region `r` 里剥一个循环的第一圈（见模块说明）；剥了返回真
    fn peel_one(&self, ssa: &mut StaticSingleAssignment<'_>, r: RegionId) -> bool {
        let Some(cfg) = Cfg::new(ssa, r) else { return false };
        // 里层在前：循环体里有前面某个循环的头时不是最里层
        let mut heads = IdSet::default();
        loops(&cfg).iter().any(|l| {
            let innermost = l.body.iter().all(|&b| !heads.contains(&cfg.blocks[b]));
            heads.insert(cfg.blocks[l.header]);
            innermost && self.try_peel(ssa, r, &cfg, l)
        })
    }

    fn try_peel(&self, ssa: &mut StaticSingleAssignment<'_>, r: RegionId, cfg: &Cfg, l: &Loop) -> bool {
        let [latch] = l.latches[..] else { return false };
        let (hb, lb) = (cfg.blocks[l.header], cfg.blocks[latch]);
        let args = ssa.block(hb).args().to_vec();
        let Some((_, _, next)) = edge_operands(ssa, &self.branches, lb, hb).filter(|e| e.2.len() == args.len()) else { return false };
        let in_loop = |ssa: &StaticSingleAssignment<'_>, o: OpId| ssa.op(o).parent_block().and_then(|b| cfg.index(b)).is_some_and(|b| l.contains(b));
        let entries: Vec<Use> = ssa.block(hb).preds().iter().copied().filter(|u| !in_loop(ssa, u.op)).collect();
        // 第 j 个参数：回边传常量，有入口传的不是它，循环里又拿它与常量比（或直接当分支条件）
        let decides = |j: usize| {
            let Some(k) = ssa.const_u64(next[j]) else { return false };
            let differs = entries.iter().any(|u| self.branches.operands(ssa, u.op, u.index as usize).is_some_and(|ops| ops.get(j).is_some_and(|&v| ssa.const_u64(v) != Some(k))));
            differs
                && ssa.value(args[j]).uses().iter().any(|u| {
                    let o = ssa.op(u.op);
                    in_loop(ssa, u.op) && (o.get::<llvm::ICmpOp>().is_some_and(|c| ssa.const_u64(c.rhs).is_some()) || (u.index == 0 && (o.is::<llvm::CondBrOp>() || o.is::<llvm::SwitchOp>())))
                })
        };
        if !(0..args.len()).any(decides) || copy_size(ssa, cfg, l).is_none_or(|n| n > PEEL_MAX_OPS) || !self.route_live_outs(ssa, r, cfg, l) {
            return false;
        }
        let order: Vec<BlockId> = cfg.dom_order(&l.body).into_iter().map(|b| cfg.blocks[b]).collect();
        let map = copy_blocks(ssa, r, &order);
        // 第一圈那份的别名域标记去掉：两份是不同的圈，noalias 参数各是各的，留着同一个编号会互相当成不重叠
        for &b in &order {
            for o in ssa.block(map.block(b)).ops().collect::<Vec<_>>() {
                super::drop_props(ssa, o, &["alias_scopes", "noalias_scopes"]);
            }
        }
        // 入口进第一圈，它的回边进循环
        let peeled = map.block(hb);
        let back = ssa.block(map.block(lb)).last_op().expect("a latch ends in a branch");
        for i in 0..ssa.op(back).successors().len() {
            if ssa.op(back).successors()[i] == peeled {
                ssa.op_mut(back).set_successor(i, hb);
            }
        }
        for u in entries {
            ssa.op_mut(u.op).set_successor(u.index as usize, peeled);
        }
        // 从第二圈起不变的参数换成那个常量
        for (&a, &v) in args.iter().zip(&next) {
            if let Some(d) = ssa.value(v).defining_op().filter(|&d| ssa.const_u64(v).is_some() && ssa.op(d).operands().is_empty()) {
                let c = ssa.op_mut(d).clone_op(&mut Mapping::new());
                ssa.op_mut(c).insert(mlircontext::At::Start(hb));
                let c = ssa.op(c).results()[0];
                ssa.value_mut(a).replace_all_uses(c);
            }
        }
        true
    }

    /// 复制循环体：共 `iters` 份（原来的算第 0 份）
    #[allow(clippy::too_many_arguments)]
    fn expand(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, r: RegionId, cfg: &Cfg, l: &Loop, hb: BlockId, lb: BlockId, iters: u64) {
        let order: Vec<BlockId> = cfg.dom_order(&l.body).into_iter().map(|b| cfg.blocks[b]).collect();
        let mut heads: Vec<BlockId> = alloc::vec![hb];
        let mut latches: Vec<BlockId> = alloc::vec![lb];
        for _ in 1..iters {
            let map = copy_blocks(ssa, r, &order);
            heads.push(map.block(hb));
            latches.push(map.block(lb));
        }
        // 最后一份的回边接走不到的块（参数同头）
        let dead = ssa.region_mut(r).add_block();
        for v in ssa.block(hb).args().to_vec() {
            let ty = ssa.value(v).ty();
            ssa.block_mut(dead).add_arg(ty, None);
        }
        Build::new(ssa, cx.dialects()).op(&llvm::UnreachableOp::default(), mlircontext::At::End(dead));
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
        // 每份的头现在只有一个前驱（第一份是进循环的块，之后是上一份的回边块）：头的块参数换成那条边传进来的值。
        // 进循环的块以 switch 等结尾时 simplify-cfg 不换，第一份的计数判断（i = 0 < 3）就留到了最后（deflate find_match 的
        // `for _ in 0..3`）
        {
            let entering = l.entering(cfg).map(|e| cfg.blocks[e]);
            for (k, &h) in heads.iter().enumerate() {
                let from = if k == 0 { entering } else { latches.get(k - 1).copied() };
                let Some(from) = from else { continue };
                let Some((_, _, ins)) = edge_operands(ssa, &self.branches, from, h) else { continue };
                for (a, v) in ssa.block(h).args().to_vec().into_iter().zip(ins) {
                    if a != v {
                        ssa.value_mut(a).replace_all_uses(v);
                    }
                }
            }
        }
    }
}

/// 只当栈上数组下标的循环完全展开时，大小上限是试展开上限（`trial-threshold`）的几倍
const STACK_FACTOR: usize = 4;

/// 按运行时次数展开时主循环每圈做几圈原循环
const RUNTIME_FACTOR: usize = 4;
/// 按运行时次数展开的循环（头 + 循环体）至多这么多 op
const RUNTIME_MAX_OPS: usize = 40;

/// 剥第一圈的循环至多这么多 op（同 LLVM：剥一圈后两份合计不超过 UP.Threshold = 150）
const PEEL_MAX_OPS: usize = 75;

/// 循环里的 op 数；有不能复制的 op 时为 `None`
fn copy_size(ssa: &StaticSingleAssignment<'_>, cfg: &Cfg, l: &Loop) -> Option<usize> {
    let mut size = 0usize;
    for &b in &l.body {
        for o in ssa.block(cfg.blocks[b]).ops() {
            for x in ssa.op(o).preorder() {
                size += 1;
                if ssa.op(x).get::<llvm::CallOp>().is_some_and(|c| c.noduplicate || c.convergent) {
                    return None;
                }
                // 展开出口在循环外的 invoke 不复制（SPEC 12.22，同 loop-unswitch 31b9e9f53）：各圈的 invoke 共用同一个
                // 落地块，aarch64 选指令的落地块直接取那一条 invoke 的 x0 / x1。plotters 的 draw_mesh（criterion）
                if let Some(inv) = ssa.op(x).get::<llvm::InvokeOp>()
                    && cfg.index(inv.unwind_dest).is_none_or(|i| !l.contains(i))
                {
                    return None;
                }
            }
        }
    }
    Some(size)
}

/// 复制一份 `order` 里的块（按支配次序：用到的值先进映射）
fn copy_blocks(ssa: &mut StaticSingleAssignment<'_>, r: RegionId, order: &[BlockId]) -> Mapping {
    let mut map = Mapping::new();
    for &b in order {
        let nb = ssa.region_mut(r).add_block();
        map.map_block(b, nb);
        for v in ssa.block(b).args().to_vec() {
            let ty = ssa.value(v).ty();
            let nv = ssa.block_mut(nb).add_arg(ty, None);
            map.map_value(v, nv);
        }
    }
    for &b in order {
        let nb = map.block(b);
        for o in ssa.block(b).ops().collect::<Vec<_>>() {
            let c = ssa.op_mut(o).clone_op(&mut map);
            ssa.op_mut(c).insert(mlircontext::At::End(nb));
        }
    }
    map
}

/// 回边的 `loop_annotation` 不让按运行时次数展开（`disable` / `runtimeDisable`）
fn runtime_disabled(a: &Option<llvm::LoopAnnotation>) -> bool {
    let Some(a) = a else { return false };
    let unroll = a.unroll.as_ref().is_some_and(|u| u.disable == Some(true) || u.runtimeDisable == Some(true));
    // 别的循环变换写了 `disable` 的，也当作不要动这个循环
    let others = [
        a.vectorize.as_ref().and_then(|x| x.disable),
        a.unrollAndJam.as_ref().and_then(|x| x.disable),
        a.licm.as_ref().and_then(|x| x.disable),
        a.distribute.as_ref().and_then(|x| x.disable),
        a.pipeline.as_ref().and_then(|x| x.disable),
    ];
    unroll || others.contains(&Some(true))
}

impl<E: Executor + Sync> LoopUnroll<E> {
    /// 在 region `r` 里按运行时次数展开一个循环；展开了返回真
    fn runtime_one(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, r: RegionId, done: &mut IdSet<BlockId>) -> bool {
        let Some(cfg) = Cfg::new(ssa, r) else { return false };
        for l in loops(&cfg) {
            let hb = cfg.blocks[l.header];
            if done.contains(&hb) {
                continue;
            }
            if self.try_runtime(cx, ssa, r, &cfg, &l) {
                done.insert(hb);
                return true;
            }
        }
        false
    }

    /// 见模块说明"按运行时次数展开"
    fn try_runtime(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, r: RegionId, cfg: &Cfg, l: &Loop) -> bool {
        let ctx = cx.ctx();
        use mlircontext::At;
        if l.body.len() != 2 {
            return false;
        }
        let [latch] = l.latches[..] else { return false };
        if latch == l.header {
            return false;
        }
        let Some(entering) = l.entering(cfg) else { return false };
        let (hb, lb, pb) = (cfg.blocks[l.header], cfg.blocks[latch], cfg.blocks[entering]);
        // 入口：`llvm.br ^头(init)`；回边：`llvm.br ^头(next)`；头：`llvm.cond_br c, ^体, ^出口`（去体那边不带参数）
        let Some(pt) = ssa.block(pb).last_op() else { return false };
        let Some(pbr) = ssa.op(pt).get::<llvm::BrOp>().filter(|b| b.dest == hb) else { return false };
        let Some(lt) = ssa.block(lb).last_op() else { return false };
        let Some(lbr) = ssa.op(lt).get::<llvm::BrOp>().filter(|b| b.dest == hb) else { return false };
        let Some(ht) = ssa.block(hb).last_op() else { return false };
        let Some(hc) = ssa.op(ht).get::<llvm::CondBrOp>() else { return false };
        if runtime_disabled(&lbr.loop_annotation) || runtime_disabled(&hc.loop_annotation) {
            return false;
        }
        let in_loop = |b: BlockId| b == hb || b == lb;
        let body_on_true = if hc.true_dest == lb && hc.true_dest_operands.is_empty() && !in_loop(hc.false_dest) {
            true
        } else if hc.false_dest == lb && hc.false_dest_operands.is_empty() && !in_loop(hc.true_dest) {
            false
        } else {
            return false;
        };
        let args = ssa.block(hb).args().to_vec();
        let (init, next) = (pbr.dest_operands.clone(), lbr.dest_operands.clone());
        if init.len() != args.len() || next.len() != args.len() {
            return false;
        }
        // 继续的条件是 iv <u n：头里的 icmp
        let Some(cmp) = ssa.value(hc.condition).defining::<llvm::ICmpOp>() else { return false };
        if ssa.value(hc.condition).defining_op().and_then(|d| ssa.op(d).parent_block()) != Some(hb) {
            return false;
        }
        use llvm::ICmpPredicate as P;
        let (iv, n) = match (cmp.predicate, body_on_true) {
            (P::Ult, true) | (P::Uge, false) => (cmp.lhs, cmp.rhs),
            (P::Ugt, true) | (P::Ule, false) => (cmp.rhs, cmp.lhs),
            _ => return false,
        };
        let Some(k) = args.iter().position(|&a| a == iv) else { return false };
        // 循环外定义的值（不在头、循环体里）
        let outside = |v: ValueId| match ssa.value(v).def() {
            mlircontext::Def::Arg(b, _) => !in_loop(b),
            mlircontext::Def::Result(o, _) => ssa.op(o).parent_block().is_some_and(|b| !in_loop(b)),
            _ => false,
        };
        if !outside(n) {
            return false;
        }
        // 回边上 iv 的下一个值是 iv + st，st 循环不变
        let Some(add) = ssa.value(next[k]).defining::<llvm::AddOp>() else { return false };
        let st = if add.lhs == iv { add.rhs } else if add.rhs == iv { add.lhs } else { return false };
        if !outside(st) {
            return false;
        }
        let ty = ssa.value(iv).ty().clone();
        let Some(w) = ctx.scalar_int_width(ty) else { return false };
        // 大小、没有调用
        let mut size = 0usize;
        for b in [hb, lb] {
            for o in ssa.block(b).ops() {
                for x in ssa.op(o).preorder() {
                    size += 1;
                    if ssa.op(x).is::<llvm::CallOp>() || ssa.op(x).is::<llvm::InvokeOp>() {
                        return false;
                    }
                }
            }
        }
        if size > RUNTIME_MAX_OPS {
            return false;
        }
        let dialects = cx.dialects();
        let k_of = |b: &mut Build<'_, '_>, v: u64, at: At| {
            b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(v as i128, Some(ty.clone()))), res: ty, ..Default::default() }, at)
        };
        let factor = RUNTIME_FACTOR as u64;
        // 入口处：m = (FACTOR-1)·st，溢出时取全 1（主循环不进）
        let at = At::Before(pt);
        let mut b = Build::new(ssa, dialects);
        let m = match b.ssa.const_u64(st) {
            Some(s) => {
                let Some(m) = s.checked_mul(factor - 1).filter(|&m| m <= ApInt::low_bits(u64::MAX, w)) else { return false };
                k_of(&mut b, m, at)
            }
            None => {
                let lim = k_of(&mut b, ApInt::low_bits(u64::MAX, w) / (factor - 1), at);
                let h_res = mlircontext::Ty::I1;
                let ovf = b.value(&llvm::ICmpOp { lhs: st, rhs: lim, predicate: P::Ugt, res: h_res, ..Default::default() }, at);
                let f1 = k_of(&mut b, factor - 1, at);
                let h_res = ty;
                let mul = b.value(&llvm::MulOp { lhs: st, rhs: f1, res: h_res, ..Default::default() }, at);
                let ones = k_of(&mut b, ApInt::low_bits(u64::MAX, w), at);
                b.value(&llvm::SelectOp { condition: ovf, true_value: ones, false_value: mul, res: ty, ..Default::default() }, at)
            }
        };
        let ssa = b.ssa;
        // 主循环的头与体
        let mh = ssa.region_mut(r).add_block();
        let margs: Vec<ValueId> = args.iter().map(|&a| {
            let t = ssa.value(a).ty();
            ssa.block_mut(mh).add_arg(t, None)
        }).collect();
        let mb = ssa.region_mut(r).add_block();
        // 入口改进主循环头（参数照旧）
        ssa.op_mut(pt).set_successor(0, mh);
        let mut b = Build::new(ssa, dialects);
        let end = At::End(mh);
        let h_res = mlircontext::Ty::I1;
        let c1 = b.value(&llvm::ICmpOp { lhs: margs[k], rhs: n, predicate: P::Ult, res: h_res, ..Default::default() }, end);
        let h_res = ty;
        let left = b.value(&llvm::SubOp { lhs: n, rhs: margs[k], res: h_res, ..Default::default() }, end);
        let h_res = mlircontext::Ty::I1;
        let c2 = b.value(&llvm::ICmpOp { lhs: left, rhs: m, predicate: P::Ugt, res: h_res, ..Default::default() }, end);
        let h_res = mlircontext::Ty::I1;
        let ok = b.value(&llvm::AndOp { lhs: c1, rhs: c2, res: h_res, ..Default::default() }, end);
        b.op(&llvm::CondBrOp { condition: ok, true_dest: mb, true_dest_operands: Vec::new(), false_dest: hb, false_dest_operands: margs.clone(), ..Default::default() }, end);
        let ssa = b.ssa;
        // 主循环体：头与循环体（不含终结符）复制 FACTOR 份首尾相接
        let mut cur = margs;
        for _ in 0..RUNTIME_FACTOR {
            let mut map = Mapping::new();
            for (&a, &v) in args.iter().zip(&cur) {
                map.map_value(a, v);
            }
            for blk in [hb, lb] {
                let ops: Vec<OpId> = ssa.block(blk).ops().collect();
                for o in ops {
                    if ssa.block(blk).last_op() == Some(o) {
                        continue;
                    }
                    let c = ssa.op_mut(o).clone_op(&mut map);
                    ssa.op_mut(c).insert(At::End(mb));
                }
            }
            cur = next.iter().map(|&v| map.value(v)).collect();
        }
        Build::new(ssa, dialects).op(&llvm::BrOp { dest: mh, dest_operands: cur, ..Default::default() }, At::End(mb));
        true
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
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(LoopUnroll::new()).add(InstCombine::new()).run((&crate::test_exec(), PassCx::new(&ctx, &ds)), &mut ssa).unwrap();
        ds.print((&crate::test_exec(), &ctx), &ssa, false)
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

    /// 二分查找的 size = size - size / 2（不是仿射的归纳变量）：初值 1024 常量，逐圈算出 10 圈后 size ≤ 1，整个展开
    #[test]
    fn halving_trip_simulated() {
        let src = r#"llvm.func @g(i64) -> i64
llvm.func @f(%b0: i64) -> i64 {
  %c1024 = llvm.mlir.constant(1024 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.br ^bb1(%b0, %c1024 : i64, i64)
^bb1(%b: i64, %n: i64):
  %h = llvm.lshr %n, %c1 : i64
  %m = llvm.add %b, %h : i64
  %b2 = llvm.call @g(%m) : (i64) -> i64
  %n2 = llvm.sub %n, %h : i64
  %more = llvm.icmp "ugt" %n2, %c1 : i64
  llvm.cond_br %more, ^bb1(%b2, %n2 : i64, i64), ^bb2
^bb2:
  llvm.return %b2 : i64
}
"#;
        let got = run(src);
        assert_eq!(got.matches("llvm.call @g").count(), 10, "整个展开成 10 份：{got}");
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

    /// 按运行时次数展开（stride_load 的内层）：步长是循环不变的运行时值，主循环每圈做 4 圈原循环，原循环做余下的圈
    #[test]
    fn runtime_unroll_stride() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %n: i64, %st: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  llvm.br ^bb1(%c0, %c0 : i64, i64)
^bb1(%i: i64, %s: i64):
  %more = llvm.icmp "ult" %i, %n : i64
  llvm.cond_br %more, ^bb2, ^bb3
^bb2:
  %q = llvm.getelementptr %p[%i] : (!llvm.ptr, i64) -> !llvm.ptr, i8
  %b = llvm.load %q : !llvm.ptr -> i8
  %z = llvm.zext %b : i8 to i64
  %s1 = llvm.add %s, %z : i64
  %i1 = llvm.add %i, %st : i64
  llvm.br ^bb1(%i1, %s1 : i64, i64)
^bb3:
  llvm.return %s : i64
}
"#;
        let got = run(src);
        // 主循环 4 份 + 余数循环 1 份
        assert_eq!(got.matches("llvm.load").count(), 5, "{got}");
        assert!(got.contains("llvm.icmp \"ugt\""), "主循环头判剩余是否够 4 圈：{got}");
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

    /// `serialize_seq` 的样子：状态第一圈是 1（不写逗号），之后都是 2——剥出第一圈，循环里不再判断状态；剥出来的那份不带
    /// 别名域标记（两圈的 noalias 参数各是各的）。状态第二圈起仍会变（传 `st + 1`）、或循环里不拿它判断时不剥
    #[test]
    fn peel_first_iteration() {
        let f = |next: &str, cond: &str| {
            format!(
                r#"#dom = #llvm.alias_scope_domain<id = distinct[0]<>>
#sc = #llvm.alias_scope<id = distinct[1]<>, domain = #dom>
llvm.func @comma()
llvm.func @item(!llvm.ptr) -> i1
llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr) {{
  %one = llvm.mlir.constant(1 : i8) : i8
  %two = llvm.mlir.constant(2 : i8) : i8
  llvm.br ^bb1(%p, %one : !llvm.ptr, i8)
^bb1(%q: !llvm.ptr, %st: i8):
  %end = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %end, ^bb5, ^bb2
^bb2:
  %nx = llvm.getelementptr inbounds %q[32] : (!llvm.ptr) -> !llvm.ptr, i8
  %st1 = llvm.add %st, %one : i8
  %first = llvm.icmp "eq" {cond}, %one : i8
  llvm.cond_br %first, ^bb4, ^bb3
^bb3:
  llvm.call @comma() : () -> ()
  llvm.br ^bb4
^bb4:
  %v = llvm.load %q {{alias_scopes = [#sc]}} : !llvm.ptr -> i8
  llvm.store %v, %e {{noalias_scopes = [#sc]}} : i8, !llvm.ptr
  %ok = llvm.call @item(%q) : (!llvm.ptr) -> i1
  llvm.cond_br %ok, ^bb1(%nx, {next} : !llvm.ptr, i8), ^bb5
^bb5:
  llvm.return
}}
"#
            )
        };
        let calls = |got: &str| got.matches("llvm.call @item").count();
        let got = run(&f("%two", "%st"));
        assert_eq!(calls(&got), 2, "{got}");
        assert_eq!(got.matches("llvm.call @comma").count(), 1, "第一圈不写逗号：{got}");
        assert!(!got.contains(": i8\n    llvm.cond_br"), "循环里不再判断状态：{got}");
        assert_eq!((got.matches("noalias_scopes = ").count(), got.matches("llvm.store").count()), (1, 2), "只有循环那份带标记：{got}");
        assert_eq!(calls(&run(&f("%st1", "%st"))), 1);
        assert_eq!(calls(&run(&f("%two", "%v0").replace("%nx = ", "%v0 = llvm.load %q : !llvm.ptr -> i8\n  %nx = "))), 1);
    }

}
