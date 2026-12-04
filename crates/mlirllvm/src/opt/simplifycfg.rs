//! `simplifycfg` (LLVM's `SimplifyCFGPass` with its default options), the part of it there is:
//! blocks the entry does not reach removed; a block with no predecessor (or only itself)
//! deleted; a branch on a constant, or to one block both ways, and a `switch` on a constant or
//! whose cases all go one way, made a jump; equal `phi`s of a block made one; a block merged
//! into its only predecessor if that jumps only to it; a block of nothing but a jump folded
//! into its successor (its predecessors jump there instead), unless that makes a loop's header
//! lose its preheader.
//!
//! Not (yet): `phi`s of two arms made `select`s, speculation, hoisting and sinking, branches
//! folded into their predecessors' conditions, switch formation, `unreachable` propagated
//! into branches, returns merged.

use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

use super::simplify::removable;
use super::{Context, FunctionPass};
use crate::ir::{BlockId, Constant, Function, Inst, InstId, Op, Type, Value};

pub struct SimplifyCfg;

impl FunctionPass for SimplifyCfg {
    fn name(&self) -> &str {
        "simplifycfg"
    }

    fn run(&self, f: &mut Function, _: &Context<'_>) -> bool {
        run(f)
    }
}

/// LLVM's `simplifyFunctionCFGImpl`.
pub fn run(f: &mut Function) -> bool {
    if f.is_declaration() {
        return false;
    }
    let mut ever = remove_unreachable(f);
    ever |= tail_merge(f);
    ever |= iterate(f);
    if !ever {
        return false;
    }
    if !remove_unreachable(f) {
        return true;
    }
    loop {
        let again = iterate(f) | remove_unreachable(f);
        if !again {
            return true;
        }
    }
}

/// Each block's predecessors, once per edge, in block order ([`Function::predecessors`]): made
/// when first asked for, dropped when the edges change.
#[derive(Default)]
pub(super) struct Preds(Option<Vec<Vec<BlockId>>>);

impl Preds {
    fn of(&mut self, f: &Function, b: BlockId) -> Vec<BlockId> {
        self.0.get_or_insert_with(|| f.predecessors())[b.0 as usize].clone()
    }

    /// The one predecessor of `b`, if it has one edge in (LLVM's `getSinglePredecessor`).
    fn single(&mut self, f: &Function, b: BlockId) -> Option<BlockId> {
        match self.of(f, b)[..] {
            [p] => Some(p),
            _ => None,
        }
    }

    pub(super) fn clear(&mut self) {
        self.0 = None;
    }
}

/// The phis at the start of `b`.
pub(super) fn phis(f: &Function, b: BlockId) -> Vec<InstId> {
    f.block(b).insts.iter().copied().take_while(|&i| f.is_phi(i)).collect()
}

/// Every use of `i` becomes `v`; `i` leaves its block.
fn replace_and_erase(f: &mut Function, b: BlockId, i: InstId, v: &Value) {
    f.replace_all_uses(&Value::Inst(i), v);
    f.remove(b, i);
}

/// What `i` is replaced by when it goes but is still used: poison.
fn poison_of(f: &Function, i: InstId) -> Value {
    Value::Const(Constant::poison(f.inst(i).ty.clone()))
}

/// LLVM's `PHINode::hasConstantValue`.
fn phi_constant(f: &Function, phi: InstId) -> Option<Value> {
    let args = &f.inst(phi).args;
    let me = Value::Inst(phi);
    let mut c = args[0].clone();
    for a in &args[1..] {
        if *a != c && *a != me {
            if c != me {
                return None;
            }
            c = a.clone();
        }
    }
    Some(if c == me { poison_of(f, phi) } else { c })
}

