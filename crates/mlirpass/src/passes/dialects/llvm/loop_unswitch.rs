//! `LoopUnswitch`（`llvm-loop-unswitch`，仿 LLVM `SimpleLoopUnswitch`）：循环里按循环不变的条件分支时，把判断提到循环前。
//!
//! - 平凡情形：分支的一边直接出循环、传给出口的实参都在循环外定义，而且从循环头到这个分支的路上没有副作用（头本身、或头经
//!   只有一个后继的块走到它）：入口改成先按条件判，走出口那边直接跳出口，否则进循环；循环里的分支换成直接跳留在循环里的那边。
//! - 非平凡情形：分支两边都还在循环里：循环复制一份，入口按条件选走哪一份，原来那份里分支换成跳条件为真的一边、复制的那份换成
//!   条件为假的一边（同 LLVM 复制循环再各自化简）。循环（含头）至多 [`MAX_OPS`] 个 op（同 LLVM 的 unswitch threshold），
//!   每个函数至多拆 [`MAX_PER_FUNC`] 次；循环里定义的值不能在循环外直接用（只能经出口块的块参数传出），否则两份的值没地方合并。
//! - 条件：`llvm.cond_br` 的条件在循环外定义（循环不变）、不是常量。
//! - hashbrown 的 `get` 在循环里：`items == 0`（空表）每次查找都判；拆出去后另一份循环里的读种子等也成了必经、可以提出循环。

use alloc::vec::Vec;

use mlircontext::{BlockId, OpId, RegionId, Traits, ValueId};
use mlirformat::ConstQuery;
use mlirformat::dialects::llvm;
use mlirformat::{At, Def, Exec, Mapping, SsaCfg, Use};

use super::super::super::conversions::Build;

use super::loops::{loops, Cfg, Loop};
use crate::passes::manager::{isolated_children, run_each};
use crate::{BranchTable, Pass, PassCx, PassError};

/// 非平凡情形：循环（含头）的 op 数上限
const MAX_OPS: usize = 160;
/// 非平凡情形：每个函数至多拆几次（每次复制一份循环）
const MAX_PER_FUNC: usize = 4;

/// 把循环不变的分支提到循环前
pub struct LoopUnswitch {
    /// 试验开关 MLIRUNO_EXP_UNSWITCHEH：展开出口在循环外的 invoke 也复制（默认不复制，见 [`try_clone`]），建 pass 时读一次
    eh: bool,
    /// 试验开关 MLIRUNO_EXP_ANDINV：出口分支的 and / or 条件里循环不变的那一项单独提到循环前（见 [`try_partial`]）
    andinv: bool,
}

impl Default for LoopUnswitch {
    fn default() -> Self {
        let on = |n: &str| std::env::var_os(n).is_some();
        Self { eh: on("MLIRUNO_EXP_UNSWITCHEH"), andinv: on("MLIRUNO_EXP_ANDINV") }
    }
}

impl LoopUnswitch {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for LoopUnswitch {
    fn name(&self) -> &str {
        "llvm-loop-unswitch"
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
            let mut cloned = 0usize;
            for _ in 0..64 {
                if !unswitch_one(cx, ssa, r, &mut cloned, self.eh, self.andinv) {
                    break;
                }
            }
        }
        Ok(())
    }
}

fn unswitch_one(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId, cloned: &mut usize, eh: bool, andinv: bool) -> bool {
    let Some(cfg) = Cfg::new(ssa, r) else { return false };
    for l in loops(&cfg) {
        if try_trivial(cx, ssa, &cfg, &l) || (andinv && try_partial(cx, ssa, &cfg, &l)) {
            return true;
        }
    }
    if *cloned >= MAX_PER_FUNC {
        return false;
    }
    for l in loops(&cfg) {
        if try_clone(cx, ssa, r, &cfg, &l, eh) {
            *cloned += 1;
            return true;
        }
    }
    false
}

/// `v` 在循环外定义（或是循环外块的参数）
fn outside(ssa: &SsaCfg<'_>, cfg: &Cfg, l: &Loop, v: mlircontext::ValueId) -> bool {
    let b = match ssa.value(v).def() {
        Def::Arg(b, _) => Some(b),
        Def::Result(o, _) => ssa.op(o).parent_block(),
        Def::Forward => None,
    };
    b.and_then(|b| cfg.index(b)).is_some_and(|i| !l.contains(i))
}

