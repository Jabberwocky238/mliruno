//! `JumpThreading`（`llvm-jump-threading`）：前驱传进合流块的实参是常量、能定下合流块末尾 `llvm.cond_br` 的去向时，
//! 让这个前驱直接走到确定的后继（LLVM `JumpThreading` 的常用部分；mliruno 专有）。
//!
//! 只做一种形状：合流块 B 里只有至多 [`MAX_DUP`] 条纯运算（加减、位运算、扩展 / 截断、比较、`select`），末尾是
//! `llvm.cond_br`，条件由 B 的块参数算出；前驱 P 以无条件 `llvm.br` 进 B，传的实参代进去能算出条件。这时给 P 复制一份
//! B（块参数换成 P 传的值，末尾直接跳到确定的后继 S），P 改跳到这份复制。
//!
//! SSA 修补：复制之后 B 里定义的值有两个定义（B 里的原值、复制块里的值），它们在 B 外的用处按到达的定义重写（同 LLVM
//! `SSAUpdater`：沿前驱找，多前驱的块加块参数接各前驱的值；多出来的平凡块参数由之后的 instcombine 去掉）。不穿过循环头。
//!
//! 另一种形状不用复制（[`JumpThreading::thread_known`]）：块 B 没有块参数、只有结果不出块的纯运算，末尾 `llvm.cond_br` 的条件
//! 在某条入边上已经定了——这条边自己的条件、或支配它的边的条件就是它，或者是同一个值和常量的 `eq` / `ne`（已知 `x == 3`
//! 时 `x == 3` 真、`x == 2` 假；已知 `x != 3` 时 `x == 3` 假）。这条入边直接改到定下的后继，后继也这样就接着走。
//! `match name { "eax" => .., "ecx" => .. }` 每个候选前都判一次长度：上一个候选长度不符、或长度相符而内容不符，两条路
//! 汇到下一个候选的长度判断，可是各自都已经知道结果。
//!
//! 第三种形状也不复制（[`JumpThreading::forward_folded`]）：块 B 只有结果不出块的纯运算、末尾是无条件 `llvm.br`，某条入边传进来的
//! 常量把它要往下传的值全定了（同 LLVM InstCombine 的 `foldOpIntoPhi` 之后并掉空块）。这条入边带着算好的值直接去 B 的后继，
//! 后继也这样就接着走。走到以 `llvm.return` 结尾的块、常量又定得下里面某个 `select` 时，给这条入边复制一份返回（同 LLVM 的尾部
//! 复制），传的值相同的入边共用一份。没内联的 `Iterator::next` 末尾，判别值从一层 `Option` 换到另一层，每层都是这样一个块。
//!
//! 典型是 `Option` / `Result` 的 `?` 链：几个分支各算出（判别值，载荷）合流，合流后再按判别值判一次，可是大多数分支
//! 传进来的判别值是常量（hex::decode 每个字符的 `val()`）。

use crate::consts::CtxBuild;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{BlockId, IdMap, IdSet, OpId, RegionId, Traits, ValueId};
use mlirformat::ApInt;
use mlirformat::ConstQuery;
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlircontext::{At, Mapping, StaticSingleAssignment};

use crate::passes::conversions::Build;

use crate::analysis::{block_in, loops, Cfg};
use crate::passes::manager::{isolated_children, run_each};
use crate::{BranchTable, Pass, PassCx, PassError};

/// 复制的合流块里纯运算的条数上限（同 LLVM `jump-threading-threshold` 的 6 条起步）
const MAX_DUP: usize = 6;

/// 按代价计（[`MAX_DUP`] 只计折不成常量的）时合流块运算总数的上限
const MAX_DUP_TOTAL: usize = 32;

/// 每个 region 至多做几次（每次改完重算 CFG）
const MAX_THREADS: usize = 64;

/// 已定条件的事实往支配树上找几层
const FACT_DEPTH: usize = 8;

/// 一条入边顺着已定的条件最多跳过几个块
const MAX_HOPS: usize = 256;

/// 某条入边上算出来的值：常量，或块外已有的值
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Folded {
    Int(u64),
    Value(ValueId),
}

/// llvm-jump-threading
pub struct JumpThreading {
    branches: BranchTable,
}

impl Default for JumpThreading {
    fn default() -> Self {
        Self { branches: BranchTable::upstream() }
    }
}

impl JumpThreading {
    pub fn new() -> Self {
        Self::default()
    }
}

/// 能复制、能代常量算的纯运算
fn cheap(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let x = ssa.op(o);
    x.is::<llvm::AddOp>()
        || x.is::<llvm::SubOp>()
        || x.is::<llvm::AndOp>()
        || x.is::<llvm::OrOp>()
        || x.is::<llvm::XOrOp>()
        || x.is::<llvm::ZExtOp>()
        || x.is::<llvm::TruncOp>()
        || x.is::<llvm::ICmpOp>()
        || x.is::<llvm::SelectOp>()
        || x.is::<llvm::ConstantOp>()
}

/// 两块穿透时还能复制的：纯运算，以及非 volatile、非原子的读写（沿两条互不相交的路径各执行一次，读写序列不变）
fn dupable(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    if cheap(ssa, o) {
        return true;
    }
    let x = ssa.op(o);
    if let Some(l) = x.get::<llvm::LoadOp>() {
        return !l.volatile_ && l.ordering.is_none();
    }
    if let Some(st) = x.get::<llvm::StoreOp>() {
        return !st.volatile_ && st.ordering.is_none();
    }
    false
}

/// 条件 `cond` 是 `icmp eq/ne 块参数, x`（两边次序任意）、这条边给那个块参数传进来的正是 x：给出条件值（不要求常量）
fn ident_cmp(ssa: &StaticSingleAssignment<'_>, cond: ValueId, args: &[ValueId], incoming: &[ValueId]) -> Option<u64> {
    let cmp = ssa.value(cond).defining::<llvm::ICmpOp>()?;
    let eq = match cmp.predicate {
        ICmpPredicate::Eq => true,
        ICmpPredicate::Ne => false,
        _ => return None,
    };
    let same = |x: ValueId, y: ValueId| args.iter().position(|&a| a == x).is_some_and(|k| incoming.get(k) == Some(&y));
    (same(cmp.lhs, cmp.rhs) || same(cmp.rhs, cmp.lhs)).then_some(u64::from(eq))
}

