//! `-buffer-deallocation-simplification` 的改写规则（MLIR `BufferDeallocationSimplification.cpp`），靠缓冲区来源分析
//! [`BufferOrigin`]（上游 `BufferOriginAnalysis` + `BufferViewFlowAnalysis`）判断两个缓冲区是否同一次分配：
//!
//! - 要释放的一定与某个保留值同源：不释放，条件并进那个保留值的结果（`RemoveDeallocMemrefsContainedInRetained`）；
//! - 保留值一定不与任何要释放的同源：去掉，结果为 `false`（`RemoveRetainedMemrefsGuaranteedToNotAlias`）；
//! - 要释放的一定不与其它要释放的同源：拆成单独的 `dealloc`，结果取或（`SplitDeallocWhenNotAliasingAnyOther`）；
//! - 每个保留值都与某个条件恒真的要释放同源：结果就是那个条件，这些要释放的去掉（`RetainedMemrefAliasingAlwaysDeallocatedMemref`）。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::sync::Arc;
use alloc::vec::Vec;

use mlircontext::{OpId, Ty, ValueId};
use mlirformat::Shaped;
use mlirformat::dialects::{arith, bufferization, func, memref};
use mlircontext::{At, Def, StaticSingleAssignment};

use mlirformat::AccessKind;
use crate::behaviors::region_branch::BranchCx;
use crate::behaviors::Ofr;
use super::bounds::{bool_constant, bound_int};
use super::bufferization::{DeallocUpdate, Effects};
use super::{RuleRewriter, Rule, RuleTable};
use crate::Behaviors;

/// 缓冲区的来源：沿视图、分支传值、`select` 等往回追到的"终点"值（分配、函数参数、未知 op 的结果等）。
/// 在 pass 开始时对整个 IR 算一次（同上游），之后新建的值不在里面
pub(crate) struct BufferOrigin {
    /// 值 → 直接流向它的值
    reverse: BTreeMap<ValueId, Vec<ValueId>>,
    /// 追不下去的缓冲区（上游 `mayBeTerminalBuffer`）
    terminals: BTreeSet<ValueId>,
}

impl BufferOrigin {
    /// 分析 `root` 之下的 IR（上游 `BufferViewFlowAnalysis::build`）
    pub(crate) fn new(ssa: &StaticSingleAssignment<'_>, behaviors: &Behaviors, root: OpId) -> Self {
        let ctx = ssa.ctx();
        let mut a = Self { reverse: BTreeMap::new(), terminals: BTreeSet::new() };
        let none = |_: ValueId| None;
        let cx = BranchCx::new(ssa, &none, false);
        let memref = |v: ValueId| Shaped::memref(ssa.value(v).ty(), ctx).is_some();
        for o in ssa.op(root).preorder() {
            let op = ssa.op(o);
            if let Some(s) = op.get::<arith::Select>() {
                a.depend(s.true_value, op.results()[0]);
                a.depend(s.false_value, op.results()[0]);
                continue;
            }
            if let Some(r) = op.get::<memref::ReallocOp>() {
                a.depend(r.source, op.results()[0]);
                a.terminals.insert(op.results()[0]);
                continue;
            }
            if Effects::is_view(op.name()) {
                a.depend(op.operands()[0], op.results()[0]);
                continue;
            }
            if behaviors.branch().is_branch(ssa, o) {
                for (i, &succ) in op.successors().iter().enumerate() {
                    let fwd = behaviors.branch().operands(ssa, o, i).unwrap_or_default();
                    let args = ssa.block(succ).args();
                    let skip = args.len().saturating_sub(fwd.len());
                    for (&f, &arg) in fwd.iter().zip(&args[skip..]) {
                        a.depend(f, arg);
                    }
                }
                continue;
            }
            if let Some(map) = behaviors.region().operand_inputs(&cx, o) {
                for ((from, idx), inputs) in map {
                    let v = ssa.op(from).operands()[idx];
                    for i in inputs {
                        a.depend(v, i);
                    }
                }
                continue;
            }
            if behaviors.region().is_terminator(ssa, o) {
                continue;
            }
            // 调用：只做函数内分析，每个操作数都可能流向每个结果
            if op.is::<func::Call>() || op.is::<func::CallIndirect>() {
                for &v in op.operands() {
                    for &r in op.results() {
                        a.depend(v, r);
                    }
                }
            }
            // 调用与未知 op：结果、region 入口参数里的缓冲区都是终点
            a.terminals.extend(op.results().iter().copied().filter(|&v| memref(v)));
            for &r in op.regions() {
                if let Some(&b) = ssa.region(r).blocks().first() {
                    a.terminals.extend(ssa.block(b).args().iter().copied().filter(|&v| memref(v)));
                }
            }
        }
        a
    }