/// 循环里定义的值（块参数、op 结果）在循环外有直接的用处（拆开后出口多了前驱，这些值不再支配用处）
fn live_outs(ssa: &SsaCfg<'_>, cfg: &Cfg, l: &Loop) -> bool {
    let out = |v: mlircontext::ValueId| ssa.value(v).uses().iter().any(|u| ssa.op(u.op).parent_block().and_then(|x| cfg.index(x)).is_none_or(|x| !l.contains(x)));
    l.body.iter().any(|&bi| {
        let b = cfg.blocks[bi];
        ssa.block(b).args().iter().any(|&a| out(a)) || ssa.block(b).ops().any(|o| ssa.op(o).results().iter().any(|&v| out(v)))
    })
}

/// 循环外用到的一个循环值：它的这些用处都被专用出口块 `exit`（前驱都在循环里、都是分支）支配
struct LiveOut {
    v: ValueId,
    exit: BlockId,
    uses: Vec<Use>,
}

/// 复制前给循环外的用处排好去处（见 [`LiveOut`]）；有用处不被这样的出口支配时为 `None`
fn plan_live_outs(ssa: &SsaCfg<'_>, cfg: &Cfg, l: &Loop, branches: &BranchTable) -> Option<Vec<LiveOut>> {
    // 专用出口：循环外、有前驱在循环里、前驱都在循环里且都是分支
    let mut exits: Vec<usize> = Vec::new();
    for &bi in &l.body {
        let t = ssa.block(cfg.blocks[bi]).last_op()?;
        for &sb in ssa.op(t).successors() {
            let si = cfg.index(sb)?;
            if !l.contains(si) && !exits.contains(&si) {
                exits.push(si);
            }
        }
    }
    let dedicated = |e: usize| {
        cfg.preds[e].iter().all(|&p| l.contains(p))
            && ssa.block(cfg.blocks[e]).preds().iter().all(|u| branches.is_branch(ssa, u.op))
    };
    let mut out: Vec<LiveOut> = Vec::new();
    for &bi in &l.body {
        let b = cfg.blocks[bi];
        let vals: Vec<ValueId> = ssa.block(b).args().iter().copied().chain(ssa.block(b).ops().flat_map(|o| ssa.op(o).results().to_vec())).collect();
        for v in vals {
            for u in ssa.value(v).uses() {
                let ub = ssa.op(u.op).parent_block().and_then(|x| cfg.index(x))?;
                if l.contains(ub) {
                    continue;
                }
                let &e = exits.iter().find(|&&e| cfg.dominates(e, ub))?;
                if !dedicated(e) {
                    return None;
                }
                let exit = cfg.blocks[e];
                match out.iter_mut().find(|x| x.v == v && x.exit == exit) {
                    Some(x) => x.uses.push(*u),
                    None => out.push(LiveOut { v, exit, uses: alloc::vec![*u] }),
                }
            }
        }
    }
    Some(out)
}

/// 入口块（以只跳循环头的 `llvm.br` 结束）的终结符
fn preheader_br(ssa: &SsaCfg<'_>, cfg: &Cfg, l: &Loop) -> Option<OpId> {
    let e = l.entering(cfg)?;
    let t = ssa.block(cfg.blocks[e]).last_op()?;
    ssa.op(t).get::<llvm::BrOp>().filter(|b| b.dest == cfg.blocks[l.header]).map(|_| t)
}

/// 条件 `c` 循环不变：在循环外定义，或由循环里一个没有内存效应的 op 从循环外的值算出（LLVM 先由 LICM 提出去；
/// 这里拆的时候把它挪到入口）。后者给出那个 op
fn invariant_cond(cx: PassCx<'_>, ssa: &SsaCfg<'_>, cfg: &Cfg, l: &Loop, c: ValueId) -> Option<Option<OpId>> {
    if outside(ssa, cfg, l, c) {
        return Some(None);
    }
    let d = ssa.value(c).defining_op()?;
    let op = ssa.op(d);
    (cx.ctx().has_trait(op.data(), Traits::NO_MEMORY_EFFECT) && op.regions().is_empty() && op.operands().iter().all(|&x| outside(ssa, cfg, l, x))).then_some(Some(d))
}