/// LLVM's `BasicBlock::removePredecessor`: the first entry for `pred` out of each phi of `b`
/// (the last entry takes its place); a phi left with one value replaced by it.
pub(super) fn remove_predecessor(f: &mut Function, b: BlockId, pred: BlockId) {
    let ps = phis(f, b);
    let Some(&first) = ps.first() else { return };
    let n = f.inst(first).args.len();
    for phi in ps {
        let inst = f.inst_mut(phi);
        let Op::Phi { blocks, .. } = &mut inst.op else { continue };
        let Some(k) = blocks.iter().position(|&x| x == pred) else { continue };
        blocks.swap_remove(k);
        inst.args.swap_remove(k);
        if inst.args.is_empty() {
            let p = poison_of(f, phi);
            replace_and_erase(f, b, phi, &p);
            continue;
        }
        if n == 1 {
            continue;
        }
        if let Some(v) = phi_constant(f, phi) {
            replace_and_erase(f, b, phi, &v);
        }
    }
}

/// `b`'s terminator becomes `op` (with no operands but `args`).
fn set_terminator(f: &mut Function, b: BlockId, op: Op, args: Vec<Value>) {
    let t = f.terminator(b).expect("a block ends in a terminator");
    f.remove(b, t);
    f.push(b, Inst { op, ty: Type::Void, args, name: None });
}

/// Removes `v` if it is an instruction left unused that could go, and so on for its operands
/// (LLVM's `RecursivelyDeleteTriviallyDeadInstructions`).
fn delete_dead(f: &mut Function, v: &Value) {
    let mut work = vec![v.clone()];
    while let Some(v) = work.pop() {
        let Value::Inst(i) = v else { continue };
        let Some(b) = f.walk().find(|&(_, x)| x == i).map(|(b, _)| b) else { continue };
        if !f.users(&Value::Inst(i)).is_empty() || !removable(f.inst(i)) {
            continue;
        }
        let args = f.inst(i).args.clone();
        f.remove(b, i);
        work.extend(args);
    }
}

/// Deletes `b`: its successors' phis lose it, its values become poison (LLVM's
/// `DeleteDeadBlock`).
pub(super) fn delete_block(f: &mut Function, b: BlockId) {
    for s in f.successors(b) {
        remove_predecessor(f, s, b);
    }
    for i in f.block(b).insts.clone() {
        if !f.inst(i).ty.is_void() {
            let p = poison_of(f, i);
            f.replace_all_uses(&Value::Inst(i), &p);
        }
    }
    f.block_mut(b).insts.clear();
    f.layout.retain(|&x| x != b);
}

/// LLVM's `removeUnreachableBlocks` (without its rewriting of what cannot return).
fn remove_unreachable(f: &mut Function) -> bool {
    let Some(entry) = f.entry() else { return false };
    let mut seen = vec![false; f.blocks.len()];
    let mut work = vec![entry];
    seen[entry.0 as usize] = true;
    while let Some(b) = work.pop() {
        for s in f.successors(b) {
            if !core::mem::replace(&mut seen[s.0 as usize], true) {
                work.push(s);
            }
        }
    }
    let dead: Vec<BlockId> = f.layout.iter().copied().filter(|b| !seen[b.0 as usize]).collect();
    if dead.is_empty() {
        return false;
    }
    for &b in &dead {
        delete_block(f, b);
    }
    true
}

