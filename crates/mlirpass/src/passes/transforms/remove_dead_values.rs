//! `RemoveDeadValues`：按活性分析删掉没用的值（MLIR 的 `-remove-dead-values`，`Transforms/RemoveDeadValues.cpp` +
//! `Analysis/DataFlow/LivenessAnalysis.cpp`）。
//!
//! 活性（同上游 `LivenessAnalysis`，只看可达的块；可达性用 `sccp` 的求解，即上游的 `DeadCodeAnalysis` + 常量传播）：
//! 一个值是活的，当它
//! - 是有副作用的 op（不会被当作死代码删掉的 op，含终结符）的操作数；
//! - 是公开函数返回的值；或调用点都已知的函数返回、且某个活的调用点上对应结果是活的；
//! - 是某个结果活着的 op 的操作数（每个操作数都参与算每个结果）；
//! - 经 region 分支（`scf.if` / `for` / `while` …）、跳转（`cf.br` …）、调用（`func.call`）转给了活的后继输入、块参数、
//!   被调函数参数；不转发的操作数（条件、循环上下界）在所属 op 有副作用或有活结果时是活的；
//!   region 入口块里不是后继输入的参数（归纳变量）同样看所属 op。
//!
//! 删除（同上游，先分析、后统一改）：
//! - 调用点都已知的函数：删掉不活的参数（连同各调用点的实参），以及在所有调用点上都不活的返回值（连同 `return` 的操作数、
//!   调用点的结果）；
//! - region 分支 op：没有副作用、结果都不活的整个删掉；否则只转给不活的后继输入（或本身不活）的操作数换成 `ub.poison`；
//! - 跳转：不转发的操作数不活时删掉整个跳转（换成 `ub.unreachable`）；否则删掉不活的块参数与对应的转发操作数；
//! - 其它 op：有不活的操作数、或没有副作用且结果都不活的，删掉。
//!
//! 删 op 时还在用的结果先换成 `ub.poison`。选项 `canonicalize`（缺省开）：之后对各 region 分支 op 跑规范化规则（上游
//! `applyOpPatternsGreedily`，只处理这些 op 与规则新建 / 挪进来的 op）。最后删掉本 pass 建的、没人用的 `ub.poison`。

use alloc::borrow::Cow;
use alloc::vec::Vec;

use mlircontext::{Attribute, IntoStatic, BlockId, Context, IdMap, IdSet, OpId, Traits, Type, ValueId};
use mlirformat::dialects::{func, ub};
use mlirformat::{Dialects, Exec, SsaCfg};

use super::sccp::Reach;
use super::Sccp;
use crate::alias::MemEffects;
use crate::{Behaviors, BranchCx, Change, FoldOutcome, Folded, Pass, PassCx, PassError, Rewriter, RuleTable};

/// 按活性分析删掉没用的值
pub struct RemoveDeadValues {
    canonicalize: bool,
    behaviors: Behaviors,
    sccp: Sccp,
    rules: RuleTable,
}

impl Default for RemoveDeadValues {
    fn default() -> Self {
        Self { canonicalize: true, behaviors: Behaviors::upstream(), sccp: Sccp::new(), rules: RuleTable::upstream() }
    }
}

impl RemoveDeadValues {
    pub fn new() -> Self {
        Self::default()
    }

    /// `canonicalize`：删完后对 region 分支 op 跑它们的规范化规则
    pub fn canonicalize(mut self, on: bool) -> Self {
        self.canonicalize = on;
        self
    }
}

impl Pass for RemoveDeadValues {
    fn name(&self) -> &str {
        "remove-dead-values"
    }

    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, root: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let reach = self.sccp.reach(ctx, ssa, root);
        let list = {
            let mut l = Liveness { ctx, dialects: cx.dialects(), b: &self.behaviors, ssa, reach: &reach, live: IdSet::default() };
            l.solve(root);
            let mut c = Collect { l: &l, dead: IdSet::default(), list: Cleanup::default() };
            let mut order = Vec::new();
            postorder(ssa, root, &mut order);
            for o in order {
                c.process(o);
            }
            c.list
        };
        let poisons = list.apply(ctx, cx.dialects(), &self.behaviors, ssa);
        if self.canonicalize {
            self.canonicalize_region_ops(ctx, cx.dialects(), ssa, root);
        }
        // 没人用的 ub.poison（含规范化之后才没人用的）
        for p in poisons {
            if ssa.op(p).exists() && !ssa.value(ssa.op(p).result(0)).has_uses() {
                ssa.op_mut(p).erase();
            }
        }
        Ok(())
    }
}