    fn depend(&mut self, from: ValueId, to: ValueId) {
        let deps = self.reverse.entry(to).or_default();
        if !deps.contains(&from) {
            deps.push(from);
        }
    }

    /// 能流到 `v` 的所有值（含自身）
    fn origins(&self, v: ValueId) -> BTreeSet<ValueId> {
        let mut seen = BTreeSet::new();
        let mut stack = alloc::vec![v];
        while let Some(x) = stack.pop() {
            if seen.insert(x) {
                stack.extend(self.reverse.get(&x).into_iter().flatten().copied());
            }
        }
        seen
    }

    /// `v1`、`v2` 是否同一次分配：一定是为 `Some(true)`、一定不是为 `Some(false)`、说不准为 `None`
    /// （上游 `BufferOriginAnalysis::isSameAllocation`）
    fn same_allocation(&self, rw: &RuleRewriter<'_, '_>, v1: ValueId, v2: ValueId) -> Option<bool> {
        let ctx = rw.ctx();
        let fx = Effects { rw };
        let (v1, v2) = (fx.view_base(v1), fx.view_base(v2));
        if v1 == v2 {
            return Some(true);
        }
        let ssa = rw.ssa();
        let allocated = |v: ValueId| ssa.value(v).defining_op().is_some_and(|d| fx.has(d, AccessKind::Alloc, v));
        let func_arg = |v: ValueId| match ssa.value(v).def() {
            Def::Arg(b, _) => ssa.block(b).parent_op().is_some_and(|f| {
                ssa.op(f).is::<func::FuncOp>() && ssa.op(f).regions().first().and_then(|&r| ssa.region(r).blocks().first().copied()) == Some(b)
            }),
            _ => false,
        };
        // 终点，以及是否全是分配、是否全是分配或函数参数
        let gather = |v: ValueId| {
            let terminals: BTreeSet<ValueId> = self.origins(v).into_iter().filter(|&x| Shaped::memref(ssa.value(x).ty(), ctx).is_some() && self.terminals.contains(&x)).collect();
            let all_allocs = terminals.iter().all(|&x| allocated(x));
            let all_allocs_or_args = terminals.iter().all(|&x| allocated(x) || func_arg(x));
            (terminals, all_allocs, all_allocs_or_args)
        };
        let (t1, allocs1, allocs_or_args1) = gather(v1);
        let (t2, allocs2, allocs_or_args2) = gather(v2);
        if t1.len() == 1 && t2.len() == 1 && t1 == t2 {
            return Some(true);
        }
        if t1.iter().any(|x| t2.contains(x)) {
            return None;
        }
        let isolated1 = allocs1 && (allocs2 || allocs_or_args2);
        let isolated2 = (allocs1 || allocs_or_args1) && allocs2;
        if isolated1 || isolated2 { Some(false) } else { None }
    }

    /// 一个是分配、另一个是包含这个分配的块的参数：一定不同（上游 `distinctAllocAndBlockArgument`）
    fn distinct_alloc_and_block_arg(rw: &RuleRewriter<'_, '_>, v1: ValueId, v2: ValueId) -> bool {
        let fx = Effects { rw };
        let ssa = rw.ssa();
        let (b1, b2) = (fx.view_base(v1), fx.view_base(v2));
        let distinct = |a: ValueId, b: ValueId| {
            let Some(d) = ssa.value(a).defining_op() else { return false };
            if !fx.has(d, AccessKind::Alloc, a) {
                return false;
            }
            let Def::Arg(blk, _) = ssa.value(b).def() else { return false };
            core::iter::once(d).chain(ssa.op(d).ancestors()).any(|o| ssa.op(o).parent_block() == Some(blk))
        };
        distinct(b1, b2) || distinct(b2, b1)
    }