/// LLVM's `tailMergeBlocksWithSimilarFunctionTerminators`: the blocks that end in `ret` (and
/// those in `resume`) jump to one new block that does it, of phis of their operands.
fn tail_merge(f: &mut Function) -> bool {
    let mut groups: Vec<(bool, Vec<BlockId>)> = Vec::new();
    for &b in &f.layout {
        let Some(t) = f.terminator(b) else { continue };
        let inst = f.inst(t);
        let ret = match inst.op {
            Op::Ret => true,
            Op::Resume => false,
            _ => continue,
        };
        // a musttail call must stay right before its return
        let prev = f.block(b).insts.iter().rev().nth(1).map(|&i| f.inst(i));
        if prev.is_some_and(|p| matches!(&p.op, Op::Call(c) if c.tail == crate::ir::Tail::MustTail)) {
            continue;
        }
        if inst.args.iter().any(|a| f.value_type(a) == Type::Token) {
            continue;
        }
        match groups.iter_mut().find(|g| g.0 == ret) {
            Some(g) => g.1.push(b),
            None => groups.push((ret, vec![b])),
        }
    }
    let mut changed = false;
    for (ret, bs) in groups {
        if bs.len() < 2 {
            continue;
        }
        changed = true;
        let mut names = f.names();
        let base = if ret { "common.ret" } else { "common.resume" };
        let name = f.unique_name(base, &mut names);
        let common = f.new_block(Some(name.clone()));
        let at = f.layout.iter().position(|&x| x == bs[0]).unwrap_or(0);
        f.layout.insert(at, common);
        let term = f.inst(f.terminator(bs[0]).expect("a terminator")).clone();
        let mut ops = Vec::new();
        for a in &term.args {
            let ty = f.value_type(a);
            let n = f.unique_name(&alloc::format!("{name}.op"), &mut names);
            let phi = f.push(common, Inst { op: Op::Phi { blocks: Vec::new(), fmf: Default::default() }, ty, args: Vec::new(), name: Some(n) });
            ops.push(phi);
        }
        f.push(common, Inst { op: term.op.clone(), ty: Type::Void, args: ops.iter().map(|&p| Value::Inst(p)).collect(), name: None });
        for &b in &bs {
            let t = f.terminator(b).expect("a terminator");
            let args = f.inst(t).args.clone();
            for (a, &phi) in args.into_iter().zip(&ops) {
                let p = f.inst_mut(phi);
                p.args.push(a);
                if let Op::Phi { blocks, .. } = &mut p.op {
                    blocks.push(b);
                }
            }
            set_terminator(f, b, Op::Br(common), Vec::new());
        }
    }
    changed
}

/// The blocks a back edge goes to (LLVM's `FindFunctionBackedges`): loops' headers.
fn loop_headers(f: &Function) -> BTreeSet<BlockId> {
    let mut out = BTreeSet::new();
    let Some(entry) = f.entry() else { return out };
    let mut visited = vec![false; f.blocks.len()];
    let mut on_stack = vec![false; f.blocks.len()];
    let mut stack: Vec<(BlockId, Vec<BlockId>)> = vec![(entry, f.successors(entry))];
    visited[entry.0 as usize] = true;
    on_stack[entry.0 as usize] = true;
    while let Some((b, succs)) = stack.last_mut() {
        let b = *b;
        if succs.is_empty() {
            on_stack[b.0 as usize] = false;
            stack.pop();
            continue;
        }
        let s = succs.remove(0);
        if on_stack[s.0 as usize] {
            out.insert(s);
        } else if !visited[s.0 as usize] {
            visited[s.0 as usize] = true;
            on_stack[s.0 as usize] = true;
            let next = f.successors(s);
            stack.push((s, next));
        }
    }
    out
}

/// LLVM's `iterativelySimplifyCFG`.
fn iterate(f: &mut Function) -> bool {
    let headers = loop_headers(f);
    let mut changed = false;
    let mut cache = Preds::default();
    loop {
        let mut local = false;
        let mut live = vec![false; f.blocks.len()];
        for &b in &f.layout {
            live[b.0 as usize] = true;
        }
        for b in f.layout.clone() {
            if !live[b.0 as usize] {
                continue;
            }
            loop {
                let (c, again) = simplify_once(f, b, &headers, &mut cache);
                local |= c;
                if c {
                    cache.clear();
                    // what is left of the layout
                    live.iter_mut().for_each(|x| *x = false);
                    for &x in &f.layout {
                        live[x.0 as usize] = true;
                    }
                }
                if !again || !live[b.0 as usize] {
                    break;
                }
            }
        }
        changed |= local;
        if !local {
            return changed;
        }
    }
}