/// `o` 之下的 op 按后序（同上游 `walk` 的缺省次序）
fn postorder(ssa: &SsaCfg<'_>, o: OpId, out: &mut Vec<OpId>) {
    for &r in ssa.op(o).regions() {
        for &b in ssa.region(r).blocks() {
            for c in ssa.block(b).ops() {
                postorder(ssa, c, out);
                out.push(c);
            }
        }
    }
}

/// 活性分析
struct Liveness<'s, 'a> {
    ctx: &'s Context,
    dialects: &'s Dialects,
    b: &'s Behaviors,
    ssa: &'s SsaCfg<'a>,
    reach: &'s Reach,
    live: IdSet<ValueId>,
}

impl<'s, 'a> Liveness<'s, 'a> {
    fn is_live(&self, v: ValueId) -> bool {
        self.live.contains(&v)
    }

    fn mark(&mut self, v: ValueId) -> bool {
        self.live.insert(v)
    }

    fn any_live(&self, vs: &[ValueId]) -> bool {
        vs.iter().any(|&v| self.is_live(v))
    }

    /// op 不会被当作死代码删掉（有副作用，或是终结符）
    fn effectful(&self, op: OpId) -> bool {
        !self.dialects.would_be_trivially_dead(self.ctx, self.ssa, op)
    }

    fn in_live_block(&self, op: OpId) -> bool {
        self.ssa.op(op).parent_block().is_some_and(|b| self.reach.live.contains(&b))
    }

    fn cx(&self) -> BranchCx<'_, 'a> {
        BranchCx::new(self.ssa, &|_| None::<Cow<'_, Attribute<'a>>>, false)
    }

    /// 不动点：活块里的 op 反复从后往前看，直到没有值再变活
    fn solve(&mut self, root: OpId) {
        let ops: Vec<OpId> = self.ssa.op(root).preorder().skip(1).filter(|&o| self.in_live_block(o)).collect();
        loop {
            let mut changed = false;
            for &o in ops.iter().rev() {
                changed |= self.visit(o);
            }
            if !changed {
                break;
            }
        }
    }

    fn mark_all(&mut self, vs: &[ValueId]) -> bool {
        let mut changed = false;
        for &v in vs {
            changed |= self.mark(v);
        }
        changed
    }

    /// 带后继的终结符：转发的操作数随块参数；不转发的是活的
    fn visit_branch(&mut self, o: OpId) -> bool {
        let ssa = self.ssa;
        let operands = ssa.op(o).operands().to_vec();
        if !self.b.branch().is_branch(ssa, o) {
            return self.mark_all(&operands);
        }
        let mut changed = false;
        let mut forwarded = 0;
        for (i, &dest) in ssa.op(o).successors().iter().enumerate() {
            let Some(vs) = self.b.branch().operands(ssa, o, i) else { return self.mark_all(&operands) };
            forwarded += vs.len();
            for (&a, &v) in ssa.block(dest).args().iter().zip(&vs) {
                if self.is_live(a) {
                    changed |= self.mark(v);
                }
            }
        }
        // 不转发的操作数在前面（条件、开关值）
        let fixed = operands.len().saturating_sub(forwarded);
        changed | self.mark_all(&operands[..fixed])
    }

