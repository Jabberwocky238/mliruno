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
//! Then what the loop keeps in memory is kept in a register while it runs ([`promote`]).
//! Not (yet): other reassociation.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

mod promote;
mod sink;

use super::dom::DomTree;
use super::known::known;
use super::loops::{Loop, Loops};
use super::{Context, FunctionPass};
use crate::ir::{BinOp, BlockId, Constant, Function, GepFlags, Inst, InstId, Module, Op, Type, Value};
use promote::{Edit, Ssa};
use super::effects::{call_attrs, memory_effects};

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
    // LCSSA (formLCSSAOnAllLoops): the loops of LoopInfo, each after the loops in it
    for k in lcssa_order(&dt, &loops) {
        if simple[k] {
            changed |= lcssa(f, &dt, &loops, k);
        }
    }
    let sinker = sink::Sinker {
        module: cx.module,
        layout: cx.layout,
        target: sink::Target::of(cx.module),
    };
    let promoter = promote::Promoter { module: cx.module, layout: cx.layout };
    for k in order(&dt, &loops) {
        if simple[k] {
            changed |= sinker.run(f, &dt, &loops, k);
            changed |= hoist(f, cx.module, &promoter, &dt, &loops, k);
            if promoter.run(f, &dt, &loops, k) {
                changed = true;
                // formLCSSARecursively: the loops in it first
                for j in order(&dt, &loops) {
                    if simple[j] && (j == k || within(&loops, j, k)) {
                        lcssa(f, &dt, &loops, j);
                    }
                }
            }
        }
    }
    changed
}

/// The loops in the order LLVM's loop pass manager takes them: each after the loops in it,
/// loops side by side in the order of their headers.
fn order(dt: &DomTree, loops: &Loops) -> Vec<usize> {
    nested(dt, loops, false)
}

/// The loops as LLVM's `formLCSSAOnAllLoops` takes them: those of `LoopInfo` (outermost ones in
/// the post-order of their headers, as `PopulateLoopsDFS` finds them), each after the loops in
/// it (in the order of their headers).
fn lcssa_order(dt: &DomTree, loops: &Loops) -> Vec<usize> {
    nested(dt, loops, true)
}