/// `v` 是 `icmp eq / ne x, 常量`（两边次序任意）：（x, 常量, 是不是 `eq`）
fn eq_const(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<(ValueId, u64, bool)> {
    let cmp = ssa.value(v).defining::<llvm::ICmpOp>()?;
    let eq = match cmp.predicate {
        ICmpPredicate::Eq => true,
        ICmpPredicate::Ne => false,
        _ => return None,
    };
    match (ssa.const_u64(cmp.lhs), ssa.const_u64(cmp.rhs)) {
        (None, Some(c)) => Some((cmp.lhs, c, eq)),
        (Some(c), None) => Some((cmp.rhs, c, eq)),
        _ => None,
    }
}

/// 条件 `cond` 在事实 `facts`（`i1` 值，它的真假）下的值：就是其中一个，或者和其中一个是同一个值跟常量的 `eq` / `ne`
fn known(ssa: &StaticSingleAssignment<'_>, cond: ValueId, facts: &[(ValueId, bool)]) -> Option<bool> {
    if let Some(&(_, t)) = facts.iter().find(|f| f.0 == cond) {
        return Some(t);
    }
    let (x, c, eq) = eq_const(ssa, cond)?;
    facts.iter().find_map(|&(f, t)| {
        let (_, fc, feq) = eq_const(ssa, f).filter(|&(fx, ..)| fx == x)?;
        if feq == t {
            // 已知 x == fc
            Some((fc == c) == eq)
        } else {
            // 已知 x != fc：只定得下和 fc 的比较
            (fc == c).then_some(!eq)
        }
    })
}

/// 走块 `pi` 的终结符 `pt` 的第 `slot` 个后继这条边时已定的条件：这条边自己的（`cond_br` 两个去向不同时），
/// 以及支配 `pi` 的边的（块 t 只有一个前驱 d、d 以 `cond_br` 分两个去向、t 支配 `pi`），往上至多 [`FACT_DEPTH`] 层
fn edge_facts(ssa: &StaticSingleAssignment<'_>, cfg: &Cfg, pi: usize, pt: OpId, slot: usize) -> Vec<(ValueId, bool)> {
    let mut facts = Vec::new();
    let two_way = |o: OpId| ssa.op(o).get::<llvm::CondBrOp>().filter(|c| c.true_dest != c.false_dest);
    if let Some(c) = two_way(pt) {
        facts.push((c.condition, ssa.op(pt).successors().get(slot) == Some(&c.true_dest)));
    }
    let mut n = pi;
    for _ in 0..FACT_DEPTH {
        let Some(d) = cfg.idom(n).filter(|&d| d != n) else { break };
        if let Some(c) = ssa.block(cfg.blocks[d]).last_op().and_then(two_way) {
            for (dest, truth) in [(c.true_dest, true), (c.false_dest, false)] {
                if cfg.index(dest).is_some_and(|t| cfg.preds[t] == [d] && cfg.dominates(t, n)) {
                    facts.push((c.condition, truth));
                }
            }
        }
        n = d;
    }
    facts
}

/// 按位宽 `w` 符号扩展
fn sext(v: u64, w: u32) -> i64 {
    if w >= 64 { v as i64 } else { ((v << (64 - w)) as i64) >> (64 - w) }
}

/// 在 `env`（块参数 → 常量）下算 `v`；算不出返回 `None`。只看块 `b` 里的运算
fn eval(ssa: &StaticSingleAssignment<'_>, v: ValueId, env: &[(ValueId, u64)], b: mlircontext::BlockId, depth: u32) -> Option<u64> {
    eval_in(ssa, v, env, &[b], depth)
}

/// 同 [`eval`]，运算可以在 `bs` 里任一块
fn eval_in(ssa: &StaticSingleAssignment<'_>, v: ValueId, env: &[(ValueId, u64)], bs: &[mlircontext::BlockId], depth: u32) -> Option<u64> {
    let ctx = ssa.ctx();
    if let Some(c) = ssa.const_u64(v) {
        return Some(c);
    }
    if let Some(&(_, c)) = env.iter().find(|(a, _)| *a == v) {
        return Some(c);
    }
    if depth == 0 {
        return None;
    }
    let d = ssa.value(v).defining_op()?;
    if !ssa.op(d).parent_block().is_some_and(|pb| bs.contains(&pb)) {
        return None;
    }
    let w = ctx.scalar_int_width(ssa.value(v).ty()).filter(|&w| w <= 64)?;
    let ev = |x: ValueId| eval_in(ssa, x, env, bs, depth - 1);
    let op = ssa.op(d);
    let r = if let Some(x) = op.get::<llvm::AddOp>() {
        ev(x.lhs)?.wrapping_add(ev(x.rhs)?)
    } else if let Some(x) = op.get::<llvm::SubOp>() {
        ev(x.lhs)?.wrapping_sub(ev(x.rhs)?)
    } else if let Some(x) = op.get::<llvm::AndOp>() {
        ev(x.lhs)? & ev(x.rhs)?
    } else if let Some(x) = op.get::<llvm::OrOp>() {
        ev(x.lhs)? | ev(x.rhs)?
    } else if let Some(x) = op.get::<llvm::XOrOp>() {
        ev(x.lhs)? ^ ev(x.rhs)?
    } else if let Some(x) = op.get::<llvm::ZExtOp>() {
        ev(x.arg)?
    } else if let Some(x) = op.get::<llvm::TruncOp>() {
        ev(x.arg)?
    } else if let Some(x) = op.get::<llvm::SelectOp>() {
        if ev(x.condition)? & 1 == 1 { ev(x.true_value)? } else { ev(x.false_value)? }
    } else if let Some(x) = op.get::<llvm::ICmpOp>() {
        let wo = ctx.scalar_int_width(ssa.value(x.lhs).ty()).filter(|&w| w <= 64)?;
        let (a, c) = (ApInt::low_bits(ev(x.lhs)?, wo), ApInt::low_bits(ev(x.rhs)?, wo));
        let (sa, sc) = (sext(a, wo), sext(c, wo));
        let t = match x.predicate {
            ICmpPredicate::Eq => a == c,
            ICmpPredicate::Ne => a != c,
            ICmpPredicate::Ult => a < c,
            ICmpPredicate::Ule => a <= c,
            ICmpPredicate::Ugt => a > c,
            ICmpPredicate::Uge => a >= c,
            ICmpPredicate::Slt => sa < sc,
            ICmpPredicate::Sle => sa <= sc,
            ICmpPredicate::Sgt => sa > sc,
            ICmpPredicate::Sge => sa >= sc,
        };
        u64::from(t)
    } else {
        return None;
    };
    Some(ApInt::low_bits(r, w))
}

/// 块 `b`（末尾是 `llvm.br`）的块参数是 `values` 时：它的后继、传给后继的值、其中有没有折掉的运算。有一个定不下就 `None`
fn forwarded(ssa: &StaticSingleAssignment<'_>, b: BlockId, values: &[Folded]) -> Option<(BlockId, Vec<Folded>, bool)> {
    let br = ssa.op(ssa.block(b).last_op()?).get::<llvm::BrOp>()?;
    let args = ssa.block(b).args();
    let env: Vec<(ValueId, u64)> = args.iter().zip(values).filter_map(|(&a, v)| if let Folded::Int(k) = v { Some((a, *k)) } else { None }).collect();
    let mut folded = false;
    let mut out = Vec::with_capacity(br.dest_operands.len());
    for &operand in &br.dest_operands {
        let mut v = operand;
        // 条件已定的 select 换成选中的那个
        while let Some(x) = ssa.value(v).defining::<llvm::SelectOp>().filter(|_| ssa.value(v).block() == Some(b)) {
            let Some(c) = eval(ssa, x.condition, &env, b, 8) else { break };
            v = if c & 1 == 1 { x.true_value } else { x.false_value };
            folded = true;
        }
        out.push(if let Some(i) = args.iter().position(|&a| a == v) {
            values[i]
        } else if let Some(k) = ssa.const_u64(v) {
            Folded::Int(k)
        } else if ssa.value(v).block() != Some(b) {
            Folded::Value(v)
        } else {
            folded = true;
            Folded::Int(eval(ssa, v, &env, b, 8)?)
        });
    }
    Some((br.dest, out, folded))
}

/// 传给块 `b` 的值做成 SSA 值，常量建在 `at`
fn materialize(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, b: BlockId, values: &[Folded], at: At) -> Vec<ValueId> {
    let ctx = cx.ctx();
    let args = ssa.block(b).args().to_vec();
    let mut b = Build::new(ssa, cx.dialects());
    let make = |(a, v): (ValueId, &Folded)| match *v {
        Folded::Value(v) => v,
        Folded::Int(k) => {
            let res = b.ssa.value(a).ty();
            let k = ctx.scalar_int_width(res).map_or(k as i64, |w| sext(k, w));
            b.value(&llvm::ConstantOp { value: ctx.integer(i128::from(k), res), res, ..Default::default() }, at)
        }
    };
    args.into_iter().zip(values).map(make).collect()
}

/// 返回块 `b` 的块参数是 `values` 时：有 `select` 的条件定了，剩下折不掉的运算不超过 [`MAX_DUP`] 条
fn settles_select(ssa: &StaticSingleAssignment<'_>, b: BlockId, values: &[Folded]) -> bool {
    let block = ssa.block(b);
    let env: Vec<(ValueId, u64)> = block.args().iter().zip(values).filter_map(|(&a, v)| if let Folded::Int(k) = v { Some((a, *k)) } else { None }).collect();
    let (mut settled, mut left) = (false, 0);
    for o in block.ops().filter(|&o| !ssa.op(o).is::<llvm::ReturnOp>()) {
        if ssa.op(o).get::<llvm::SelectOp>().is_some_and(|x| eval(ssa, x.condition, &env, b, 8).is_some()) {
            settled = true;
        } else if ssa.op(o).results().iter().any(|&v| eval(ssa, v, &env, b, 8).is_none()) {
            left += 1;
        }
    }
    settled && left <= MAX_DUP
}

/// 复制返回块 `b`，块参数换成 `values`（折得掉的运算留给之后的 instcombine）
fn copy_return(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, r: RegionId, b: BlockId, values: &[Folded]) -> BlockId {
    let copy = ssa.region_mut(r).add_block();
    let incoming = materialize(cx, ssa, b, values, At::End(copy));
    let mut map = Mapping::new();
    for (a, v) in ssa.block(b).args().to_vec().into_iter().zip(incoming) {
        map.map_value(a, v);
    }
    for o in ssa.block(b).ops().collect::<Vec<_>>() {
        let c = ssa.op_mut(o).clone_op(&mut map);
        ssa.op_mut(c).insert(At::End(copy));
    }
    copy
}

impl<E: Executor + Sync> Pass<E> for JumpThreading {
    fn name(&self) -> &str {
        "llvm-jump-threading"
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
        for r in ssa.op(op).regions().to_vec() {
            self.thread_known(ssa, r);
            for _ in 0..MAX_THREADS {
                if !self.thread_one(cx, ssa, r) {
                    break;
                }
            }
            self.forward_folded(cx, ssa, r);
        }
        Ok(())
    }
}

impl JumpThreading {
    /// 入边上条件已定的块直接跳过（见模块说明的第二种形状）。一遍做完：只改前驱的去向，不复制、不删块，
    /// 事实按改之前的控制流图取——跳过的块不定义块外用到的值，每条走得到的路只是少经过几个这样的块，原来成立的条件照样成立
    fn thread_known(&self, ssa: &mut StaticSingleAssignment<'_>, r: RegionId) {
        let ctx = &ssa.ctx().clone();
        let Some(cfg) = Cfg::new(ssa, r) else { return };
        let headers: Vec<usize> = loops(&cfg).iter().map(|l| l.header).collect();
        // 能跳过的块：没有块参数，只有结果不出块的纯运算，末尾是两个去向不同的 cond_br（不是循环头、不跳回自己）
        let skippable = |ssa: &StaticSingleAssignment<'_>, bi: usize| -> Option<llvm::CondBrOp> {
            let b = cfg.blocks[bi];
            let term = ssa.block(b).last_op()?;
            let cb = ssa.op(term).get::<llvm::CondBrOp>()?;
            let inside = |o: OpId| o == term || (cheap(ssa, o) && ssa.op(o).results().iter().all(|&v| ssa.value(v).uses().iter().all(|u| ssa.op(u.op).parent_block() == Some(b))));
            let ok = bi != 0
                && !headers.contains(&bi)
                && ssa.block(b).args().is_empty()
                && cb.true_dest != cb.false_dest
                && cb.true_dest != b
                && cb.false_dest != b
                && ssa.block(b).len() <= MAX_DUP + 1
                && ssa.block(b).ops().all(inside);
            ok.then_some(cb)
        };
        for bi in 1..cfg.blocks.len() {
            if !cfg.reachable(bi) || skippable(ssa, bi).is_none() {
                continue;
            }
            let b = cfg.blocks[bi];
            for &pi in &cfg.preds[bi] {
                if pi == bi || !cfg.reachable(pi) {
                    continue;
                }
                let Some(pt) = ssa.block(cfg.blocks[pi]).last_op() else { continue };
                if !ssa.op(pt).is::<llvm::BrOp>() && !ssa.op(pt).is::<llvm::CondBrOp>() {
                    continue;
                }
                let Some(h) = self.branches.get(ctx.sym_str(ssa.op(pt).data().name())) else { continue };
                let slots: Vec<usize> = ssa.op(pt).successors().iter().enumerate().filter(|&(_, &x)| x == b).map(|(i, _)| i).collect();
                for slot in slots {
                    let facts = edge_facts(ssa, &cfg, pi, pt, slot);
                    if facts.is_empty() {
                        continue;
                    }
                    // 顺着已定的条件往下走，停在第一个定不下的块
                    let (mut at, mut operands) = (bi, None);
                    for _ in 0..MAX_HOPS {
                        let Some(cb) = skippable(ssa, at) else { break };
                        let Some(taken) = known(ssa, cb.condition, &facts) else { break };
                        let (s, ops) = if taken { (cb.true_dest, cb.true_dest_operands) } else { (cb.false_dest, cb.false_dest_operands) };
                        // 不进循环头、不添回边（同第一种形状）
                        let Some(si) = cfg.index(s).filter(|&si| si != pi && !headers.contains(&si) && !cfg.dominates(si, pi)) else { break };
                        (at, operands) = (si, Some(ops));
                    }
                    if let Some(ops) = operands {
                        h.set_operands(ssa, pt, slot, ops);
                        ssa.op_mut(pt).set_successor(slot, cfg.blocks[at]);
                    }
                }
            }
        }
    }

    /// 入边上的常量把块里的运算全折掉时，入边直接带着结果去它的后继（见模块说明的第三种形状）。一遍做完：只改前驱的去向，
    /// 不复制、不删块；每条入边每过一个块只看它那至多 [`MAX_DUP_TOTAL`] 条运算
    fn forward_folded(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, r: RegionId) {
        let ctx = cx.ctx();
        let Some(cfg) = Cfg::new(ssa, r) else { return };
        let headers: IdSet<BlockId> = loops(&cfg).iter().map(|l| cfg.blocks[l.header]).collect();
        // 能越过的块（不是入口、不是循环头，后继也不是：不改循环的入边和回边）
        let skippable: IdSet<BlockId> = (1..cfg.blocks.len())
            .map(|i| cfg.blocks[i])
            .filter(|&b| {
                let Some(term) = ssa.block(b).last_op() else { return false };
                let inside = |o: OpId| o == term || (cheap(ssa, o) && ssa.op(o).results().iter().all(|&v| ssa.value(v).uses().iter().all(|u| ssa.op(u.op).parent_block() == Some(b))));
                let args_inside = || ssa.block(b).args().iter().all(|&a| ssa.value(a).uses().iter().all(|u| ssa.op(u.op).parent_block() == Some(b)));
                !headers.contains(&b)
                    && ssa.op(term).is::<llvm::BrOp>()
                    && !headers.contains(&ssa.op(term).successors()[0])
                    && !ssa.block(b).args().is_empty()
                    && ssa.block(b).len() <= MAX_DUP_TOTAL + 1
                    && args_inside()
                    && ssa.block(b).ops().all(inside)
            })
            .collect();
        // 能按入边复制的返回块（没有后继，里面的值不会在块外用）
        let returns: IdSet<BlockId> = (1..cfg.blocks.len())
            .map(|i| cfg.blocks[i])
            .filter(|&b| {
                let block = ssa.block(b);
                block.last_op().is_some_and(|t| ssa.op(t).is::<llvm::ReturnOp>())
                    && !block.args().is_empty()
                    && block.len() <= MAX_DUP_TOTAL + 1
                    && block.ops().all(|o| cheap(ssa, o) || ssa.op(o).is::<llvm::InsertValueOp>() || ssa.op(o).is::<llvm::ReturnOp>())
            })
            .collect();
        let mut copies: BTreeMap<(BlockId, Vec<Folded>), BlockId> = BTreeMap::new();
        for (bi, &b) in cfg.blocks.iter().enumerate().filter(|(_, b)| skippable.contains(b) || returns.contains(b)) {
            for &pi in cfg.preds[bi].iter().filter(|&&pi| cfg.reachable(pi)) {
                let Some(pt) = ssa.block(cfg.blocks[pi]).last_op() else { continue };
                if !ssa.op(pt).is::<llvm::BrOp>() && !ssa.op(pt).is::<llvm::CondBrOp>() {
                    continue;
                }
                let Some(h) = self.branches.get(ctx.sym_str(ssa.op(pt).data().name())) else { continue };
                for slot in 0..ssa.op(pt).successors().len() {
                    // 前面的块可能已经把这条边改走了
                    if ssa.op(pt).successors()[slot] != b {
                        continue;
                    }
                    let Some(incoming) = h.operands(ssa, pt, slot) else { continue };
                    let mut values: Vec<Folded> = incoming.iter().map(|&v| ssa.const_u64(v).map_or(Folded::Value(v), Folded::Int)).collect();
                    let (mut at, mut done) = (b, None);
                    for _ in 0..MAX_HOPS {
                        if !skippable.contains(&at) {
                            break;
                        }
                        let Some((next, out, folded)) = forwarded(ssa, at, &values) else { break };
                        (at, values) = (next, out);
                        // 只在真折掉了运算的地方停：单纯转手的块留给 simplify-cfg
                        if folded {
                            done = Some((at, values.clone()));
                        }
                    }
                    let (dest, operands) = if returns.contains(&at) && settles_select(ssa, at, &values) {
                        let copy = *copies.entry((at, values)).or_insert_with_key(|(b, values)| copy_return(cx, ssa, r, *b, values));
                        (copy, Vec::new())
                    } else if let Some((dest, values)) = done {
                        (dest, materialize(cx, ssa, dest, &values, At::Before(pt)))
                    } else {
                        continue;
                    };
                    h.set_operands(ssa, pt, slot, operands);
                    ssa.op_mut(pt).set_successor(slot, dest);
                }
            }
        }
    }

    /// 找一处能做的做掉；做了返回真
    fn thread_one(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, r: RegionId) -> bool {
        let ctx = cx.ctx();
        let Some(cfg) = Cfg::new(ssa, r) else { return false };
        // 不穿过循环头（同 LLVM JumpThreading 的 LoopHeaders）：进循环的前驱传常量初值时会复制循环头、剥出一圈，
        // 循环形状坏了展开 / 向量化就认不出（ops::matmul4 的读 19 → 62）
        let headers: Vec<usize> = loops(&cfg).iter().map(|l| l.header).collect();
        for bi in 1..cfg.blocks.len() {
            if !cfg.reachable(bi) || headers.contains(&bi) {
                continue;
            }
            let b = cfg.blocks[bi];
            let Some(term) = ssa.block(b).last_op() else { continue };
            let Some(cb) = ssa.op(term).get::<llvm::CondBrOp>() else { continue };
            if cb.true_dest == cb.false_dest || cb.true_dest == b || cb.false_dest == b {
                continue;
            }
            let ops: Vec<OpId> = ssa.block(b).ops().filter(|&o| o != term).collect();
            // 复制上限只计代入常量后折不成常量的运算（同 LLVM 的代价估计扣掉会折掉的指令），总数另设上限 MAX_DUP_TOTAL——
            // hex decode 里 GenericShunt 的 Option<Result<u8>> 判别值合流块十来条运算，判别值传常量时几乎全部折掉。
            // 两块穿透时 B 里允许读写；单块穿透仍只认纯运算（见下面 eval 前的判断）
            // lifetime.start / end 也算（复制到每条路径上各执行一次，语义不变）——hashbrown
            // entry() 的 RustcEntry 合流块里有 lifetime.end，判别值是常量却不穿，表的地址经块参数 / ptrtoint 流走，SROA 拆不开
            // HashMap，插入循环每圈从栈上重读表的字段（map 1.22×）
            let marker = |o: OpId| ssa.op(o).is::<llvm::LifetimeStartOp>() || ssa.op(o).is::<llvm::LifetimeEndOp>();
            if ops.len() > MAX_DUP_TOTAL || !ops.iter().all(|&o| dupable(ssa, o) || marker(o)) {
                continue;
            }
            let b_pure = ops.iter().all(|&o| cheap(ssa, o) || marker(o));
            let args: Vec<ValueId> = ssa.block(b).args().to_vec();
            if args.is_empty() {
                continue;
            }
            // 前驱也可以是 cond_br / switch 的某一条边（逐个槽位穿），条件是 `块参数 == x`、
            // 这条边传进来的正是 x 时直接定（不要求常量）——inflate::core::decompress 回拷的三路汇合：只有一条边传进来的判别值
            // 等于比较的那个值，走到 memmove，那条路上长度是常量 4
            for &pi in &cfg.preds[bi] {
                let p = cfg.blocks[pi];
                let Some(pt) = ssa.block(p).last_op() else { continue };
                let is_br = ssa.op(pt).is::<llvm::BrOp>();
                // 边模式只认 cond_br 的边，前驱不能是 B 自己（自环边：复制的块又用 B 里的值，修补不对，libm 寄存器分配
                // 报 EntryLivein）
                if !is_br && !(ssa.op(pt).is::<llvm::CondBrOp>() && p != b) {
                    continue;
                }
                let Some(h) = self.branches.get(ctx.sym_str(ssa.op(pt).data().name())) else { continue };
                let slots: Vec<usize> = ssa.op(pt).successors().iter().enumerate().filter(|&(_, &x)| x == b).map(|(i, _)| i).collect();
                for slot in slots {
                let Some(incoming) = h.operands(ssa, pt, slot) else { continue };
                if incoming.len() != args.len() {
                    continue;
                }
                let env: Vec<(ValueId, u64)> = args.iter().zip(&incoming).filter_map(|(&a, &v)| Some((a, ssa.const_u64(v)?))).collect();
                let idc = ident_cmp(ssa, cb.condition, &args, &incoming);
                if env.is_empty() && idc.is_none() {
                    continue;
                }
                let Some(c) = eval(ssa, cb.condition, &env, b, 8).or(idc) else {
                    if !is_br {
                        continue;
                    }
                    // 穿过两个块（同 LLVM threadThroughTwoBasicBlocks）：B 的分支与块参数无关、一边是
                    // 直接 unreachable 的块（越界 / 溢出的 panic），另一边 C 只有 B 一个前驱、C 的分支由 B 的块参数定——hex decode
                    // 的判别值合流块后面先查一次 enumerate 计数溢出、再判判别值
                    if self.thread_two(cx, ssa, r, &cfg, &headers, (p, pt, pi), b, &cb, &args, &incoming, &ops, &env) {
                        return true;
                    }
                    continue;
                };
                if !b_pure {
                    continue;
                }
                let left = ops.iter().filter(|&&o| ssa.op(o).results().iter().any(|&v| eval(ssa, v, &env, b, 8).is_none())).count();
                if left > MAX_DUP {
                    continue;
                }
                let (s, t, s_ops) = if c & 1 == 1 { (cb.true_dest, cb.false_dest, cb.true_dest_operands.clone()) } else { (cb.false_dest, cb.true_dest, cb.false_dest_operands.clone()) };
                let Some(si) = cfg.index(s) else { continue };
                if s == t || cfg.dominates(si, pi) {
                    continue;
                }
                let _ = t;
                self.rewrite(cx, ssa, r, (p, pt, slot), b, s, &s_ops, &args, &incoming, &ops);
                return true;
                }
            }
        }
        false
    }

    /// 两块穿透：见 [`Self::thread_one`] 里的说明；做了返回真
    #[allow(clippy::too_many_arguments)]
    fn thread_two(
        &self,
        cx: PassCx<'_>,
        ssa: &mut StaticSingleAssignment<'_>,
        r: RegionId,
        cfg: &Cfg,
        headers: &[usize],
        (p, pt, pi): (BlockId, OpId, usize),
        b: BlockId,
        cb: &llvm::CondBrOp,
        args: &[ValueId],
        incoming: &[ValueId],
        b_ops: &[OpId],
        env: &[(ValueId, u64)],
    ) -> bool {
        let ctx = cx.ctx();
        let cold = |x: BlockId| ssa.block(x).last_op().is_some_and(|t| ssa.op(t).is::<llvm::UnreachableOp>()) && ssa.block(x).len() <= 3;
        let (c, c_ops_in, cold_side) = if cold(cb.true_dest) && !cold(cb.false_dest) {
            (cb.false_dest, &cb.false_dest_operands, true)
        } else if cold(cb.false_dest) && !cold(cb.true_dest) {
            (cb.true_dest, &cb.true_dest_operands, false)
        } else {
            return false;
        };
        let _ = cold_side;
        let Some(ci) = cfg.index(c) else { return false };
        if !c_ops_in.is_empty() || cfg.preds[ci] != [cfg.index(b).unwrap_or(usize::MAX)] || headers.contains(&ci) || c == b {
            return false;
        }
        let Some(ct) = ssa.block(c).last_op() else { return false };
        let Some(ccb) = ssa.op(ct).get::<llvm::CondBrOp>() else { return false };
        let c_ops: Vec<OpId> = ssa.block(c).ops().filter(|&o| o != ct).collect();
        if c_ops.len() + b_ops.len() > MAX_DUP_TOTAL || !c_ops.iter().all(|&o| dupable(ssa, o)) || ccb.true_dest == ccb.false_dest {
            return false;
        }
        let Some(k) = eval_in(ssa, ccb.condition, env, &[b, c], 8) else { return false };
        let left = b_ops.iter().chain(&c_ops).filter(|&&o| ssa.op(o).results().iter().any(|&v| eval_in(ssa, v, env, &[b, c], 8).is_none())).count();
        if left > MAX_DUP {
            return false;
        }
        let (s, s_ops) = if k & 1 == 1 { (ccb.true_dest, ccb.true_dest_operands.clone()) } else { (ccb.false_dest, ccb.false_dest_operands.clone()) };
        // S 可以支配 P（S 是循环头、这条路回到循环开头：多出一条回边，SSA 修补照样处理环）
        if s == c || s == b || cfg.index(s).is_none() {
            return false;
        }
        let _ = pi;
        // B、C 里定义、在两块外有用处的值
        let outside = |ssa: &StaticSingleAssignment<'_>, defs: Vec<ValueId>| -> Vec<(ValueId, Vec<mlircontext::Use>)> {
            defs.into_iter()
                .map(|x| (x, ssa.value(x).uses().iter().filter(|u| { let q = block_in(ssa, u.op, r); q != Some(b) && q != Some(c) }).cloned().collect::<Vec<_>>()))
                .filter(|(_, us)| !us.is_empty())
                .collect()
        };
        let b_defs: Vec<ValueId> = args.iter().copied().chain(b_ops.iter().flat_map(|&o| ssa.op(o).results().to_vec())).collect();
        let c_defs: Vec<ValueId> = c_ops.iter().flat_map(|&o| ssa.op(o).results().to_vec()).collect();
        let (bo, co) = (outside(ssa, b_defs), outside(ssa, c_defs));
        // 复制：nb = B 的运算 + B 的分支（C 一侧改到 nc），nc = C 的运算 + 直接跳 S
        let nb = ssa.region_mut(r).add_block();
        let nc = ssa.region_mut(r).add_block();
        let mut map = Mapping::new();
        for (&a, &v) in args.iter().zip(incoming) {
            map.map_value(a, v);
        }
        for &o in b_ops {
            let cl = ssa.op_mut(o).clone_op(&mut map);
            ssa.op_mut(cl).insert(At::End(nb));
        }
        map.map_block(c, nc);
        let bt = ssa.block(b).last_op().expect("B ends in cond_br");
        let tcl = ssa.op_mut(bt).clone_op(&mut map);
        ssa.op_mut(tcl).insert(At::End(nb));
        for &o in &c_ops {
            let cl = ssa.op_mut(o).clone_op(&mut map);
            ssa.op_mut(cl).insert(At::End(nc));
        }
        let dest_operands: Vec<ValueId> = s_ops.iter().map(|&v| map.value(v)).collect();
        Build::new(ssa, cx.dialects()).op(&llvm::BrOp { dest: s, dest_operands, ..Default::default() }, At::End(nc));
        let h = self.branches.get(ctx.sym_str(ssa.op(pt).data().name())).expect("llvm.br is a branch");
        h.set_operands(ssa, pt, 0, Vec::new());
        ssa.op_mut(pt).set_successor(0, nb);
        let _ = p;
        // SSA 修补
        let Some(cfg2) = Cfg::new(ssa, r) else { return true };
        for (defs, db, cb_) in [(bo, b, nb), (co, c, nc)] {
            let (Some(di), Some(ni)) = (cfg2.index(db), cfg2.index(cb_)) else { continue };
            for (x, _) in defs {
                let mut up = Updater { cfg: &cfg2, branches: &self.branches, cx, b: di, nb: ni, x, xc: map.value(x), memo: IdMap::default(), poison: None };
                let mut kept = Vec::new();
                while let Some(u) = current_uses(ssa, x, r, &[b, c, nb, nc]).into_iter().find(|u| !kept.contains(&u.op)) {
                    let Some(ub) = block_in(ssa, u.op, r).and_then(|q| cfg2.index(q)) else {
                        kept.push(u.op);
                        continue;
                    };
                    let v = up.value_in(ssa, ub);
                    replace_in(ssa, u.op, x, v);
                    if v == x {
                        kept.push(u.op);
                    }
                }
            }
        }
        true
    }

    /// 改写：给 P 复制一份 B（块参数换成 P 传的值），末尾直接跳 S；P 改跳到复制的块。之后 B 里定义的每个值有两个定义
    /// （B 里的原值、复制块里的值），在 B 外的用处按到达的定义重写（同 LLVM SSAUpdater：多前驱的块加块参数接各前驱的值）
    #[allow(clippy::too_many_arguments)]
    fn rewrite(
        &self,
        cx: PassCx<'_>,
        ssa: &mut StaticSingleAssignment<'_>,
        r: RegionId,
        (_p, pt, slot): (BlockId, OpId, usize),
        b: BlockId,
        s: BlockId,
        s_ops: &[ValueId],
        args: &[ValueId],
        incoming: &[ValueId],
        ops: &[OpId],
    ) {
        let ctx = cx.ctx();
        // B 里定义、在 B 外有用处的值，和这些用处（先记下：之后加的块参数实参也是用处）
        let defined: Vec<ValueId> = args.iter().copied().chain(ops.iter().flat_map(|&o| ssa.op(o).results().to_vec())).collect();
        let outside: Vec<(ValueId, Vec<mlircontext::Use>)> = defined
            .iter()
            .map(|&x| (x, ssa.value(x).uses().iter().filter(|u| block_in(ssa, u.op, r) != Some(b)).cloned().collect::<Vec<_>>()))
            .filter(|(_, us)| !us.is_empty())
            .collect();
        // 1. 复制 B 给 P
        let nb = ssa.region_mut(r).add_block();
        let mut map = Mapping::new();
        for (&a, &v) in args.iter().zip(incoming) {
            map.map_value(a, v);
        }
        for &o in ops {
            let c = ssa.op_mut(o).clone_op(&mut map);
            ssa.op_mut(c).insert(At::End(nb));
        }
        let dest_operands: Vec<ValueId> = s_ops.iter().map(|&v| map.value(v)).collect();
        Build::new(ssa, cx.dialects()).op(&llvm::BrOp { dest: s, dest_operands, ..Default::default() }, At::End(nb));
        // 2. P 改跳复制的块
        let h = self.branches.get(ctx.sym_str(ssa.op(pt).data().name())).expect("llvm.br is a branch");
        h.set_operands(ssa, pt, slot, Vec::new());
        ssa.op_mut(pt).set_successor(slot, nb);
        // 3. SSA 修补
        let Some(cfg) = Cfg::new(ssa, r) else { return };
        let (Some(bi), Some(ni)) = (cfg.index(b), cfg.index(nb)) else { return };
        for (x, _) in outside {
            let mut up = Updater { cfg: &cfg, branches: &self.branches, cx, b: bi, nb: ni, x, xc: map.value(x), memo: IdMap::default(), poison: None };
            let mut kept = Vec::new();
            while let Some(u) = current_uses(ssa, x, r, &[b, nb]).into_iter().find(|u| !kept.contains(&u.op)) {
                let Some(ub) = block_in(ssa, u.op, r).and_then(|q| cfg.index(q)) else {
                    kept.push(u.op);
                    continue;
                };
                let v = up.value_in(ssa, ub);
                replace_in(ssa, u.op, x, v);
                if v == x {
                    kept.push(u.op);
                }
            }
        }
    }
}