    fn visit(&mut self, o: OpId) -> bool {
        let ssa = self.ssa;
        if !ssa.op(o).successors().is_empty() {
            return self.visit_branch(o);
        }
        let operands = ssa.op(o).operands().to_vec();
        // region 分支的终结符：转发的操作数在所属 op 处处理；不转发的看所属 op
        if let Some(parent) = ssa.op(o).parent_op()
            && self.b.region().is_terminator(ssa, o)
            && let Some(map) = self.b.region().operand_inputs(&self.cx(), parent)
        {
            let parent_needed = self.effectful(parent) || self.any_live(ssa.op(parent).results());
            let mut changed = false;
            for (k, &v) in operands.iter().enumerate() {
                if parent_needed && !map.iter().any(|((owner, i), _)| *owner == o && *i == k) {
                    changed |= self.mark(v);
                }
            }
            return changed;
        }
        // 函数的 return：调用点都已知时随各活调用点的结果，否则都是活的
        if ssa.op(o).is::<func::Return>()
            && let Some(f) = ssa.op(o).parent_op()
            && ssa.op(f).is::<func::FuncOp>()
        {
            if !self.reach.known.contains(&f) {
                return self.mark_all(&operands);
            }
            let mut changed = false;
            let callers: Vec<OpId> = self.reach.calls.iter().filter(|(c, callee)| **callee == f && self.in_live_block(**c)).map(|(c, _)| *c).collect();
            for c in callers {
                for (k, &r) in ssa.op(c).results().iter().enumerate() {
                    if self.is_live(r)
                        && let Some(&v) = operands.get(k)
                    {
                        changed |= self.mark(v);
                    }
                }
            }
            return changed;
        }
        if self.ctx.has_trait(ssa.op(o).data(), Traits::IS_TERMINATOR) {
            return self.mark_all(&operands);
        }
        // region 分支 op
        if let Some(map) = self.b.region().operand_inputs(&self.cx(), o) {
            let needed = self.effectful(o) || self.any_live(ssa.op(o).results());
            let mut changed = false;
            let mut inputs: IdSet<ValueId> = IdSet::default();
            for ((owner, k), to) in &map {
                inputs.extend(to.iter().copied());
                if self.any_live(to)
                    && let Some(&v) = ssa.op(*owner).operands().get(*k)
                {
                    changed |= self.mark(v);
                }
            }
            for (k, &v) in operands.iter().enumerate() {
                if needed && !map.iter().any(|((owner, i), _)| *owner == o && *i == k) {
                    changed |= self.mark(v);
                }
            }
            // 入口块里不是后继输入的参数（归纳变量）
            if needed {
                for &r in ssa.op(o).regions() {
                    if let Some(&entry) = ssa.region(r).blocks().first() {
                        for &a in ssa.block(entry).args() {
                            if !inputs.contains(&a) {
                                changed |= self.mark(a);
                            }
                        }
                    }
                }
            }
            return changed;
        }
        // 调用：实参随被调函数的入口块参数
        if ssa.op(o).is::<func::Call>() {
            let Some(&f) = self.reach.calls.get(&o) else { return self.mark_all(&operands) };
            let Some(&entry) = ssa.op(f).regions().first().and_then(|&r| ssa.region(r).blocks().first()) else { return self.mark_all(&operands) };
            let args = ssa.block(entry).args().to_vec();
            let mut changed = false;
            for (&a, &v) in args.iter().zip(&operands) {
                if self.is_live(a) {
                    changed |= self.mark(v);
                }
            }
            return changed;
        }
        if self.effectful(o) || self.any_live(ssa.op(o).results()) {
            return self.mark_all(&operands);
        }
        false
    }
}

/// 要改的东西（上游 `RDVFinalCleanupList`）
#[derive(Default)]
struct Cleanup {
    /// 整个删掉的 op
    ops: Vec<OpId>,
    /// 删参数 / 返回值的函数：（函数, 不活的参数, 不活的返回值）
    funcs: Vec<(OpId, Vec<bool>, Vec<bool>)>,
    /// 删掉的操作数（`return`）
    operands: Vec<(OpId, Vec<bool>)>,
    /// 调用点：（调用, 被调函数）
    calls: Vec<(OpId, OpId)>,
    /// 换成 `ub.poison` 的操作数
    poison: Vec<(OpId, Vec<bool>)>,
    /// 删掉的结果（调用点）
    results: Vec<(OpId, Vec<bool>)>,
    /// 删掉的块参数
    blocks: Vec<(BlockId, Vec<bool>)>,
    /// 删掉的转发操作数：（跳转, 第几个后继, 掩码）
    successors: Vec<(OpId, usize, Vec<bool>)>,
}

/// 分析完逐个 op 决定改什么（上游 `process*`）
struct Collect<'l, 's, 'a> {
    l: &'l Liveness<'s, 'a>,
    /// 已定要删的值
    dead: IdSet<ValueId>,
    list: Cleanup,
}