/// 循环里按循环不变条件分支的 `llvm.cond_br`（条件不是常量，两边去不同的块）：（终结符，分支，要挪到入口的条件 op）
fn invariant_branches(cx: PassCx<'_>, ssa: &SsaCfg<'_>, cfg: &Cfg, l: &Loop) -> Vec<(OpId, llvm::CondBrOp, Option<OpId>)> {
    let mut out = Vec::new();
    for &bi in &l.body {
        let Some(t) = ssa.block(cfg.blocks[bi]).last_op() else { continue };
        let Some(cb) = ssa.op(t).get::<llvm::CondBrOp>() else { continue };
        if cb.true_dest == cb.false_dest || ssa.const_u64(cb.condition).is_some() {
            continue;
        }
        let Some(hoist) = invariant_cond(cx, ssa, cfg, l, cb.condition) else { continue };
        out.push((t, cb, hoist));
    }
    out
}

/// 条件 op 挪到入口块的跳转之前
fn hoist_cond(ssa: &mut SsaCfg<'_>, d: Option<OpId>, pt: OpId) {
    if let Some(d) = d {
        ssa.op_mut(d).detach();
        ssa.op_mut(d).insert(At::Before(pt));
    }
}

/// 平凡情形（见模块说明）
fn try_trivial(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, cfg: &Cfg, l: &Loop) -> bool {
    let Some(pt) = preheader_br(ssa, cfg, l) else { return false };
    if live_outs(ssa, cfg, l) {
        return false;
    }
    let in_loop = |b: BlockId| cfg.index(b).is_some_and(|i| l.contains(i));
    for (t, cb, hoist) in invariant_branches(cx, ssa, cfg, l) {
        let (exit_true, stay) = match (in_loop(cb.true_dest), in_loop(cb.false_dest)) {
            (false, true) => (true, (cb.false_dest, cb.false_dest_operands.clone())),
            (true, false) => (false, (cb.true_dest, cb.true_dest_operands.clone())),
            _ => continue,
        };
        let (exit, exit_ops) = if exit_true { (cb.true_dest, cb.true_dest_operands.clone()) } else { (cb.false_dest, cb.false_dest_operands.clone()) };
        if !exit_ops.iter().all(|&v| outside(ssa, cfg, l, v)) {
            continue;
        }
        // 从头沿唯一后继走到分支所在块，路上没有副作用
        let Some(tb) = ssa.op(t).parent_block() else { continue };
        let mut b = cfg.blocks[l.header];
        let mut ok = false;
        for _ in 0..8 {
            let pure = ssa.block(b).ops().all(|o| o == t || ssa.op(o).is::<llvm::BrOp>() || side_effect_free(cx, ssa, o));
            if !pure {
                break;
            }
            if b == tb {
                ok = true;
                break;
            }
            let Some(bt) = ssa.block(b).last_op() else { break };
            let Some(br) = ssa.op(bt).get::<llvm::BrOp>() else { break };
            b = br.dest;
            if !in_loop(b) {
                break;
            }
        }
        if !ok {
            continue;
        }
        // 入口：按条件先判
        hoist_cond(ssa, hoist, pt);
        let p = ssa.op(pt).get::<llvm::BrOp>().expect("前面查过");
        let n = if exit_true {
            llvm::CondBrOp { condition: cb.condition, branch_weights: cb.branch_weights.clone(), true_dest: exit, true_dest_operands: exit_ops, false_dest: p.dest, false_dest_operands: p.dest_operands.clone(), ..Default::default() }
        } else {
            llvm::CondBrOp { condition: cb.condition, branch_weights: cb.branch_weights.clone(), true_dest: p.dest, true_dest_operands: p.dest_operands.clone(), false_dest: exit, false_dest_operands: exit_ops, ..Default::default() }
        };
        let dialects = cx.dialects();
        Build::new(ssa, dialects).op(&n, At::Before(pt));
        ssa.op_mut(pt).erase();
        // 循环里：直接跳留下的那边
        Build::new(ssa, dialects).op(&llvm::BrOp { dest: stay.0, dest_operands: stay.1, ..Default::default() }, At::Before(t));
        ssa.op_mut(t).erase();
        return true;
    }
    false
}

