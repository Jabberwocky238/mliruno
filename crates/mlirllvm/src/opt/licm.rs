//! `licm` (LLVM's `LICMPass` in its loop pass manager, after `LoopSimplify` and `LCSSA`):
//! what a loop computes the same each time round is computed once before it.
//!
//! First every loop is put in LCSSA form (LLVM's `formLCSSARecursively`): a value of the loop
//! used after it is used through a `phi` (`<name>.lcssa`) in the exit. Then, inner loops
//! first, an instruction of the loop (not of a loop in it) whose operands are defined outside
//! is moved to the end of the preheader, if it is one LLVM hoists (arithmetic, compares,
//! casts, `select`, `getelementptr`, aggregates' elements, `freeze`; a load when nothing in the
//! loop writes memory) and running it when the loop would not is harmless (it cannot be
//! undefined: no division by what may be zero) or the loop surely runs it.
//!
//! Loops are first put in `LoopSimplify` form ([`super::loopsimplify`]); then only those it
//! made so (a preheader, one latch, exits only it leads to) are looked at. An invariant index
//! of a `getelementptr` of one with variant ones is moved inward (LLVM's `hoistGEP`). Before
//! that, what is used only after the loop is computed in its exits ([`sink`]). Loops are taken
//! as LLVM's loop pass manager does: inner ones first, ones side by side in the blocks' order.
//! Not (yet): promoting memory to registers, other reassociation.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

mod sink;

use super::dom::DomTree;
use super::known::known;
use super::loops::{Loop, Loops};
use super::{Context, FunctionPass};
use crate::ir::{BinOp, BlockId, Function, GepFlags, Inst, InstId, Op, Value};

pub struct Licm;

impl FunctionPass for Licm {
    fn name(&self) -> &str {
        "licm"
    }

    fn run(&self, f: &mut Function, cx: &Context<'_>) -> bool {
        run(f, cx)
    }
}

fn run(f: &mut Function, cx: &Context<'_>) -> bool {
    if f.is_declaration() {
        return false;
    }
    let (simplified, dt, loops) = super::loopsimplify::run(f);
    if loops.all.is_empty() {
        return simplified;
    }
    let simple: Vec<bool> = (0..loops.all.len()).map(|k| loops.simple(f, &dt, k)).collect();
    let mut changed = simplified;
    // LCSSA, inner loops first
    for (k, _) in simple.iter().enumerate().filter(|s| *s.1) {
        changed |= lcssa(f, &dt, &loops, k);
    }
    let sinker = sink::Sinker {
        module: cx.module,
        layout: &cx.layout,
        target: sink::Target::of(cx.module),
    };
    for k in order(&dt, &loops) {
        if simple[k] {
            changed |= sinker.run(f, &dt, &loops, k);
            changed |= hoist(f, &dt, &loops, k);
        }
    }
    changed
}

/// The loops in the order LLVM's loop pass manager takes them: each after the loops in it,
/// loops side by side in the order of their headers.
fn order(dt: &DomTree, loops: &Loops) -> Vec<usize> {
    let rank = |k: usize| dt.rpo().iter().position(|&b| b == loops.all[k].header);
    let children = |p: Option<usize>| {
        let mut c: Vec<usize> = (0..loops.all.len()).filter(|&k| loops.all[k].parent == p).collect();
        c.sort_by_key(|&k| rank(k));
        c
    };
    let mut out = Vec::new();
    // post-order, without recursion: (loop, children pushed)
    let mut stack: Vec<(usize, bool)> = children(None).into_iter().rev().map(|k| (k, false)).collect();
    while let Some((k, done)) = stack.pop() {
        if done {
            out.push(k);
            continue;
        }
        stack.push((k, true));
        stack.extend(children(Some(k)).into_iter().rev().map(|c| (c, false)));
    }
    out
}

/// Each instruction's block.
fn blocks_of(f: &Function) -> Vec<Option<BlockId>> {
    let mut at = vec![None; f.insts.len()];
    for (b, i) in f.walk() {
        at[i.0 as usize] = Some(b);
    }
    at
}