impl Collect<'_, '_, '_> {
    fn live(&self, v: ValueId) -> bool {
        !self.dead.contains(&v) && self.l.is_live(v)
    }

    fn any_live(&self, vs: &[ValueId]) -> bool {
        vs.iter().any(|&v| self.live(v))
    }

    fn process(&mut self, o: OpId) {
        let (l, ssa) = (self.l, self.l.ssa);
        if ssa.op(o).is::<func::FuncOp>() {
            return self.func(o);
        }
        if let Some(map) = l.b.region().operand_inputs(&l.cx(), o) {
            if l.dialects.is_free(l.ctx, ssa, o) && !self.any_live(ssa.op(o).results()) {
                self.list.ops.push(o);
                return;
            }
            let mut per_op: Vec<(OpId, Vec<bool>)> = Vec::new();
            for ((owner, k), inputs) in &map {
                let Some(&v) = ssa.op(*owner).operands().get(*k) else { continue };
                if !self.live(v) || !self.any_live(inputs) {
                    let n = ssa.op(*owner).operands().len();
                    let i = match per_op.iter().position(|(x, _)| x == owner) {
                        Some(i) => i,
                        None => {
                            per_op.push((*owner, alloc::vec![false; n]));
                            per_op.len() - 1
                        }
                    };
                    per_op[i].1[*k] = true;
                }
            }
            self.list.poison.extend(per_op);
            return;
        }
        if !ssa.op(o).successors().is_empty() && l.b.branch().is_branch(ssa, o) {
            return self.branch(o);
        }
        if l.ctx.has_trait(ssa.op(o).data(), Traits::IS_TERMINATOR) || ssa.op(o).is::<func::Call>() {
            return;
        }
        let results = ssa.op(o).results().to_vec();
        let dead_operand = ssa.op(o).operands().iter().any(|&v| !self.live(v));
        if dead_operand || (l.dialects.is_free(l.ctx, ssa, o) && !self.any_live(&results)) {
            self.list.ops.push(o);
            self.dead.extend(results);
        }
    }

    /// 上游 `processFuncOp`
    fn func(&mut self, f: OpId) {
        let (l, ssa) = (self.l, self.l.ssa);
        if !l.reach.known.contains(&f) {
            return;
        }
        let Some(&entry) = ssa.op(f).regions().first().and_then(|&r| ssa.region(r).blocks().first()) else { return };
        let args = ssa.block(entry).args().to_vec();
        let dead_args: Vec<bool> = args.iter().map(|&a| !self.live(a)).collect();
        for (&a, &d) in args.iter().zip(&dead_args) {
            if d {
                self.dead.insert(a);
            }
        }
        let users: Vec<OpId> = l.reach.calls.iter().filter(|(_, callee)| **callee == f).map(|(c, _)| *c).collect();
        for &c in &users {
            self.list.calls.push((c, f));
        }
        let n = ssa.op(f).get::<func::FuncOp>().and_then(|x| if let Type::Function(t) = &x.function_type { Some(t.results.len()) } else { None }).unwrap_or(0);
        let mut dead_rets = alloc::vec![true; n];
        for &c in &users {
            for (k, &r) in ssa.op(c).results().iter().enumerate() {
                if k < n && self.live(r) {
                    dead_rets[k] = false;
                }
            }
        }
        for &r in ssa.op(f).regions() {
            for &b in ssa.region(r).blocks() {
                if let Some(t) = ssa.block(b).last_op()
                    && l.ctx.has_trait(ssa.op(t).data(), Traits::RETURN_LIKE)
                    && ssa.op(t).operands().len() == n
                {
                    self.list.operands.push((t, dead_rets.clone()));
                }
            }
        }
        self.list.funcs.push((f, dead_args, dead_rets.clone()));
        if n == 0 {
            return;
        }
        for &c in &users {
            self.list.results.push((c, dead_rets.clone()));
            for (k, &r) in ssa.op(c).results().iter().enumerate() {
                if dead_rets.get(k).copied().unwrap_or(false) {
                    self.dead.insert(r);
                }
            }
        }
    }

    /// 上游 `processBranchOp`
    fn branch(&mut self, o: OpId) {
        let (l, ssa) = (self.l, self.l.ssa);
        let operands = ssa.op(o).operands().to_vec();
        let succs = ssa.op(o).successors().to_vec();
        let mut forwarded: Vec<Vec<ValueId>> = Vec::new();
        for i in 0..succs.len() {
            let Some(vs) = l.b.branch().operands(ssa, o, i) else { return };
            forwarded.push(vs);
        }
        let fixed = operands.len().saturating_sub(forwarded.iter().map(Vec::len).sum());
        if operands[..fixed].iter().any(|&v| !self.live(v)) {
            self.list.ops.push(o);
            return;
        }
        for (i, (&dest, vs)) in succs.iter().zip(&forwarded).enumerate() {
            let mask: Vec<bool> = vs.iter().map(|&v| !self.live(v)).collect();
            for (&a, &d) in ssa.block(dest).args().iter().zip(&mask) {
                if d {
                    self.dead.insert(a);
                }
            }
            self.list.blocks.push((dest, mask.clone()));
            self.list.successors.push((o, i, mask));
        }
    }
}