    /// `memref` 可能与 `others` 中某个同源（上游 `potentiallyAliasesMemref`）
    fn may_alias_any(&self, rw: &RuleRewriter<'_, '_>, others: &[ValueId], memref: ValueId) -> bool {
        others.iter().any(|&o| !Self::distinct_alloc_and_block_arg(rw, o, memref) && self.same_allocation(rw, o, memref) != Some(false))
    }
}

impl RuleTable {
    /// 登记 `-buffer-deallocation-simplification` 的四条规则（共用一份来源分析）
    pub(crate) fn dealloc_simplification(&mut self, origin: Arc<BufferOrigin>) -> &mut Self {
        self.add(RemoveDeallocMemrefsContainedInRetained(origin.clone()));
        self.add(RemoveRetainedMemrefsGuaranteedToNotAlias(origin.clone()));
        self.add(SplitDeallocWhenNotAliasingAnyOther(origin.clone()));
        self.add(RetainedMemrefAliasingAlwaysDeallocatedMemref(origin));
        self
    }
}

struct RemoveDeallocMemrefsContainedInRetained(Arc<BufferOrigin>);

impl RemoveDeallocMemrefsContainedInRetained {
    /// `memref` 一定与某个保留值同源时，把条件 `cond` 并进那些保留值的结果
    fn handle(&self, rw: &mut RuleRewriter<'_, '_>, op: OpId, r: &bufferization::DeallocOp, memref: ValueId, cond: ValueId) -> bool {
        let mut must = Vec::with_capacity(r.retained.len());
        for &ret in &r.retained {
            match self.0.same_allocation(rw, ret, memref) {
                None => return false,
                Some(s) => must.push(s),
            }
        }
        if !must.contains(&true) {
            return false;
        }
        let mut at = At::After(op);
        for (i, _) in must.iter().enumerate().filter(|(_, s)| **s) {
            let updated = rw.ssa().op(op).results()[i];
            let or = rw.create_at(&arith::OrI { lhs: updated, rhs: cond, result: Ty::I1, ..Default::default() }, at);
            at = At::After(or);
            let v = rw.ssa().op(or).results()[0];
            for u in rw.ssa().value(updated).uses().to_vec() {
                if u.op != or {
                    rw.set_operand(u.op, u.index as usize, v);
                }
            }
        }
        true
    }
}

impl<'a> Rule<'a> for RemoveDeallocMemrefsContainedInRetained {
    type Root = bufferization::DeallocOp;

    fn rewrite(&self, r: &bufferization::DeallocOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        if r.retained.iter().collect::<BTreeSet<_>>().len() != r.retained.len() {
            return false;
        }
        let (mut memrefs, mut conditions) = (Vec::new(), Vec::new());
        for (&m, &c) in r.memrefs.iter().zip(&r.conditions) {
            if self.handle(rw, op, r, m, c) {
                continue;
            }
            if let Some(e) = rw.ssa().value(m).defining::<memref::ExtractStridedMetadataOp>() {
                if self.handle(rw, op, r, e.source, c) {
                    continue;
                }
            }
            memrefs.push(m);
            conditions.push(c);
        }
        DeallocUpdate::apply(rw, op, r, memrefs, conditions)
    }
}

struct RemoveRetainedMemrefsGuaranteedToNotAlias(Arc<BufferOrigin>);

impl<'a> Rule<'a> for RemoveRetainedMemrefsGuaranteedToNotAlias {
    type Root = bufferization::DeallocOp;