/// `c` 是 and（`and_tree` 为真）/ or 树时，叶子里循环不变的条件（见 [`invariant_cond`]）：（条件，要挪到入口的 op）
fn invariant_leaf(cx: PassCx<'_>, ssa: &SsaCfg<'_>, cfg: &Cfg, l: &Loop, c: ValueId, and_tree: bool, depth: u32) -> Option<(ValueId, Option<OpId>)> {
    let d = ssa.value(c).defining_op()?;
    let (a, b) = if and_tree {
        let x = ssa.op(d).get::<llvm::AndOp>()?;
        (x.lhs, x.rhs)
    } else {
        let x = ssa.op(d).get::<llvm::OrOp>()?;
        (x.lhs, x.rhs)
    };
    for x in [a, b] {
        if ssa.value(x).ty().scalar_int_width() != Some(1) || ssa.const_u64(x).is_some() {
            continue;
        }
        if let Some(h) = invariant_cond(cx, ssa, cfg, l, x) {
            return Some((x, h));
        }
        if depth > 0
            && let Some(r) = invariant_leaf(cx, ssa, cfg, l, x, and_tree, depth - 1)
        {
            return Some(r);
        }
    }
    None
}

/// 试验开关（验证中，默认关，MLIRUNO_EXP_ANDINV）：部分平凡情形（同 LLVM SimpleLoopUnswitch 对 and / or 条件的平凡拆分）。
/// 出口分支的条件是 and 树（假边出循环）或 or 树（真边出循环），叶子里有循环不变的 `inv`：`inv` 假（or 时为真）时这条分支
/// 必定出循环。从循环头到这个分支每块都没有副作用、每块只有一个后继留在循环里、别的后继都是同一个出口且实参相同
/// （deflate find_match 的探测环：头先按剩余探测次数出去，出口同一块同一组实参）时，入口改成先按 `inv` 判，循环里的 `inv`
/// 全换成常量。所有出口实参都在循环外定义。deflate 的 `match_len - 1 >= 258` 在探测环里不变（LLVM 提到环外），
/// 原来每次探测都 `cmp; cset; and`
fn try_partial(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, cfg: &Cfg, l: &Loop) -> bool {
    let Some(pt) = preheader_br(ssa, cfg, l) else { return false };
    if live_outs(ssa, cfg, l) {
        return false;
    }
    let in_loop = |b: BlockId| cfg.index(b).is_some_and(|i| l.contains(i));
    let branches = BranchTable::upstream();
    for &bi in &l.body {
        let tb = cfg.blocks[bi];
        let Some(t) = ssa.block(tb).last_op() else { continue };
        let Some(cb) = ssa.op(t).get::<llvm::CondBrOp>() else { continue };
        if cb.true_dest == cb.false_dest {
            continue;
        }
        // 出口在哪一边：真边出循环时是 or 树，假边出循环时是 and 树
        let (and_tree, exit, exit_ops) = match (in_loop(cb.true_dest), in_loop(cb.false_dest)) {
            (true, false) => (true, cb.false_dest, cb.false_dest_operands.clone()),
            (false, true) => (false, cb.true_dest, cb.true_dest_operands.clone()),
            _ => continue,
        };
        if !exit_ops.iter().all(|&v| outside(ssa, cfg, l, v)) {
            continue;
        }
        let Some((inv, hoist)) = invariant_leaf(cx, ssa, cfg, l, cb.condition, and_tree, 3) else { continue };
        // 从头走到分支所在块：每块没有副作用，只有一个后继在循环里，其余后继都跳同一个出口、实参相同
        let mut b = cfg.blocks[l.header];
        let mut ok = false;
        for _ in 0..8 {
            if !ssa.block(b).ops().all(|o| side_effect_free(cx, ssa, o) || ssa.block(b).last_op() == Some(o)) {
                break;
            }
            if b == tb {
                ok = true;
                break;
            }
            let Some(bt) = ssa.block(b).last_op() else { break };
            let Some(all) = branches.all_operands(ssa, bt) else { break };
            let succ = ssa.op(bt).successors().to_vec();
            if succ.len() != all.len() {
                break;
            }
            let mut next = None;
            let mut bad = false;
            for (s, ops) in succ.into_iter().zip(all) {
                if in_loop(s) {
                    bad |= next.is_some_and(|n| n != s);
                    next = Some(s);
                } else if s != exit || ops != exit_ops {
                    bad = true;
                }
            }
            match next {
                Some(n) if !bad => b = n,
                _ => break,
            }
        }
        if !ok {
            continue;
        }
        // 入口：先按 inv 判
        hoist_cond(ssa, hoist, pt);
        let p = ssa.op(pt).get::<llvm::BrOp>().expect("前面查过");
        let n = if and_tree {
            llvm::CondBrOp { condition: inv, true_dest: p.dest, true_dest_operands: p.dest_operands.clone(), false_dest: exit, false_dest_operands: exit_ops, ..Default::default() }
        } else {
            llvm::CondBrOp { condition: inv, true_dest: exit, true_dest_operands: exit_ops, false_dest: p.dest, false_dest_operands: p.dest_operands.clone(), ..Default::default() }
        };
        let dialects = cx.dialects();
        let k = Build::new(ssa, dialects).value(&llvm::ConstantOp { value: mlircontext::Attribute::Bool(and_tree), res: mlircontext::Ty::I1, ..Default::default() }, At::Before(pt));
        Build::new(ssa, dialects).op(&n, At::Before(pt));
        ssa.op_mut(pt).erase();
        // 循环里的 inv 换成常量（进了循环 inv 就是 and 时的真 / or 时的假）
        let uses: Vec<Use> = ssa.value(inv).uses().to_vec();
        for u in uses {
            if ssa.op(u.op).parent_block().is_some_and(in_loop) {
                ssa.op_mut(u.op).set_operand(u.index as usize, k);
            }
        }
        return true;
    }
    false
}