fn indices(mask: &[bool]) -> Vec<usize> {
    mask.iter().enumerate().filter(|(_, d)| **d).map(|(i, _)| i).collect()
}

/// 去掉 `mask` 为真的项
fn keep<T: Clone>(xs: &[T], mask: &[bool]) -> Vec<T> {
    xs.iter().zip(mask.iter().chain(core::iter::repeat(&false))).filter(|(_, d)| !**d).map(|(x, _)| x.clone()).collect()
}

impl Cleanup {
    /// 上游 `cleanUpDeadVals`
    fn apply<'a>(self, ctx: &Context, dialects: &Dialects, b: &Behaviors, ssa: &mut SsaCfg<'a>) -> Vec<OpId> {
        let mut poisons: Vec<OpId> = Vec::new();
        // 还有使用的值换成新建的 `ub.poison`（放在 `before` 之前）
        let poison = |ssa: &mut SsaCfg<'a>, poisons: &mut Vec<OpId>, v: ValueId, before: OpId| {
            if !ssa.value(v).has_uses() {
                return;
            }
            let ty = ssa.value(v).ty().clone();
            let mut rw = Rewriter::new(ssa, ctx, dialects, b);
            let h_result = rw.ssa().interners().legacy_ty(&ty);
            let p = rw.create(&ub::PoisonOp { result: h_result, ..Default::default() }, before);
            let pv = rw.ssa().op(p).result(0);
            rw.replace_all_uses(v, pv);
            poisons.push(p);
        };
        let block_front = |ssa: &SsaCfg<'_>, blk: BlockId| ssa.block(blk).first_op();
        // 1. 换成 ub.poison 的操作数
        for (o, mask) in &self.poison {
            if !ssa.op(*o).exists() {
                continue;
            }
            for i in indices(mask) {
                let v = ssa.op(*o).operands()[i];
                let ty = ssa.value(v).ty().clone();
                let mut rw = Rewriter::new(ssa, ctx, dialects, b);
                let h_result = rw.ssa().interners().legacy_ty(&ty);
                let p = rw.create(&ub::PoisonOp { result: h_result, ..Default::default() }, *o);
                let pv = rw.ssa().op(p).result(0);
                rw.set_operand(*o, i, pv);
                poisons.push(p);
            }
        }
        // 2. 块参数（同一块经多条路径只删一次）
        for (blk, mask) in &self.blocks {
            if ssa.block(*blk).args().len() != mask.len() {
                continue;
            }
            for i in indices(mask).into_iter().rev() {
                let a = ssa.block(*blk).args()[i];
                if let Some(front) = block_front(ssa, *blk) {
                    poison(ssa, &mut poisons, a, front);
                }
                ssa.block_mut(*blk).erase_arg(i);
            }
        }
        // 3. 转发操作数
        for (o, i, mask) in &self.successors {
            let Some(vs) = b.branch().operands(ssa, *o, *i) else { continue };
            if vs.len() != mask.len() {
                continue;
            }
            b.branch().set_operands(ssa, *o, *i, keep(&vs, mask));
        }
        // 4. 函数的参数与返回值
        let mut erased_args: IdMap<OpId, Vec<bool>> = IdMap::default();
        for (f, dead_args, dead_rets) in &self.funcs {
            let Some(mut fo) = ssa.op(*f).get::<func::FuncOp>() else { continue };
            if let Some(&entry) = ssa.region(fo.body).blocks().first() {
                for i in indices(dead_args).into_iter().rev() {
                    let a = ssa.block(entry).args()[i];
                    if let Some(front) = block_front(ssa, entry) {
                        poison(ssa, &mut poisons, a, front);
                    }
                    ssa.block_mut(entry).erase_arg(i);
                }
            }
            if let Type::Function(t) = &mut fo.function_type {
                t.inputs = keep(&t.inputs, dead_args);
                t.results = keep(&t.results, dead_rets);
            }
            for (attrs, mask) in [(&mut fo.arg_attrs, dead_args), (&mut fo.res_attrs, dead_rets)] {
                if let Some(Attribute::Array(xs)) = attrs {
                    *xs = keep(xs, mask);
                }
            }
            let _ = ssa.op_mut(*f).update(&fo);
            if dead_args.iter().any(|&d| d) {
                erased_args.insert(*f, dead_args.clone());
            }
        }
        // 5. 操作数：调用点的实参、return 的操作数
        for (c, f) in &self.calls {
            if let Some(mask) = erased_args.get(f)
                && ssa.op(*c).exists()
            {
                let mut rw = Rewriter::new(ssa, ctx, dialects, b);
                rw.erase_operands(*c, &indices(mask));
            }
        }
        for (o, mask) in &self.operands {
            if ssa.op(*o).exists() && mask.iter().any(|&d| d) {
                let mut rw = Rewriter::new(ssa, ctx, dialects, b);
                rw.erase_operands(*o, &indices(mask));
            }
        }
        // 6. 调用点的结果
        for (c, mask) in &self.results {
            if !ssa.op(*c).exists() {
                continue;
            }
            for i in indices(mask) {
                let r = ssa.op(*c).results()[i];
                poison(ssa, &mut poisons, r, *c);
            }
            let mut rw = Rewriter::new(ssa, ctx, dialects, b);
            rw.erase_results(*c, &indices(mask));
        }
        // 7. 整个删掉的 op（终结符换成 ub.unreachable）
        for &o in &self.ops {
            if !ssa.op(o).exists() {
                continue;
            }
            let mut rw = Rewriter::new(ssa, ctx, dialects, b);
            if ctx.has_trait(rw.ssa().op(o).data(), Traits::IS_TERMINATOR) {
                rw.create(&ub::UnreachableOp::default(), o);
            }
            for r in ssa.op(o).results().to_vec() {
                poison(ssa, &mut poisons, r, o);
            }
            let mut rw = Rewriter::new(ssa, ctx, dialects, b);
            rw.erase(o);
        }
        poisons
    }
}