/// `x` 现在的用处（不在 `skip` 的块里）。修补时现取：事先记下的用处下标会过时——给合流块加块参数时往前驱的 cond_br
/// 追加实参，排在后面的另一个后继的实参下标整体后移，按旧下标改会改错位置、真正的用处留着原值（regex-syntax
/// StrSearcher::next_match，可达块用着穿成不可达的块的参数）。加块参数时追加的原值 `x` 只出现在 B 的终结符里（在 skip 里）
fn current_uses(ssa: &StaticSingleAssignment<'_>, x: ValueId, r: RegionId, skip: &[BlockId]) -> Vec<mlircontext::Use> {
    ssa.value(x).uses().iter().filter(|u| block_in(ssa, u.op, r).is_some_and(|q| !skip.contains(&q))).cloned().collect()
}

/// op `o` 里现在还是 `x` 的操作数都换成 `v`（按现取的下标：算 `v` 时可能刚往 `o` 追加过实参）
fn replace_in(ssa: &mut StaticSingleAssignment<'_>, o: OpId, x: ValueId, v: ValueId) {
    let at: Vec<usize> = ssa.op(o).operands().iter().enumerate().filter(|&(_, &y)| y == x).map(|(i, _)| i).collect();
    for i in at {
        ssa.op_mut(o).set_operand(i, v);
    }
}