/// LLVM's `simplifyOnce`: whether it changed something, and whether to look at `b` again.
fn simplify_once(f: &mut Function, b: BlockId, headers: &BTreeSet<BlockId>, cache: &mut Preds) -> (bool, bool) {
    let entry = f.entry() == Some(b);
    let ps = cache.of(f, b);
    if (ps.is_empty() && !entry) || ps == [b] {
        delete_block(f, b);
        return (true, false);
    }
    let mut changed = constant_fold_terminator(f, b);
    if changed {
        cache.clear();
    }
    changed |= duplicate_phis(f, b);
    if merge_into_predecessor(f, b, cache) {
        return (true, false);
    }
    let Some(t) = f.terminator(b) else { return (changed, false) };
    if let Op::Br(succ) = f.inst(t).op {
        let first = f.block(b).insts.iter().copied().find(|&i| !f.is_phi(i));
        let need_loop = !headers.is_empty() && cache.of(f, b).len() >= 2 && (headers.contains(&b) || headers.contains(&succ));
        if first == Some(t) && !entry && !need_loop && fold_empty(f, b, succ, cache) {
            return (true, false);
        }
    }
    (changed, false)
}

/// LLVM's `ConstantFoldTerminator` (a `switch` of one case is left as it is).
fn constant_fold_terminator(f: &mut Function, b: BlockId) -> bool {
    let Some(t) = f.terminator(b) else { return false };
    let inst = f.inst(t).clone();
    match inst.op {
        Op::CondBr(x, y) if x == y => {
            remove_predecessor(f, x, b);
            set_terminator(f, b, Op::Br(x), Vec::new());
            delete_dead(f, &inst.args[0]);
            true
        }
        Op::CondBr(x, y) => {
            let Some(c) = inst.args[0].as_int() else { return false };
            let (to, old) = if c != 0 { (x, y) } else { (y, x) };
            remove_predecessor(f, old, b);
            set_terminator(f, b, Op::Br(to), Vec::new());
            true
        }
        Op::Switch { default, mut cases } => {
            let cond = inst.args[0].as_const().cloned();
            let default_unreachable = f.block(default).insts.first().is_some_and(|&i| matches!(f.inst(i).op, Op::Unreachable));
            let mut only = if default_unreachable && !cases.is_empty() { Some(cases[0].1) } else { Some(default) };
            let mut changed = false;
            let mut k = 0;
            let mut cond_const = cond.as_ref().and_then(super::fold::int);
            while k < cases.len() {
                let (v, to) = (&cases[k].0, cases[k].1);
                if cond_const.is_some() && super::fold::int(v) == cond_const {
                    only = Some(to);
                    break;
                }
                if to == default {
                    remove_predecessor(f, default, b);
                    cases.swap_remove(k);
                    changed = true;
                    if cond_const.is_some() {
                        k = 0;
                    }
                    continue;
                }
                if Some(to) != only {
                    only = None;
                }
                k += 1;
            }
            if cond_const.is_some() && only.is_none() {
                only = Some(default);
            }
            cond_const = None;
            let _ = cond_const;
            if let Some(dest) = only {
                let succs: Vec<BlockId> = core::iter::once(default).chain(cases.iter().map(|c| c.1)).collect();
                let mut keep = Some(dest);
                for s in succs {
                    if Some(s) == keep {
                        keep = None;
                    } else {
                        remove_predecessor(f, s, b);
                    }
                }
                set_terminator(f, b, Op::Br(dest), Vec::new());
                delete_dead(f, &inst.args[0]);
                return true;
            }
            if changed {
                set_terminator(f, b, Op::Switch { default, cases }, inst.args.clone());
            }
            changed
        }
        _ => false,
    }
}

/// LLVM's `EliminateDuplicatePHINodes` (its naive way): a phi equal to an earlier one is
/// replaced by it.
fn duplicate_phis(f: &mut Function, b: BlockId) -> bool {
    let mut changed = false;
    'again: loop {
        let ps = phis(f, b);
        for (k, &p) in ps.iter().enumerate() {
            for &q in &ps[k + 1..] {
                let (x, y) = (f.inst(p), f.inst(q));
                if x.ty == y.ty && x.args == y.args && phi_blocks(x) == phi_blocks(y) {
                    replace_and_erase(f, b, q, &Value::Inst(p));
                    changed = true;
                    continue 'again;
                }
            }
        }
        return changed;
    }
}

fn phi_blocks(i: &Inst) -> &[BlockId] {
    match &i.op {
        Op::Phi { blocks, .. } => blocks,
        _ => &[],
    }
}