    fn rewrite(&self, r: &bufferization::DeallocOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let keep: Vec<bool> = r.retained.iter().map(|&ret| self.0.may_alias_any(rw, &r.memrefs, ret)).collect();
        if keep.iter().all(|&k| k) {
            return false;
        }
        let consts: Vec<Option<ValueId>> = keep.iter().map(|&k| (!k).then(|| bool_constant(rw, false, op))).collect();
        let retained: Vec<ValueId> = r.retained.iter().zip(&keep).filter(|(_, k)| **k).map(|(&v, _)| v).collect();
        let results = DeallocUpdate::create(rw, r.memrefs.clone(), r.conditions.clone(), retained, op);
        let mut next = results.into_iter();
        let replacements: Vec<ValueId> = consts.into_iter().map(|c| c.unwrap_or_else(|| next.next().expect("保留值与结果一一对应"))).collect();
        rw.replace(op, &replacements);
        true
    }
}

struct SplitDeallocWhenNotAliasingAnyOther(Arc<BufferOrigin>);

impl<'a> Rule<'a> for SplitDeallocWhenNotAliasingAnyOther {
    type Root = bufferization::DeallocOp;

    fn rewrite(&self, r: &bufferization::DeallocOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        if r.memrefs.len() <= 1 {
            return false;
        }
        // 先判断哪些拆出去（判断不改 IR），再建
        let split: Vec<bool> = (0..r.memrefs.len())
            .map(|i| {
                let others: Vec<ValueId> = r.memrefs.iter().enumerate().filter(|&(j, _)| j != i).map(|(_, &v)| v).collect();
                !self.0.may_alias_any(rw, &others, r.memrefs[i])
            })
            .collect();
        if !split.contains(&true) {
            return false;
        }
        let (mut memrefs, mut conditions, mut updated) = (Vec::new(), Vec::new(), Vec::new());
        for (i, (&m, &c)) in r.memrefs.iter().zip(&r.conditions).enumerate() {
            if split[i] {
                updated.push(DeallocUpdate::create(rw, alloc::vec![m], alloc::vec![c], r.retained.clone(), op));
            } else {
                memrefs.push(m);
                conditions.push(c);
            }
        }
        let mut replacements = DeallocUpdate::create(rw, memrefs, conditions, r.retained.clone(), op);
        for extra in updated {
            for (rep, e) in replacements.iter_mut().zip(extra) {
                *rep = rw.create_value(&arith::OrI { lhs: *rep, rhs: e, result: Ty::I1, ..Default::default() }, op);
            }
        }
        rw.replace(op, &replacements);
        true
    }
}

struct RetainedMemrefAliasingAlwaysDeallocatedMemref(Arc<BufferOrigin>);

impl<'a> Rule<'a> for RetainedMemrefAliasingAlwaysDeallocatedMemref {
    type Root = bufferization::DeallocOp;

    fn rewrite(&self, r: &bufferization::DeallocOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        // 先匹配：每个保留值找条件恒真且同源的要释放
        let mut covered = alloc::vec![false; r.retained.len()];
        let mut uses: Vec<(usize, ValueId)> = Vec::new();
        let (mut memrefs, mut conditions) = (Vec::new(), Vec::new());
        for (&m, &c) in r.memrefs.iter().zip(&r.conditions) {
            let one = matches!(bound_int(rw, Ofr::V(c)), Some(1) | Some(-1));
            let mut drop = false;
            for (i, &ret) in r.retained.iter().enumerate() {
                if !one {
                    continue;
                }
                let same = self.0.same_allocation(rw, ret, m) == Some(true)
                    || rw.ssa().value(m).defining::<memref::ExtractStridedMetadataOp>().is_some_and(|e| self.0.same_allocation(rw, ret, e.source) == Some(true));
                if same {
                    uses.push((i, c));
                    covered[i] = true;
                    drop = true;
                }
            }
            if !drop {
                memrefs.push(m);
                conditions.push(c);
            }
        }
        if !covered.iter().all(|&c| c) {
            return false;
        }
        for (i, c) in uses {
            let res = rw.ssa().op(op).results()[i];
            rw.replace_all_uses(res, c);
        }
        DeallocUpdate::apply(rw, op, r, memrefs, conditions)
    }
}