/// Each loop after the loops in it; loops side by side in the order of their headers, the
/// outermost ones the other way round if `outer_reversed`.
fn nested(dt: &DomTree, loops: &Loops, outer_reversed: bool) -> Vec<usize> {
    let rank = |k: usize| dt.rpo().iter().position(|&b| b == loops.all[k].header);
    let children = |p: Option<usize>| {
        let mut c: Vec<usize> = (0..loops.all.len()).filter(|&k| loops.all[k].parent == p).collect();
        c.sort_by_key(|&k| rank(k));
        if p.is_none() && outer_reversed {
            c.reverse();
        }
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

/// Whether loop `j` is in loop `k`.
fn within(loops: &Loops, j: usize, k: usize) -> bool {
    let mut p = loops.all[j].parent;
    while let Some(x) = p {
        if x == k {
            return true;
        }
        p = loops.all[x].parent;
    }
    false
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
    let mut e = Edit::new(f);
    let mut list: Vec<InstId> = Vec::new();
    for &b in &dominating {
        if loops.loop_of(b) != Some(k) {
            continue;
        }
        for &i in &e.f.block(b).insts {
            let users = e.f.users(&Value::Inst(i));
            if users.is_empty() || (users.len() == 1 && e.block_of(users[0]) == Some(b) && !e.f.is_phi(users[0])) {
                continue;
            }
            // a token is in no phi
            if e.f.inst(i).ty == Type::Token {
                continue;
            }
            list.push(i);
        }
    }
    let mut changed = false;
    let mut unused: Vec<InstId> = Vec::new();
    while let Some(i) = list.pop() {
        let Some(ib) = e.block_of(i) else { continue };
        // the uses outside the loop: (user, operand); of a phi, where its value comes from
        let mut uses: Vec<(InstId, usize)> = Vec::new();
        let mut unreachable: Vec<(InstId, usize)> = Vec::new();
        for (ub, u) in e.f.walk().collect::<Vec<_>>() {
            let inst = e.f.inst(u);
            for (n, a) in inst.args.iter().enumerate() {
                if *a != Value::Inst(i) {
                    continue;
                }
                if !dt.is_reachable(ub) {
                    unreachable.push((u, n));
                    continue;
                }
                let from = match &inst.op {
                    Op::Phi { blocks, .. } => blocks[n],
                    _ => ub,
                };
                if from != ib && !l.contains(from) {
                    uses.push((u, n));
                }
            }
        }
        let ty = e.f.inst(i).ty.clone();
        for (u, n) in unreachable {
            e.f.inst_mut(u).args[n] = Value::Const(Constant::poison(ty.clone()));
        }
        if uses.is_empty() {
            continue;
        }
        // an invoke's value is there on its normal edge only
        let from = match &e.f.inst(i).op {
            Op::Invoke { normal, .. } => *normal,
            _ => ib,
        };
        let name = e.f.inst(i).name.clone().unwrap_or_default();
        let mut ssa = Ssa::new(ty.clone(), name.clone());
        let mut added: Vec<InstId> = Vec::new();
        for &x in &exits {
            if !dt.dominates(from, x) || ssa.has(x) {
                continue;
            }
            let phi_name = e.name(&alloc::format!("{name}.lcssa"));
            let preds: Vec<BlockId> = dt.preds(x).iter().rev().copied().collect();
            let phi = e.insert(x, 0, Inst { op: Op::Phi { blocks: preds.clone(), fmf: Default::default() }, ty: ty.clone(), args: vec![Value::Inst(i); preds.len()], name: phi_name });
            // from a block outside the loop: the value there, as the other uses
            for (n, p) in preds.iter().enumerate() {
                if !l.contains(*p) {
                    uses.push((phi, n));
                }
            }
            added.push(phi);
            ssa.add(x, Value::Inst(phi));
        }
        for (u, n) in uses {
            let Some(ub) = e.block_of(u) else { continue };
            let use_block = match &e.f.inst(u).op {
                Op::Phi { blocks, .. } => blocks[n],
                _ => ub,
            };
            // in an exit: its first phi (the one made)
            if exits.contains(&use_block)
                && let Some(&front) = e.f.block(use_block).insts.first()
                && e.f.is_phi(front)
            {
                e.f.inst_mut(u).args[n] = Value::Inst(front);
                continue;
            }
            if let [one] = added[..] {
                e.f.inst_mut(u).args[n] = Value::Inst(one);
                continue;
            }
            ssa.rewrite_use(&mut e, dt, u, n);
        }
        unused.extend(added.into_iter().filter(|&p| e.f.users(&Value::Inst(p)).is_empty()));
        changed = true;
    }
    for p in unused {
        if e.f.users(&Value::Inst(p)).is_empty() {
            e.erase(p);
        }
    }
    changed
}


/// Whether an instruction may not go on to the next: it may throw (LLVM's `mayThrow`).
fn may_throw(module: &Module, f: &Function, i: InstId) -> bool {
    match &f.inst(i).op {
        Op::Call(_) | Op::Invoke { .. } => !call_attrs(module, f, i).iter().any(|a| a == "nounwind"),
        Op::Resume | Op::Unreachable => true,
        _ => false,
    }
}

fn may_write(module: &Module, f: &Function, i: InstId) -> bool {
    match &f.inst(i).op {
        Op::Store { .. } | Op::AtomicRmw { .. } | Op::CmpXchg { .. } | Op::Fence(_) | Op::VaArg => true,
        Op::Call(_) | Op::Invoke { .. } => memory_effects(&call_attrs(module, f, i)).0,
        Op::Load { volatile, atomic, .. } => *volatile || atomic.is_some(),
        _ => false,
    }
}

/// Whether `i` reads or writes memory (a MemorySSA access).
fn touches_memory(module: &Module, f: &Function, i: InstId) -> bool {
    match &f.inst(i).op {
        Op::Load { .. } | Op::Store { .. } | Op::AtomicRmw { .. } | Op::CmpXchg { .. } | Op::Fence(_) | Op::VaArg => true,
        Op::Call(_) | Op::Invoke { .. } => {
            let (w, r, _) = memory_effects(&call_attrs(module, f, i));
            w || r
        }
        _ => false,
    }
}

/// LLVM's `noConflictingReadWrites` of store `s` (in block `sb`) for hoisting, its MemorySSA
/// walk as alias queries: no other access in the loop writes what it may write, nor reads it
/// where the store does not dominate (a call that touches memory taken to).
fn no_conflicts(f: &Function, module: &Module, layout: &crate::codegen::Layout, dt: &DomTree, l: &Loop, sb: BlockId, s: InstId) -> bool {
    const UNKNOWN: u64 = 1 << 40;
    let p = &f.inst(s).args[1];
    let size = |t: &Type| layout.store_size(t).unwrap_or(UNKNOWN);
    let ps = size(&f.value_type(&f.inst(s).args[0]));
    let at = f.block(sb).insts.iter().position(|&x| x == s);
    for &b in &l.blocks {
        for (k, &x) in f.block(b).insts.iter().enumerate() {
            if x == s || !touches_memory(module, f, x) {
                continue;
            }
            let inst = f.inst(x);
            let loc = match &inst.op {
                Op::Load { .. } => Some((&inst.args[0], size(&inst.ty))),
                Op::Store { .. } => Some((&inst.args[1], size(&f.value_type(&inst.args[0])))),
                _ => None,
            };
            if loc.is_some_and(|(q, qs)| super::basicaa::alias(f, layout, p, ps, q, qs) == super::basicaa::Alias::No) {
                continue;
            }
            let dominated = if b == sb { Some(k) > at } else { dt.dominates(sb, b) };
            if may_write(module, f, x) || !dominated {
                return false;
            }
        }
    }
    true
}

/// LLVM's `canSinkOrHoistInst` of a call: one that cannot throw (nor is `convergent`), that
/// touches no memory, or only reads it when nothing in the loop writes.
fn hoistable_call(module: &Module, f: &Function, i: InstId, loop_writes: bool) -> bool {
    if !matches!(f.inst(i).op, Op::Call(_)) || may_throw(module, f, i) {
        return false;
    }
    let attrs = call_attrs(module, f, i);
    if attrs.iter().any(|a| a == "convergent") {
        return false;
    }
    let (writes, reads, _) = memory_effects(&attrs);
    !writes && (!reads || !loop_writes)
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
fn hoist(f: &mut Function, module: &Module, promoter: &promote::Promoter<'_>, dt: &DomTree, loops: &Loops, k: usize) -> bool {
    let l = &loops.all[k];
    let Some(pre) = loops.preheader(f, dt, k) else { return false };
    let mut at = blocks_of(f);
    let writes = l.blocks.iter().any(|&b| f.block(b).insts.iter().any(|&i| may_write(module, f, i)));
    let throws = l.blocks.iter().any(|&b| f.block(b).insts.iter().any(|&i| may_throw(module, f, i)));
    // a store the loop's only access to memory (`isOnlyMemoryAccess`)
    let accesses = l.blocks.iter().map(|&b| f.block(b).insts.iter().filter(|&&i| touches_memory(module, f, i)).count()).sum::<usize>();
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
            let load = matches!(&inst.op, Op::Load { volatile: false, atomic: None, .. });
            let only_store = matches!(&inst.op, Op::Store { volatile: false, atomic: None, .. })
                && invariant
                && (accesses == 1 || no_conflicts(f, module, promoter.layout, dt, l, b, i));
            let kind = speculatable(inst) || matches!(inst.op, Op::Bin(..)) || (load && invariant && !promoter.load_invalidated(f, &l.blocks, i)) || hoistable_call(module, f, i, writes) || only_store;
            let guaranteed = if b == l.header { !thrown } else { always && !throws };
            let safe = speculatable(inst) || (load && promoter.speculatable_load(f, i)) || guaranteed;
            if invariant && kind && !inst.op.is_terminator() && safe {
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
            if may_throw(module, f, i) {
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
    fn x86_gep_not_sunk() {
        check("licm", include_str!("../../tests/opt/licm/x86gep.ll"), include_str!("../../tests/opt/licm/x86gep.expected.ll"));
    }

    #[test]
    fn landing_pad_exit() {
        check("licm", include_str!("../../tests/opt/licm/landingpad.ll"), include_str!("../../tests/opt/licm/landingpad.expected.ll"));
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

    #[test]
    fn promotes() {
        check("licm", include_str!("../../tests/opt/licm/promote.ll"), include_str!("../../tests/opt/licm/promote.expected.ll"));
    }

    #[test]
    fn hoists_stores() {
        check("licm", include_str!("../../tests/opt/licm/storehoist.ll"), include_str!("../../tests/opt/licm/storehoist.expected.ll"));
    }

    #[test]
    fn hoists_loads() {
        check("licm", include_str!("../../tests/opt/licm/loads.ll"), include_str!("../../tests/opt/licm/loads.expected.ll"));
    }

    #[test]
    fn promotes_constant_pointers() {
        check("licm", include_str!("../../tests/opt/licm/constptr.ll"), include_str!("../../tests/opt/licm/constptr.expected.ll"));
    }
}