impl RemoveDeadValues {
    /// 常量不折叠（同规范化）
    fn ctx_constant(&self, ctx: &Context, ssa: &SsaCfg<'_>, o: OpId) -> bool {
        ctx.has_trait(ssa.op(o).data(), Traits::CONSTANT_LIKE)
    }

    /// 各 region 分支 op 跑规范化规则（上游 `applyOpPatternsGreedily`，`ExistingAndNewOps`）：工作表起初是这些 op，
    /// 规则新建 / 挪进来的 op 也进表；表里的 op 死了就删，能折成已有值的折掉，否则试以它为根的规则
    fn canonicalize_region_ops(&self, ctx: &Context, dialects: &Dialects, ssa: &mut SsaCfg<'_>, root: OpId) {
        let mut work: Vec<OpId> = ssa.op(root).preorder().skip(1).filter(|&o| self.behaviors.region().is_branch_op(ssa, o)).collect();
        work.reverse();
        let mut allowed: IdSet<OpId> = work.iter().copied().collect();
        let mut budget = 10 * (work.len() + 16);
        while let Some(o) = work.pop() {
            if !ssa.op(o).exists() || budget == 0 {
                continue;
            }
            budget -= 1;
            let folded = if dialects.trivially_dead(ctx, ssa, o) || self.ctx_constant(ctx, ssa, o) {
                None
            } else {
                match self.behaviors.fold().fold(ctx, ssa, o) {
                    FoldOutcome::InPlace => {
                        work.push(o);
                        continue;
                    }
                    FoldOutcome::Replace(rs) => rs.iter().map(|f| if let Folded::Value(v) = f { Some(*v) } else { None }).collect::<Option<Vec<ValueId>>>(),
                    FoldOutcome::None => None,
                }
            };
            let mut rw = Rewriter::new(ssa, ctx, dialects, &self.behaviors);
            if dialects.trivially_dead(ctx, rw.ssa(), o) {
                rw.erase(o);
            } else if let Some(vs) = folded {
                rw.replace(o, &vs);
            } else if !self.rules.apply(o, &mut rw) {
                continue;
            }
            for c in rw.into_log() {
                match c {
                    Change::Inserted(x) => {
                        allowed.insert(x);
                        work.push(x);
                    }
                    Change::Modified(x) if allowed.contains(&x) => work.push(x),
                    Change::Erased { revisit, .. } => work.extend(revisit.into_iter().filter(|x| allowed.contains(x))),
                    _ => {}
                }
            }
        }
    }
}
