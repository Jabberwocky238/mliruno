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
//! made so (a preheader, one latch, exits only it leads to) are looked at. Not (yet): sinking
//! into exits, promoting memory to registers, reassociation.

use alloc::vec;
use alloc::vec::Vec;

use super::dom::DomTree;
use super::loops::Loops;
use super::{Context, FunctionPass};
use crate::ir::{BinOp, BlockId, Function, Inst, InstId, Op, Value};

pub struct Licm;

impl FunctionPass for Licm {
    fn name(&self) -> &str {
        "licm"
    }

    fn run(&self, f: &mut Function, _: &Context<'_>) -> bool {
        run(f)
    }
}

pub fn run(f: &mut Function) -> bool {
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
    for (k, _) in simple.iter().enumerate().filter(|s| *s.1) {
        changed |= hoist(f, &dt, &loops, k);
    }
    changed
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
            if may_throw(f.inst(i)) {
                thrown = true;
            }
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::super::check;

    #[test]
    fn hoists() {
        check("licm", include_str!("../../tests/opt/licm/hoist.ll"), include_str!("../../tests/opt/licm/hoist.expected.ll"));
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