/// LLVM's `formLCSSA` of one loop.
fn lcssa(f: &mut Function, dt: &DomTree, loops: &Loops, k: usize) -> bool {
    let l = &loops.all[k];
    let exits = loops.exits(f, k);
    if exits.is_empty() {
        return false;
    }
    // the blocks of the loop dominating an exit: up the dominator tree from the exits
    let mut dominating: Vec<BlockId> = Vec::new();
    let mut work = exits.clone();
    while let Some(b) = work.pop() {
        if b == l.header {
            continue;
        }
        let Some(d) = dt.idom(b) else { continue };
        if !l.contains(d) {
            continue;
        }
        if !dominating.contains(&d) {
            dominating.push(d);
            work.push(d);
        }
    }
    let at = blocks_of(f);
    let mut list: Vec<InstId> = Vec::new();
    for &b in &dominating {
        if loops.loop_of(b) != Some(k) {
            continue;
        }
        for &i in &f.block(b).insts {
            let users = f.users(&Value::Inst(i));
            if users.is_empty() || (users.len() == 1 && at[users[0].0 as usize] == Some(b) && !f.is_phi(users[0])) {
                continue;
            }
            list.push(i);
        }
    }
    let mut changed = false;
    let mut names = f.names();
    while let Some(i) = list.pop() {
        let ib = at[i.0 as usize].expect("in a block");
        // the uses outside the loop: (user, operand)
        let mut outside: Vec<(InstId, usize)> = Vec::new();
        for (ub, u) in f.walk().collect::<Vec<_>>() {
            let inst = f.inst(u);
            for (n, a) in inst.args.iter().enumerate() {
                if *a != Value::Inst(i) {
                    continue;
                }
                let from = match &inst.op {
                    Op::Phi { blocks, .. } => blocks[n],
                    _ => ub,
                };
                if from != ib && !l.contains(from) {
                    outside.push((u, n));
                }
            }
        }
        if outside.is_empty() {
            continue;
        }
        let mut added: Vec<(BlockId, InstId)> = Vec::new();
        for &x in &exits {
            if !dt.dominates(ib, x) {
                continue;
            }
            let base = alloc::format!("{}.lcssa", f.inst(i).name.as_deref().unwrap_or(""));
            let name = f.unique_name(&base, &mut names);
            let preds: Vec<BlockId> = dt.preds(x).iter().rev().copied().collect();
            let ty = f.inst(i).ty.clone();
            let phi = f.new_inst(Inst { op: Op::Phi { blocks: preds.clone(), fmf: Default::default() }, ty, args: vec![Value::Inst(i); preds.len()], name: Some(name) });
            f.block_mut(x).insts.insert(0, phi);
            added.push((x, phi));
        }
        // a use in an exit (or a block it dominates) takes the exit's phi
        let mut used = vec![false; added.len()];
        for (u, n) in outside {
            let at_now = f.walk().find(|&(_, x)| x == u).map(|(b, _)| b);
            let Some(ub) = at_now else { continue };
            let use_block = match &f.inst(u).op {
                Op::Phi { blocks, .. } => blocks[n],
                _ => ub,
            };
            if let Some((p, &(_, phi))) = added.iter().enumerate().find(|(_, (x, _))| dt.dominates(*x, use_block)) {
                if added.iter().any(|&(_, q)| q == u) {
                    continue;
                }
                f.inst_mut(u).args[n] = Value::Inst(phi);
                used[p] = true;
            }
        }
        for (p, &(x, phi)) in added.iter().enumerate() {
            if used[p] {
                changed = true;
            } else {
                f.remove(x, phi);
            }
        }
    }
    changed
}

/// Whether an instruction may not go on to the next (a call or invoke: it may throw or not
/// return).
fn may_throw(inst: &Inst) -> bool {
    matches!(inst.op, Op::Call(_) | Op::Invoke { .. } | Op::Resume | Op::Unreachable)
}