/// LLVM's `MergeBlockIntoPredecessor`: `b` into the one block that jumps to it, when that
/// jumps nowhere else.
pub(super) fn merge_into_predecessor(f: &mut Function, b: BlockId, cache: &mut Preds) -> bool {
    let ps = cache.of(f, b);
    let Some(&p) = ps.first() else { return false };
    if ps.iter().any(|&x| x != p) || p == b {
        return false;
    }
    let Some(pt) = f.terminator(p) else { return false };
    if matches!(f.inst(pt).op, Op::Invoke { .. }) {
        return false;
    }
    let succs = f.successors(p);
    if succs.iter().any(|&s| s != b) {
        return false;
    }
    let ps_b = phis(f, b);
    if ps_b.iter().any(|&phi| f.inst(phi).args.contains(&Value::Inst(phi))) {
        return false;
    }
    // LLVM's `FoldSingleEntryPHINodes`
    for phi in ps_b {
        let v = f.inst(phi).args[0].clone();
        let v = if v == Value::Inst(phi) { poison_of(f, phi) } else { v };
        replace_and_erase(f, b, phi, &v);
    }
    let moved = core::mem::take(&mut f.block_mut(b).insts);
    f.remove(p, pt);
    f.block_mut(p).insts.extend(moved);
    // the successors' phis come from `p` now
    for s in f.successors(p) {
        for phi in phis(f, s) {
            if let Op::Phi { blocks, .. } = &mut f.inst_mut(phi).op {
                for x in blocks.iter_mut() {
                    if *x == b {
                        *x = p;
                    }
                }
            }
        }
    }
    if f.block(p).name.is_none() {
        let name = f.block_mut(b).name.take();
        f.block_mut(p).name = name;
    }
    f.layout.retain(|&x| x != b);
    true
}

/// LLVM's `CanPropagatePredecessorsForPHIs`.
fn can_propagate(f: &Function, b: BlockId, succ: BlockId, bpreds: &[BlockId], cache: &mut Preds) -> bool {
    if cache.single(f, succ).is_some() {
        return true;
    }
    let merge = |x: &Value, y: &Value| x == y || x.as_const().is_some_and(|c| super::fold::is_undef(c) || super::fold::is_poison(c)) || y.as_const().is_some_and(|c| super::fold::is_undef(c) || super::fold::is_poison(c));
    for pn in phis(f, succ) {
        let inst = f.inst(pn);
        let from_b = incoming(inst, b);
        let bpn = from_b.and_then(|v| v.as_inst()).filter(|&i| f.is_phi(i) && phis(f, b).contains(&i));
        for (k, &ib) in phi_blocks(inst).iter().enumerate() {
            if !bpreds.contains(&ib) {
                continue;
            }
            let ours = match bpn {
                Some(bp) => incoming(f.inst(bp), ib),
                None => from_b,
            };
            if !ours.is_some_and(|o| merge(o, &inst.args[k])) {
                return false;
            }
        }
    }
    true
}

/// A phi's value from `b` (its first entry for it).
fn incoming(i: &Inst, b: BlockId) -> Option<&Value> {
    phi_blocks(i).iter().position(|&x| x == b).map(|k| &i.args[k])
}