/// 没有副作用的 op（纯运算、读；不含调用、写）
fn side_effect_free(cx: PassCx<'_>, ssa: &SsaCfg<'_>, o: OpId) -> bool {
    let op = ssa.op(o);
    if let Some(ld) = op.get::<llvm::LoadOp>() {
        return !ld.volatile_ && ld.ordering.is_none();
    }
    cx.ctx().has_trait(op.data(), Traits::NO_MEMORY_EFFECT) || op.is::<llvm::ConstantOp>()
}

/// 非平凡情形（见模块说明）
fn try_clone(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId, cfg: &Cfg, l: &Loop, eh: bool) -> bool {
    let Some(pt) = preheader_br(ssa, cfg, l) else { return false };
    let in_loop = |b: BlockId| cfg.index(b).is_some_and(|i| l.contains(i));
    let branches = invariant_branches(cx, ssa, cfg, l);
    let Some((t, _, hoist)) = branches.iter().find(|(_, cb, _)| in_loop(cb.true_dest) && in_loop(cb.false_dest)).cloned() else { return false };
    // 大小、能否复制；循环外用到的循环值都要能经专用出口的块参数接
    let branches = BranchTable::upstream();
    let Some(plan) = plan_live_outs(ssa, cfg, l, &branches) else { return false };
    let mut size = 0usize;
    for &bi in &l.body {
        let b = cfg.blocks[bi];
        for o in ssa.block(b).ops() {
            for x in ssa.op(o).preorder() {
                size += 1;
                if let Some(call) = ssa.op(x).get::<llvm::CallOp>() {
                    if call.noduplicate || call.convergent {
                        return false;
                    }
                }
                // 展开出口在循环外的 invoke 不复制：两份 invoke 会共用同一个落地块，aarch64 选指令的落地块直接取自
                // 那一条 invoke 的 x0 / x1（MLIRUNO_UNWIND=1 编 event-listener 的 EventListener::wait_internal）
                // （MLIRUNO_EXP_UNSWITCHEH 开着时照常复制：配 5b 的 SHAREDPAD 选指令支持共用落地块）
                if !eh
                    && let Some(inv) = ssa.op(x).get::<llvm::InvokeOp>()
                    && !in_loop(inv.unwind_dest)
                {
                    return false;
                }
                if ssa.op(x).is::<llvm::AllocaOp>() {
                    return false;
                }
            }
        }
    }
    if size > MAX_OPS {
        return false;
    }
    let hb = cfg.blocks[l.header];
    // 条件 op 先挪到入口（之后复制循环时它已不在循环里）
    hoist_cond(ssa, hoist, pt);
    // 复制循环（按支配顺序：用到的值先复制进映射）
    let mut map = Mapping::new();
    let blocks: Vec<BlockId> = cfg.dom_order(&l.body).into_iter().map(|bi| cfg.blocks[bi]).collect();
    for &blk in &blocks {
        let nb = ssa.region_mut(r).add_block();
        map.map_block(blk, nb);
        for v in ssa.block(blk).args().to_vec() {
            let ty = ssa.value(v).ty_id();
            let nv = ssa.block_mut(nb).add_arg(ty, None);
            map.map_value(v, nv);
        }
    }
    for &blk in &blocks {
        let nb = map.block(blk);
        for o in ssa.block(blk).ops().collect::<Vec<_>>() {
            let c = ssa.op_mut(o).clone_op(&mut map);
            ssa.op_mut(c).insert(At::End(nb));
        }
    }
    // 循环外的用处：专用出口加块参数，原来那份传原值、复制的那份传复制的值
    let copies: Vec<BlockId> = blocks.iter().map(|&b| map.block(b)).collect();
    for lo in &plan {
        let ty = ssa.value(lo.v).ty_id();
        let a = ssa.block_mut(lo.exit).add_arg(ty, None);
        let preds: Vec<Use> = ssa.block(lo.exit).preds().to_vec();
        for u in preds {
            let from_copy = ssa.op(u.op).parent_block().is_some_and(|b| copies.contains(&b));
            let Some(mut ops) = branches.operands(ssa, u.op, u.index as usize) else { continue };
            ops.push(if from_copy { map.value(lo.v) } else { lo.v });
            branches.set_operands(ssa, u.op, u.index as usize, ops);
        }
        for u in &lo.uses {
            ssa.op_mut(u.op).set_operand(u.index as usize, a);
        }
    }
    let dialects = cx.dialects();
    let cb = ssa.op(t).get::<llvm::CondBrOp>().expect("前面查过");
    // 原来那份：条件为真；复制的那份：条件为假
    let tb = ssa.op(t).parent_block().expect("终结符在块里");
    let nt = ssa.block(map.block(tb)).last_op().expect("复制的终结符");
    let ncb = ssa.op(nt).get::<llvm::CondBrOp>().expect("复制的 cond_br");
    Build::new(ssa, dialects).op(&llvm::BrOp { dest: cb.true_dest, dest_operands: cb.true_dest_operands.clone(), ..Default::default() }, At::Before(t));
    ssa.op_mut(t).erase();
    Build::new(ssa, dialects).op(&llvm::BrOp { dest: ncb.false_dest, dest_operands: ncb.false_dest_operands.clone(), ..Default::default() }, At::Before(nt));
    ssa.op_mut(nt).erase();
    // 入口按条件选
    let p = ssa.op(pt).get::<llvm::BrOp>().expect("前面查过");
    let nh = map.block(hb);
    Build::new(ssa, dialects).op(
        &llvm::CondBrOp { condition: cb.condition, branch_weights: cb.branch_weights.clone(), true_dest: hb, true_dest_operands: p.dest_operands.clone(), false_dest: nh, false_dest_operands: p.dest_operands.clone(), ..Default::default() },
        At::Before(pt),
    );
    ssa.op_mut(pt).erase();
    true
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> String {
        run_with(src, LoopUnswitch::new())
    }

    fn run_with(src: &str, pass: LoopUnswitch) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(pass).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 非平凡：循环里按不变的 %c 选两条路，两条都还在循环里：复制一份循环，入口按 %c 选
    #[test]
    fn clone_on_invariant_condition() {
        let src = r#"llvm.func @g(i64)
llvm.func @h(i64)
llvm.func @f(%c: i1, %n: i64) {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.br ^bb1(%c0 : i64)
^bb1(%i: i64):
  %more = llvm.icmp "ult" %i, %n : i64
  llvm.cond_br %more, ^bb2, ^bb5
^bb2:
  llvm.cond_br %c, ^bb3, ^bb4
^bb3:
  llvm.call @g(%i) : (i64) -> ()
  %a = llvm.add %i, %c1 : i64
  llvm.br ^bb1(%a : i64)
^bb4:
  llvm.call @h(%i) : (i64) -> ()
  %b = llvm.add %i, %c1 : i64
  llvm.br ^bb1(%b : i64)
^bb5:
  llvm.return
}
"#;
        let got = run(src);
        assert_eq!(got.matches("llvm.cond_br %arg0").count(), 1, "入口按 %c 判一次、循环里不再判：{got}");
        assert_eq!(got.matches(r#"llvm.icmp "ult""#).count(), 2, "循环复制成两份：{got}");
    }

    /// 平凡：不变条件的一边直接出循环（头里就判）：提到入口，循环里直接进循环体
    #[test]
    fn trivial_exit() {
        let src = r#"llvm.func @g(i64)
llvm.func @f(%c: i1, %n: i64) {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.br ^bb1(%c0 : i64)
^bb1(%i: i64):
  llvm.cond_br %c, ^bb4, ^bb2
^bb2:
  llvm.call @g(%i) : (i64) -> ()
  %a = llvm.add %i, %c1 : i64
  %more = llvm.icmp "ult" %a, %n : i64
  llvm.cond_br %more, ^bb1(%a : i64), ^bb4
^bb4:
  llvm.return
}
"#;
        let got = run(src);
        assert_eq!(got.matches("llvm.cond_br %arg0").count(), 1, "{got}");
        assert_eq!(got.matches(r#"llvm.icmp "ult""#).count(), 1, "平凡情形不复制：{got}");
    }

    /// 出口直接用循环头的参数（没做 LCSSA）：复制后出口块添参数，两份各传自己的值
    #[test]
    fn live_out_via_exit_arg() {
        let src = r#"llvm.func @g(i64)
llvm.func @h(i64)
llvm.func @f(%c: i1, %n: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.br ^bb1(%c0 : i64)
^bb1(%i: i64):
  %more = llvm.icmp "ult" %i, %n : i64
  llvm.cond_br %more, ^bb2, ^bb5
^bb2:
  llvm.cond_br %c, ^bb3, ^bb4
^bb3:
  llvm.call @g(%i) : (i64) -> ()
  %a = llvm.add %i, %c1 : i64
  llvm.br ^bb1(%a : i64)
^bb4:
  llvm.call @h(%i) : (i64) -> ()
  %b = llvm.add %i, %c1 : i64
  llvm.br ^bb1(%b : i64)
^bb5:
  llvm.return %i : i64
}
"#;
        let got = run(src);
        assert_eq!(got.matches(r#"llvm.icmp "ult""#).count(), 2, "复制成两份：{got}");
        assert_eq!(got.matches("llvm.cond_br %arg0").count(), 1, "{got}");
        assert!(got.lines().any(|l| l.contains("llvm.return %") && !l.contains("%arg")), "出口用新的块参数：{got}");
    }

    /// MLIRUNO_EXP_ANDINV：deflate find_match 探测环的形状——头先按剩余次数出去，再读 next、`next != 0 && len - 1 < 258`
    /// 的 and 出去，两处出口同一块同一组实参；`len - 1 < 258` 在环里不变：开着时提到入口先判，环里那一项换成 true
    #[test]
    fn partial_and_invariant() {
        let src = r#"llvm.func @g(i64)
llvm.func @f(%tab: !llvm.ptr, %len: i64, %r: i64, %n: i32) -> i64 {
  %m1 = llvm.mlir.constant(-1 : i64) : i64
  %m1w = llvm.mlir.constant(-1 : i32) : i32
  %z = llvm.mlir.constant(0 : i64) : i64
  %c258 = llvm.mlir.constant(258 : i64) : i64
  %lm1 = llvm.add %len, %m1 : i64
  llvm.br ^bb1(%z, %n : i64, i32)
^bb1(%p: i64, %k: i32):
  %k1 = llvm.add %k, %m1w : i32
  llvm.switch %k1 : i32, ^bb2 [
    0: ^bb9(%r : i64)
  ]
^bb2:
  %a = llvm.getelementptr inbounds %tab[%p] : (!llvm.ptr, i64) -> !llvm.ptr, i64
  %nx = llvm.load %a : !llvm.ptr -> i64
  %ne = llvm.icmp "ne" %nx, %z : i64
  %ok = llvm.icmp "ult" %lm1, %c258 : i64
  %c = llvm.and %ne, %ok : i1
  llvm.cond_br %c, ^bb3, ^bb9(%r : i64)
^bb3:
  llvm.call @g(%nx) : (i64) -> ()
  llvm.br ^bb1(%nx, %k1 : i64, i32)
^bb9(%x: i64):
  llvm.return %x : i64
}
"#;
        let entry = |s: &str| s.split("^bb1").next().unwrap_or_default().to_string();
        let off = run_with(src, LoopUnswitch { eh: false, andinv: false });
        assert!(!entry(&off).contains("llvm.cond_br"), "{off}");
        let on = run_with(src, LoopUnswitch { eh: false, andinv: true });
        assert!(entry(&on).contains(r#"llvm.icmp "ult""#) && entry(&on).contains("llvm.cond_br"), "入口先判 len - 1 < 258：{on}");
        assert_eq!(on.matches(r#"llvm.icmp "ult""#).count(), 1, "{on}");
        assert!(on.contains("llvm.mlir.constant(true)"), "环里那一项换成 true：{on}");
    }
}