fn may_write(inst: &Inst) -> bool {
    match &inst.op {
        Op::Store { .. } | Op::Call(_) | Op::Invoke { .. } | Op::AtomicRmw { .. } | Op::CmpXchg { .. } | Op::Fence(_) | Op::VaArg => true,
        Op::Load { volatile, atomic, .. } => *volatile || atomic.is_some(),
        _ => false,
    }
}

/// Whether running `inst` where it would not run is harmless (LLVM's
/// `isSafeToSpeculativelyExecute`, without known bits or dereferenceability).
fn speculatable(inst: &Inst) -> bool {
    match &inst.op {
        Op::Bin(b @ (BinOp::UDiv | BinOp::URem | BinOp::SDiv | BinOp::SRem), _) => {
            let Some(c) = inst.args[1].as_const() else { return false };
            let Some((w, v)) = super::fold::int(c) else { return false };
            v != 0 && (matches!(b, BinOp::UDiv | BinOp::URem) || v != crate::ir::truncate(u128::MAX, w))
        }
        Op::Bin(..) | Op::Cast(..) | Op::Select(_) | Op::Gep { .. } | Op::ICmp(..) | Op::FCmp(..) | Op::InsertElement | Op::ExtractElement | Op::ShuffleVector(_) | Op::ExtractValue(_) | Op::InsertValue(_) | Op::Freeze | Op::FNeg(_) => true,
        _ => false,
    }
}

/// LLVM's `hoistRegion` of one loop.
fn hoist(f: &mut Function, dt: &DomTree, loops: &Loops, k: usize) -> bool {
    let l = &loops.all[k];
    let Some(pre) = loops.preheader(f, dt, k) else { return false };
    let mut at = blocks_of(f);
    let writes = l.blocks.iter().any(|&b| f.block(b).insts.iter().any(|&i| may_write(f.inst(i))));
    let throws = l.blocks.iter().any(|&b| f.block(b).insts.iter().any(|&i| may_throw(f.inst(i))));
    // the blocks every way round the loop passes: those dominating each block that leaves it
    let exiting: Vec<BlockId> = l.blocks.iter().copied().filter(|&b| f.successors(b).iter().any(|&s| !l.contains(s))).collect();
    let mut changed = false;
    let mut names = None;
    for &b in &l.blocks {
        if loops.loop_of(b) != Some(k) {
            continue;
        }
        let always = exiting.iter().all(|&e| dt.dominates(b, e)) && l.latches.iter().all(|&e| dt.dominates(b, e));
        let mut thrown = false;
        for i in f.block(b).insts.clone() {
            let inst = f.inst(i);
            let invariant = inst.args.iter().all(|a| match a {
                Value::Inst(d) => at[d.0 as usize].is_none_or(|db| !l.contains(db)),
                _ => true,
            });
            let kind = speculatable(inst) || matches!(inst.op, Op::Bin(..)) || matches!(&inst.op, Op::Load { volatile: false, atomic: None, .. } if !writes);
            let guaranteed = if b == l.header { !thrown } else { always && !throws };
            if invariant && kind && !inst.op.is_terminator() && (speculatable(inst) || guaranteed) {
                f.remove(b, i);
                let t = f.terminator(pre).expect("a terminator");
                let pos = f.block(pre).insts.iter().position(|&x| x == t).expect("in its block");
                f.block_mut(pre).insts.insert(pos, i);
                at[i.0 as usize] = Some(pre);
                changed = true;
                continue;
            }
            if hoist_gep(f, l, &mut at, pre, b, i, &mut names) {
                changed = true;
                continue;
            }
            if may_throw(f.inst(i)) {
                thrown = true;
            }
        }
    }
    changed
}