/// LLVM's `TryToSimplifyUncondBranchFromEmptyBlock`, when `b`'s phis need not be merged
/// with a common predecessor's.
fn fold_empty(f: &mut Function, b: BlockId, succ: BlockId, cache: &mut Preds) -> bool {
    if b == succ {
        return false;
    }
    let mut bpreds = cache.of(f, b);
    bpreds.dedup();
    let mut unique: Vec<BlockId> = Vec::new();
    for &p in &bpreds {
        if !unique.contains(&p) {
            unique.push(p);
        }
    }
    if !can_propagate(f, b, succ, &unique, cache) {
        return false;
    }
    let bphis = phis(f, b);
    let succ_single = cache.single(f, succ).is_some();
    if !succ_single {
        // b's phis are used only by succ's phis, from b
        for &bp in &bphis {
            for u in f.users(&Value::Inst(bp)) {
                let ui = f.inst(u);
                let ok = f.is_phi(u) && phis(f, succ).contains(&u) && phi_blocks(ui).iter().zip(&ui.args).all(|(&ib, a)| *a != Value::Inst(bp) || ib == b);
                if !ok {
                    return false;
                }
            }
        }
    }
    let succ_phis = phis(f, succ);
    if !succ_phis.is_empty() {
        // LLVM's `redirectValuesFromPredecessorsToPhi`, each predecessor of `b` in LLVM's
        // order (its uses: the last made first)
        let order: Vec<BlockId> = cache.of(f, b).into_iter().rev().collect();
        let undef = |v: &Value| v.as_const().is_some_and(|c| super::fold::is_undef(c) || super::fold::is_poison(c));
        for pn in succ_phis {
            let inst = f.inst(pn);
            let Some(k) = phi_blocks(inst).iter().position(|&x| x == b) else { continue };
            let old = inst.args[k].clone();
            let pn_inst = f.inst_mut(pn);
            if let Op::Phi { blocks, .. } = &mut pn_inst.op {
                blocks.swap_remove(k);
            }
            pn_inst.args.swap_remove(k);
            let old_phi = old.as_inst().filter(|i| bphis.contains(i));
            let add: Vec<(Value, BlockId)> = match old_phi {
                Some(op) => {
                    let o = f.inst(op);
                    phi_blocks(o).iter().zip(&o.args).map(|(&ib, v)| (v.clone(), ib)).collect()
                }
                None => order.iter().map(|&p| (old.clone(), p)).collect(),
            };
            // an undef from a block the phi already has a value from takes that value
            let have: Vec<(BlockId, Value)> = phi_blocks(f.inst(pn)).iter().zip(&f.inst(pn).args).filter(|(_, v)| !undef(v)).map(|(&b, v)| (b, v.clone())).collect();
            let add: Vec<(Value, BlockId)> = add
                .into_iter()
                .map(|(v, p)| match have.iter().find(|h| h.0 == p) {
                    Some((_, h)) if undef(&v) => (h.clone(), p),
                    _ => (v, p),
                })
                .collect();
            let pn_inst = f.inst_mut(pn);
            for (v, p) in add {
                pn_inst.args.push(v);
                if let Op::Phi { blocks, .. } = &mut pn_inst.op {
                    blocks.push(p);
                }
            }
        }
    }
    if succ_single {
        // move b's phis to the start of succ
        let at = phis(f, succ).len();
        let insts = &mut f.block_mut(succ).insts;
        for (k, &p) in bphis.iter().enumerate() {
            insts.insert(at + k, p);
        }
        f.block_mut(b).insts.retain(|i| !bphis.contains(i));
    } else {
        for bp in bphis {
            let p = poison_of(f, bp);
            replace_and_erase(f, b, bp, &p);
        }
    }
    // b's predecessors jump to succ
    for p in unique {
        if let Some(t) = f.terminator(p) {
            for s in f.inst_mut(t).op.successors_mut() {
                if *s == b {
                    *s = succ;
                }
            }
        }
    }
    if f.block(succ).name.is_none() {
        let name = f.block_mut(b).name.take();
        f.block_mut(succ).name = name;
    }
    f.block_mut(b).insts.clear();
    f.layout.retain(|&x| x != b);
    true
}

#[cfg(test)]
mod tests {
    use super::super::check;

    #[test]
    fn blocks() {
        check("simplifycfg", include_str!("../../tests/opt/simplifycfg/blocks.ll"), include_str!("../../tests/opt/simplifycfg/blocks.expected.ll"));
    }

    #[test]
    fn returns() {
        check("simplifycfg", include_str!("../../tests/opt/simplifycfg/returns.ll"), include_str!("../../tests/opt/simplifycfg/returns.expected.ll"));
    }

    #[test]
    fn branches() {
        check("simplifycfg", include_str!("../../tests/opt/simplifycfg/branches.ll"), include_str!("../../tests/opt/simplifycfg/branches.expected.ll"));
    }
}