/// 一个值在两个定义（B 里的原值 `x`、复制块里的 `xc`）下的 SSA 修补
struct Updater<'u> {
    cfg: &'u Cfg,
    branches: &'u BranchTable,
    cx: PassCx<'u>,
    b: usize,
    nb: usize,
    x: ValueId,
    xc: ValueId,
    /// 块入口的值
    memo: IdMap<usize, ValueId>,
    /// 两个定义都到不了的地方（函数入口）用的 poison（建在入口块开头，支配一切）
    poison: Option<ValueId>,
}

impl Updater<'_> {
    /// 块 `q` 末尾的值，是两个定义之一时
    fn defined(&self, q: usize) -> Option<ValueId> {
        if q == self.b {
            Some(self.x)
        } else {
            (q == self.nb).then_some(self.xc)
        }
    }

    /// 块 `u` 入口的值；多个前驱汇合的块加块参数，接各前驱末尾的值
    fn value_in(&mut self, ssa: &mut StaticSingleAssignment<'_>, u: usize) -> ValueId {
        let ctx = &ssa.ctx().clone();
        // 还没接上值的入边（汇合块，前驱），后进先出
        let mut edges = Vec::new();
        let value = self.reaching(ssa, u, &mut edges);
        while let Some((u, q)) = edges.pop() {
            let v = match self.defined(q) {
                Some(v) => v,
                None => self.reaching(ssa, q, &mut edges),
            };
            let (ub, qb) = (self.cfg.blocks[u], self.cfg.blocks[q]);
            let Some(term) = ssa.block(qb).last_op() else { continue };
            let Some(h) = self.branches.get(ctx.sym_str(ssa.op(term).data().name())) else { continue };
            let slots: Vec<usize> = ssa.op(term).successors().iter().enumerate().filter(|&(_, &x)| x == ub).map(|(i, _)| i).collect();
            for i in slots {
                let mut ins = h.operands(ssa, term, i).unwrap_or_default();
                ins.push(v);
                h.set_operands(ssa, term, i, ins);
            }
        }
        value
    }

    /// 到达块 `u` 入口的值：只有一个前驱就往上走，直到碰到定义、已知的块、函数入口或汇合块。汇合块在这里加块参数
    /// （先登记，环上不重复加），它的各条入边放进 `edges`
    fn reaching(&mut self, ssa: &mut StaticSingleAssignment<'_>, mut u: usize, edges: &mut Vec<(usize, usize)>) -> ValueId {
        let cfg = self.cfg;
        let mut passed = Vec::new();
        let v = loop {
            if let Some(&v) = self.memo.get(&u) {
                break v;
            }
            match cfg.preds[u].as_slice() {
                [] => break self.poison(ssa),
                &[q] => {
                    passed.push(u);
                    // 走过的块比函数里的还多：在一个从入口走不到的环里绕圈，给哪个值都行
                    if let Some(v) = self.defined(q).or_else(|| (passed.len() > cfg.blocks.len()).then_some(self.x)) {
                        break v;
                    }
                    u = q;
                }
                preds => {
                    let ty = ssa.value(self.x).ty();
                    let a = ssa.block_mut(cfg.blocks[u]).add_arg(ty, None);
                    self.memo.insert(u, a);
                    edges.extend(preds.iter().rev().map(|&q| (u, q)));
                    break a;
                }
            }
        };
        self.memo.extend(passed.into_iter().map(|u| (u, v)));
        v
    }

    /// 走到函数入口还没碰到 B / 复制块：这条路上两个定义都到不了（原来的用处由 B 支配，这条路走不到用处），
    /// 给 poison。原来返回 B 里的原值：B 被穿成不可达后，入口进循环头那条边上传的是它，可达块用着不可达块的
    /// 块参数（regex-syntax StrSearcher::next_match debug 构建，erase_unreachable_blocks 报错）
    fn poison(&mut self, ssa: &mut StaticSingleAssignment<'_>) -> ValueId {
        if let Some(p) = self.poison {
            return p;
        }
        let ty = ssa.value(self.x).ty();
        let entry = self.cfg.blocks[0];
        let p = Build::new(ssa, self.cx.dialects()).value(&llvm::PoisonOp { res: ty, ..Default::default() }, At::Start(entry));
        self.poison = Some(p);
        p
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::dialects::{builtin, llvm};
    use mlirformat::Dialects;

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(builtin::BuiltinDialect::all());
        ds.add(llvm::LlvmDialect::all());
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(JumpThreading::new()).run((&crate::test_exec(), PassCx::new(&ctx, &ds)), &mut ssa).unwrap();
        ds.print((&crate::test_exec(), &ctx), &ssa, false)
    }

    /// 用处离定义很远（中间几百上千个块）：穿过去之后照样在 Ok 的后继加块参数接载荷，用处不再指着合流块自己的参数
    #[test]
    fn use_far_below_the_threaded_block() {
        for n in [3, 600, 20_000] {
            let chain: alloc::string::String = (0..n).map(|i| alloc::format!("  llvm.br ^c{i}\n^c{i}:\n")).collect();
            let src = alloc::format!(
                r#"llvm.func @use(i32)
llvm.func @err()
llvm.func @f(%c: i1, %x: i32, %d: i32, %y: i32) {{
  %z = llvm.mlir.constant(0 : i32) : i32
  llvm.cond_br %c, ^bb1, ^bb2
^bb1:
  llvm.br ^bb3(%z, %x : i32, i32)
^bb2:
  llvm.br ^bb3(%d, %y : i32, i32)
^bb3(%k: i32, %v: i32):
  %ok = llvm.icmp "eq" %k, %z : i32
  llvm.cond_br %ok, ^bb4, ^bb5
^bb4:
{chain}  llvm.call @use(%v) : (i32) -> ()
  llvm.return
^bb5:
  llvm.call @err() : () -> ()
  llvm.return
}}
"#
            );
            let mut ds = Dialects::new();
            ds.add(builtin::BuiltinDialect::all());
            ds.add(llvm::LlvmDialect::all());
            let mut ctx = Context::new();
            ds.declare(&mut ctx);
            let mut cfg = ds.parse((&crate::test_exec(), &ctx), &src).unwrap();
            let mut ssa = StaticSingleAssignment::new(&mut cfg);
            let pass = || PassManager::new().add(JumpThreading::new()).run((&crate::one_thread(), PassCx::new(&ctx, &ds)), &mut ssa).unwrap();
            std::thread::scope(|s| std::thread::Builder::new().stack_size(256 << 10).spawn_scoped(s, pass).unwrap().join().unwrap());
            let f = ssa.block(ssa.cfg().top()).ops().last().unwrap();
            let blocks = ssa.region(ssa.op(f).regions()[0]).blocks().to_vec();
            let call = blocks.iter().flat_map(|&b| ssa.block(b).ops()).find(|&o| ssa.op(o).is::<llvm::CallOp>() && ssa.op(o).operands().len() == 1).unwrap();
            let arg = ssa.op(call).operands()[0];
            let mlircontext::Def::Arg(at, _) = ssa.value(arg).def() else { panic!("{n}：载荷不是块参数") };
            // 接载荷的块：有两条入边，终结符是无条件跳转（合流块 ^bb3 的是条件跳转）
            assert!(ssa.block(at).preds().len() == 2 && ssa.op(ssa.block(at).last_op().unwrap()).successors().len() == 1, "{n}：用处仍指着合流块的参数");
        }
    }

    /// `match name { "eax" => 1, "ecx" => 2, "es" => 3, _ => 0 }` 的形状：每个候选前判一次长度。长度不是 3 的那条边
    /// 越过第二个候选的长度判断直接去判 2；长度是 3 而内容不符的边直接去比第二个候选，再不符就越过长度 2 的判断到缺省
    #[test]
    fn threads_known_length() {
        let got = run(r#"llvm.func @same(i64) -> i1
llvm.func @f(%len: i64) -> i32 {
  %c3 = llvm.mlir.constant(3 : i64) : i64
  %c2 = llvm.mlir.constant(2 : i64) : i64
  %r0 = llvm.mlir.constant(0 : i32) : i32
  %r1 = llvm.mlir.constant(1 : i32) : i32
  %r2 = llvm.mlir.constant(2 : i32) : i32
  %r3 = llvm.mlir.constant(3 : i32) : i32
  %a = llvm.icmp "eq" %len, %c3 : i64
  llvm.cond_br %a, ^eax, ^n1
^eax:
  %m1 = llvm.call @same(%c3) : (i64) -> i1
  llvm.cond_br %m1, ^out(%r1 : i32), ^n1
^n1:
  %b = llvm.icmp "eq" %len, %c3 : i64
  llvm.cond_br %b, ^ecx, ^n2
^ecx:
  %m2 = llvm.call @same(%c3) : (i64) -> i1
  llvm.cond_br %m2, ^out(%r2 : i32), ^n2
^n2:
  %c = llvm.icmp "ne" %len, %c2 : i64
  llvm.cond_br %c, ^out(%r0 : i32), ^es
^es:
  %m3 = llvm.call @same(%c2) : (i64) -> i1
  llvm.cond_br %m3, ^out(%r3 : i32), ^out(%r0 : i32)
^out(%r: i32):
  llvm.return %r : i32
}
"#);
        let block = |label: &str| got.split("\n^").find(|x| x.starts_with(label)).map(String::from).unwrap_or_default();
        // 入口：长度不是 3 → 直接到判 2 的块（^bb4），不再经过 ^bb2
        assert!(got.contains("llvm.cond_br %6, ^bb1, ^bb4"), "{got}");
        // 第一个候选内容不符 → 直接比第二个候选（^bb3）
        assert!(block("bb1").contains("^bb6(%3 : i32), ^bb3"), "{got}");
        // 第二个候选内容不符：长度是 3，`ne 2` 为真 → 直接到缺省值
        assert!(block("bb3").contains("^bb6(%4 : i32), ^bb6(%2 : i32)"), "{got}");
        // 第二个候选的长度判断没有入边了；判 2 的块只剩入口一条入边还定不下，照旧
        assert!(block("bb2").starts_with("bb2:  // no predecessors") && block("bb4").contains("llvm.cond_br %10, ^bb6(%2 : i32), ^bb5"), "{got}");
    }

    /// 定不下的不动：比的是别的值、比的常量不同而只知道不等、块里的运算块外还用、块有副作用
    #[test]
    fn unknown_conditions_kept() {
        let src = r#"llvm.func @side()
llvm.func @f(%len: i64, %other: i64) -> i32 {
  %c3 = llvm.mlir.constant(3 : i64) : i64
  %c2 = llvm.mlir.constant(2 : i64) : i64
  %r0 = llvm.mlir.constant(0 : i32) : i32
  %r1 = llvm.mlir.constant(1 : i32) : i32
  %a = llvm.icmp "eq" %len, %c3 : i64
  llvm.cond_br %a, ^out(%r1 : i32), ^n1
^n1:
  %b = llvm.icmp "eq" %other, %c3 : i64
  llvm.cond_br %b, ^out(%r1 : i32), ^n2
^n2:
  %c = llvm.icmp "eq" %len, %c2 : i64
  llvm.cond_br %c, ^out(%r1 : i32), ^n3
^n3:
  %d = llvm.icmp "eq" %len, %c3 : i64
  %e = llvm.zext %d : i1 to i32
  llvm.cond_br %d, ^out(%r1 : i32), ^n4
^n4:
  llvm.call @side() : () -> ()
  %g = llvm.icmp "eq" %len, %c3 : i64
  llvm.cond_br %g, ^out(%r1 : i32), ^out(%e : i32)
^out(%r: i32):
  llvm.return %r : i32
}
"#;
        let got = run(src);
        for line in ["%4, ^bb5(%3 : i32), ^bb1", "%5, ^bb5(%3 : i32), ^bb2", "%6, ^bb5(%3 : i32), ^bb3", "%7, ^bb5(%3 : i32), ^bb4", "%9, ^bb5(%3 : i32), ^bb5(%8 : i32)"] {
            assert!(got.contains(&alloc::format!("llvm.cond_br {line}\n")), "{line}：{got}");
        }
    }

    /// 判别值从一层换到另一层：0 / 1 和「没有」的 2 合流后再判一次才往下传。各入边的判别值都是常量，直接带着结果到最后的块
    #[test]
    fn forwards_folded_discriminant() {
        let got = run(r#"llvm.func @f(%c: i1, %d: i1, %x: i32) -> i32 {
  %u = llvm.mlir.undef : i32
  %k0 = llvm.mlir.constant(0 : i8) : i8
  %k1 = llvm.mlir.constant(1 : i8) : i8
  %k2 = llvm.mlir.constant(2 : i8) : i8
  llvm.cond_br %c, ^m(%k2, %u : i8, i32), ^bb1
^bb1:
  llvm.cond_br %d, ^m(%k1, %x : i8, i32), ^m(%k0, %u : i8, i32)
^m(%t: i8, %v: i32):
  %none = llvm.icmp "eq" %t, %k2 : i8
  %s = llvm.select %none, %k0, %t : i1, i8
  %w = llvm.select %none, %u, %v : i1, i32
  llvm.br ^out(%s, %w : i8, i32)
^out(%r: i8, %y: i32):
  %e = llvm.zext %r : i8 to i32
  %z = llvm.add %e, %y : i32
  llvm.return %z : i32
}
"#);
        assert!(got.lines().any(|l| l.contains("^bb2(") && l.ends_with("// no predecessors")), "合流块没有入边了：{got}");
        assert_eq!(got.matches(", ^bb3(").count() + got.matches("llvm.br ^bb3(").count(), 4, "三条入边直接到最后的块，合流块自己还有一条：{got}");
        // 高位为 1 的常量按有符号写
        let wide = run("llvm.func @g(%c: i1) -> i8 {\n  %a = llvm.mlir.constant(-56 : i8) : i8\n  %b = llvm.mlir.constant(1 : i8) : i8\n  llvm.cond_br %c, ^m(%a : i8), ^m(%b : i8)\n^m(%t: i8):\n  %s = llvm.xor %t, %b : i8\n  llvm.br ^o(%s : i8)\n^o(%r: i8):\n  llvm.return %r : i8\n}\n");
        assert!(wide.contains("constant(-55 : i8)") && wide.contains("constant(0 : i8)"), "{wide}");
        assert!(got.contains(", %arg2 : i8, i32), ^bb3("), "载荷照传：{got}");
    }

    /// 返回块里的 `select` 由判别值定：判别值是常量的入边各得一份返回，传的值相同的共用；判别值不定的那条照旧
    #[test]
    fn copies_return_per_constant_edge() {
        let got = run(r#"llvm.func @f(%c: i1, %d: i1, %e: i1, %x: i32, %t: i1) -> i32 {
  %u = llvm.mlir.constant(7 : i32) : i32
  %no = llvm.mlir.constant(false) : i1
  %yes = llvm.mlir.constant(true) : i1
  llvm.cond_br %c, ^out(%no, %u : i1, i32), ^bb1
^bb1:
  llvm.cond_br %d, ^out(%yes, %x : i1, i32), ^bb2
^bb2:
  llvm.cond_br %e, ^out(%no, %u : i1, i32), ^out(%t, %x : i1, i32)
^out(%k: i1, %v: i32):
  %r = llvm.select %k, %v, %u : i1, i32
  llvm.return %r : i32
}
"#);
        assert_eq!(got.matches("llvm.return").count(), 3, "常量 false 两条边共用一份、true 一份、原来的一份：{got}");
        assert_eq!(got.matches("^bb3(").count(), 2, "只剩判别值不定的那条边进原来的返回块：{got}");
    }

    /// 不动的：入边的值不是常量；合流块的值块外还用；后继是循环头
    #[test]
    fn unfolded_forward_kept() {
        let shape = |k: &str, tail: &str| {
            alloc::format!(
                r#"llvm.func @f(%c: i1, %x: i8) -> i8 {{
  %k0 = llvm.mlir.constant(0 : i8) : i8
  %k2 = llvm.mlir.constant(2 : i8) : i8
  llvm.cond_br %c, ^m({k} : i8), ^m({k} : i8)
^m(%t: i8):
  %none = llvm.icmp "eq" %t, %k2 : i8
  %s = llvm.select %none, %k0, %t : i1, i8
  llvm.br ^out(%s : i8)
^out(%r: i8):
{tail}}}
"#
            )
        };
        let plain = "  llvm.return %r : i8\n";
        let moved = |k: &str, tail: &str| run(&shape(k, tail)).contains("// no predecessors");
        assert!(moved("%k2", plain));
        assert!(!moved("%x", plain));
        assert!(!moved("%k2", "  %a = llvm.add %r, %s : i8\n  llvm.return %a : i8\n"));
        assert!(!moved("%k2", "  llvm.cond_br %c, ^out(%r : i8), ^e\n^e:\n  llvm.return %r : i8\n"));
    }

    /// Result 式的合流：一支传常量判别值 0（Ok），合流后按判别值判；那一支直接走到 Ok 的后继，载荷由后继的新块参数接
    #[test]
    fn threads_constant_discriminant() {
        let got = run(r#"llvm.func @use(i32)
llvm.func @err()
llvm.func @f(%c: i1, %x: i32, %d: i32) {
  %z = llvm.mlir.constant(0 : i32) : i32
  llvm.cond_br %c, ^bb1, ^bb2
^bb1:
  llvm.br ^bb3(%z, %x : i32, i32)
^bb2:
  llvm.br ^bb3(%d, %x : i32, i32)
^bb3(%k: i32, %v: i32):
  %ok = llvm.icmp "eq" %k, %z : i32
  llvm.cond_br %ok, ^bb4, ^bb5
^bb4:
  llvm.call @use(%v) : (i32) -> ()
  llvm.return
^bb5:
  llvm.call @err() : () -> ()
  llvm.return
}
"#);
        // ^bb1 不再进合流块：它的复制直接跳 Ok 的后继，后继多一个块参数接载荷
        assert_eq!(got.matches("llvm.icmp \"eq\"").count(), 2, "合流块复制了一份：{got}");
        assert!(got.contains("llvm.call @use(%"), "{got}");
        assert!(!got.contains("llvm.call @use(%arg1)"), "载荷改由块参数接：{got}");
    }
}