/// LLVM's `hoistGEP`: `gep (gep inv, var), inv'` as `gep (gep inv, inv'), var`, the inner one
/// before the loop (`invariant.gep`); in bounds if both were and every index is known not
/// negative.
fn hoist_gep(f: &mut Function, l: &Loop, at: &mut Vec<Option<BlockId>>, pre: BlockId, b: BlockId, i: InstId, names: &mut Option<BTreeSet<String>>) -> bool {
    let inst = f.inst(i);
    let Op::Gep { elem, flags } = &inst.op else { return false };
    if inst.args[1..].iter().all(|a| matches!(a, Value::Const(_))) {
        return false;
    }
    let Value::Inst(src) = inst.args[0] else { return false };
    let invariant = |v: &Value| match v {
        Value::Inst(d) => at[d.0 as usize].is_none_or(|db| !l.contains(db)),
        _ => true,
    };
    let s = f.inst(src);
    let Op::Gep { elem: src_elem, flags: src_flags } = &s.op else { return false };
    if at[src.0 as usize].is_none_or(|sb| !l.contains(sb)) || !invariant(&s.args[0]) || !inst.args[1..].iter().all(invariant) || s.args[1..].iter().all(invariant) {
        return false;
    }
    let uses = f.walk().map(|(_, u)| f.inst(u).args.iter().filter(|a| **a == Value::Inst(src)).count()).sum::<usize>();
    if uses != 1 {
        return false;
    }
    let non_negative = |v: &Value| known(f, v, 0).sign_bit_zero();
    let inbounds = flags.inbounds && src_flags.inbounds && s.args[1..].iter().all(non_negative) && inst.args[1..].iter().all(non_negative);
    let flags = GepFlags { inbounds, ..Default::default() };
    let (elem, src_elem) = (elem.clone(), src_elem.clone());
    let (ty, base, outer, inner) = (inst.ty.clone(), s.args[0].clone(), inst.args[1..].to_vec(), s.args[1..].to_vec());
    let names = names.get_or_insert_with(|| f.names());
    let name = f.unique_name("invariant.gep", names);
    let new_src = f.new_inst(Inst { op: Op::Gep { elem, flags }, ty: ty.clone(), args: [vec![base], outer].concat(), name: Some(name) });
    let t = f.terminator(pre).expect("a terminator");
    let pos = f.block(pre).insts.iter().position(|&x| x == t).expect("in its block");
    f.block_mut(pre).insts.insert(pos, new_src);
    let name = f.unique_name("gep", names);
    let new = f.new_inst(Inst { op: Op::Gep { elem: src_elem, flags }, ty, args: [vec![Value::Inst(new_src)], inner].concat(), name: Some(name) });
    let pos = f.block(b).insts.iter().position(|&x| x == i).expect("in its block");
    f.block_mut(b).insts.insert(pos, new);
    at.resize(f.insts.len(), None);
    at[new_src.0 as usize] = Some(pre);
    at[new.0 as usize] = Some(b);
    f.replace_all_uses(&Value::Inst(i), &Value::Inst(new));
    for (x, xb) in [(i, b), (src, at[src.0 as usize].expect("in the loop"))] {
        f.remove(xb, x);
        if let Some(n) = f.inst_mut(x).name.take() {
            names.remove(&n);
        }
        at[x.0 as usize] = None;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::check;

    #[test]
    fn hoists() {
        check("licm", include_str!("../../tests/opt/licm/hoist.ll"), include_str!("../../tests/opt/licm/hoist.expected.ll"));
    }

    #[test]
    fn hoist_gep() {
        check("licm", include_str!("../../tests/opt/licm/gep.ll"), include_str!("../../tests/opt/licm/gep.expected.ll"));
    }

    #[test]
    fn sinks() {
        check("licm", include_str!("../../tests/opt/licm/sink.ll"), include_str!("../../tests/opt/licm/sink.expected.ll"));
    }

    #[test]
    fn lcssa() {
        check("licm", include_str!("../../tests/opt/licm/lcssa.ll"), include_str!("../../tests/opt/licm/lcssa.expected.ll"));
    }

    #[test]
    fn loop_simplify() {
        check("licm", include_str!("../../tests/opt/licm/simplify.ll"), include_str!("../../tests/opt/licm/simplify.expected.ll"));
    }

    #[test]
    fn back_edges() {
        check("licm", include_str!("../../tests/opt/licm/backedge.ll"), include_str!("../../tests/opt/licm/backedge.expected.ll"));
    }
}
