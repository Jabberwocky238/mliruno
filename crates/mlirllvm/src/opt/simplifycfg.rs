//! `simplifycfg` (LLVM's `SimplifyCFGPass` with its default options), the part of it there is:
//! an `invoke` of what does not throw made a call; blocks the entry does not reach removed; a block with no predecessor (or only itself)
//! deleted; a branch on a constant, or to one block both ways, and a `switch` on a constant or
//! whose cases all go one way, made a jump; equal `phi`s of a block made one; a block merged
//! into its only predecessor if that jumps only to it; a block of nothing but a jump folded
//! into its successor (its predecessors jump there instead), unless that makes a loop's header
//! lose its preheader; the `phi`s of an if (a diamond or a triangle) made `select`s of its
//! condition, the arms' cheap instructions hoisted (`foldTwoEntryPHINode`); an arm of one
//! cheap instruction executed speculatively (`SpeculativelyExecuteBB`).
//!
//! Arms the same instruction for instruction hoisted whole (`hoistCommonCodeFromSuccessors`).
//!
//! A block of a comparison and a branch one of whose ways a predecessor also goes is folded
//! into it ([`common_dest`]).
//!
//! Not (yet): hoisting part of the arms, sinking common code, switch formation, `unreachable`
//! propagated into branches, conditions implied by dominating ones.

mod common_dest;

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::effects::{call_is, call_memory};
use super::simplify::removable;
use super::{Context, FunctionPass};
use crate::ir::{BinOp, BlockId, CastOp, ConstKind, Constant, Function, Inst, InstId, Module, Op, Type, Value};

pub struct SimplifyCfg;

impl FunctionPass for SimplifyCfg {
    fn name(&self) -> &str {
        "simplifycfg"
    }

    fn run(&self, f: &mut Function, cx: &Context<'_>) -> bool {
        if f.is_declaration() {
            return false;
        }
        let taken = Taken::of(f, cx);
        let changed = simplify(f, cx.module, &taken);
        for (block, to) in taken.gone(f) {
            cx.block_gone(&f.name, &block, to.as_deref());
        }
        changed
    }
}

/// LLVM's `simplifyFunctionCFGImpl`.
fn simplify(f: &mut Function, module: &Module, taken: &Taken<'_, '_>) -> bool {
    let mut ever = remove_unreachable(f, module);
    ever |= tail_merge(f);
    ever |= iterate(f, taken);
    if !ever {
        return false;
    }
    if !remove_unreachable(f, module) {
        return true;
    }
    loop {
        let again = iterate(f, taken) | remove_unreachable(f, module);
        if !again {
            return true;
        }
    }
}

/// Which blocks of the function have their address taken (LLVM's `hasAddressTaken`): asked of
/// the module only when a `blockaddress` of the function was there to begin with.
struct Taken<'c, 'm> {
    cx: &'c Context<'m>,
    any: bool,
    /// The names of the blocks whose address was taken at the start.
    start: Vec<String>,
    /// The blocks folded into their successor (`TryToSimplifyUncondBranchFromEmptyBlock`): the
    /// addresses of the one are the other's.
    redirects: core::cell::RefCell<Vec<(String, String)>>,
}

impl<'c, 'm> Taken<'c, 'm> {
    fn of(f: &Function, cx: &'c Context<'m>) -> Self {
        let taken = cx.addresses_taken(f);
        let start: Vec<String> = f.layout.iter().filter_map(|&b| f.block(b).name.clone()).filter(|n| taken.contains(n)).collect();
        Taken { cx, any: !start.is_empty(), start, redirects: core::cell::RefCell::new(Vec::new()) }
    }

    fn block(&self, f: &Function, b: BlockId) -> bool {
        self.any && self.cx.address_taken(f, b)
    }

    /// The blocks whose address was taken that are gone, each with the block its address is now
    /// of, if any; their `blockaddress`es in `f` made so.
    fn gone(&self, f: &mut Function) -> Vec<(String, Option<String>)> {
        let mut out = Vec::new();
        if !self.any {
            return out;
        }
        let live: Vec<String> = f.layout.iter().filter_map(|&b| f.block(b).name.clone()).collect();
        let redirects = self.redirects.borrow();
        for name in &self.start {
            if live.contains(name) {
                continue;
            }
            let mut to = Some(name.clone());
            while let Some(t) = to.clone()
                && !live.contains(&t)
            {
                to = redirects.iter().find(|(x, _)| *x == t).map(|(_, y)| y.clone());
            }
            let fname = f.name.clone();
            for inst in &mut f.insts {
                for a in &mut inst.args {
                    if let Value::Const(c) = a {
                        c.retarget_block(&fname, name, to.as_deref());
                    }
                }
            }
            out.push((name.clone(), to));
        }
        out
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
    remove_predecessor_keeping(f, b, pred, false);
}

/// [`remove_predecessor`], a phi left of one value kept when `keep` (`KeepOneInputPHIs`).
fn remove_predecessor_keeping(f: &mut Function, b: BlockId, pred: BlockId, keep: bool) {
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
        if n == 1 || keep {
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

/// LLVM's `removeUnreachableBlocks` (of its `markAliveBlocks`, only an `invoke` that does
/// not throw made a call).
fn remove_unreachable(f: &mut Function, module: &Module) -> bool {
    let Some(entry) = f.entry() else { return false };
    let mut seen = vec![false; f.blocks.len()];
    let mut work = vec![entry];
    seen[entry.0 as usize] = true;
    let mut changed = false;
    while let Some(b) = work.pop() {
        changed |= invoke_to_call(f, module, b);
        for s in f.successors(b) {
            if !core::mem::replace(&mut seen[s.0 as usize], true) {
                work.push(s);
            }
        }
    }
    let dead: Vec<BlockId> = f.layout.iter().copied().filter(|b| !seen[b.0 as usize]).collect();
    if dead.is_empty() {
        return changed;
    }
    for &b in &dead {
        delete_block(f, b);
    }
    true
}

/// The `invoke` ending `b` as a call and a jump to its normal destination if it does not
/// throw (LLVM's `changeToCall`), unless the personality is one of asynchronous exceptions;
/// the call gone if nothing uses it and it has no effect.
fn invoke_to_call(f: &mut Function, module: &Module, b: BlockId) -> bool {
    let Some(t) = f.terminator(b) else { return false };
    let Op::Invoke { call, normal, unwind } = f.inst(t).op.clone() else { return false };
    if !call_is(module, f, t, "nounwind") {
        return false;
    }
    // isAsynchronousEHPersonality
    if let Some(crate::ir::Constant { kind: crate::ir::ConstKind::Global(p), .. }) = &f.personality
        && matches!(p.as_str(), "__C_specific_handler" | "_except_handler3" | "_except_handler4")
    {
        return false;
    }
    f.inst_mut(t).op = Op::Call(call);
    f.push(b, Inst { op: Op::Br(normal), ty: Type::Void, args: Vec::new(), name: None });
    remove_predecessor(f, unwind, b);
    if f.users(&Value::Inst(t)).is_empty()
        && call_memory(module, f, t).is_some_and(|(w, _)| !w)
        && call_is(module, f, t, "willreturn")
    {
        f.remove(b, t);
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
        // a call of llvm.experimental.deoptimize must stay right before its return
        if prev.is_some_and(deoptimizes) {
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
fn iterate(f: &mut Function, taken: &Taken<'_, '_>) -> bool {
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
                let (c, again) = simplify_once(f, b, &headers, &mut cache, taken);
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
fn simplify_once(f: &mut Function, b: BlockId, headers: &BTreeSet<BlockId>, cache: &mut Preds, taken: &Taken<'_, '_>) -> (bool, bool) {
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
    // (not a block whose address is taken)
    if !taken.block(f, b) && merge_into_predecessor(f, b, cache) {
        return (true, false);
    }
    if let Some(&first) = f.block(b).insts.first()
        && let Op::Phi { blocks, .. } = &f.inst(first).op
        && blocks.len() == 2
        && !(taken.any
            && if_condition(f, b, cache).is_some_and(|(dom, t, e)| [t, e].iter().any(|&x| x != dom && taken.block(f, x))))
    {
        let (c, folded) = fold_two_entry_phi(f, b, cache);
        if c {
            cache.clear();
        }
        changed |= c;
        if folded {
            return (true, false);
        }
    }
    let Some(t) = f.terminator(b) else { return (changed, false) };
    if let Op::CondBr(s0, s1) = f.inst(t).op {
        if common_dest::fold_branch_to_common_dest(f, b, cache) {
            return (true, true);
        }
        if cache.single(f, s0).is_some()
            && cache.single(f, s1).is_some()
            && !taken.block(f, s0)
            && !taken.block(f, s1)
            && hoist_common(f, b, s0, s1)
        {
            cache.clear();
            return (true, true);
        }
        let then = if cache.single(f, s0).is_some() {
            (cache.single(f, s1).is_none() && f.terminator(s0).map(|x| &f.inst(x).op) == Some(&Op::Br(s1))).then_some(s0)
        } else {
            (cache.single(f, s1).is_some() && f.terminator(s1).map(|x| &f.inst(x).op) == Some(&Op::Br(s0))).then_some(s1)
        };
        if let Some(then) = then
            && speculatively_execute(f, b, then)
        {
            cache.clear();
            return (true, true);
        }
    }
    if let Op::Br(succ) = f.inst(t).op {
        let first = f.block(b).insts.iter().copied().find(|&i| !f.is_phi(i));
        let need_loop = !headers.is_empty() && cache.of(f, b).len() >= 2 && (headers.contains(&b) || headers.contains(&succ));
        if first == Some(t) && !entry && !need_loop {
            // (its addresses become its successor's)
            let (bname, sname) = (f.block(b).name.clone(), f.block(succ).name.clone());
            if fold_empty(f, b, succ, cache) {
                if taken.any
                    && let (Some(x), Some(y)) = (bname, sname)
                {
                    taken.redirects.borrow_mut().push((x, y));
                }
                return (true, false);
            }
        }
    }
    if matches!(f.inst(t).op, Op::IndirectBr(_)) {
        changed |= simplify_indirect_br(f, b, taken);
    }
    (changed, false)
}

/// Whether `i` calls `llvm.experimental.deoptimize`.
fn deoptimizes(i: &Inst) -> bool {
    matches!(&i.op, Op::Call(_)) && matches!(i.args.first(), Some(Value::Const(Constant { kind: ConstKind::Global(n), .. })) if crate::ir::intrinsic_base(n) == "llvm.experimental.deoptimize")
}

/// LLVM's `simplifyIndirectBr`: the destinations whose address is not taken, and those again,
/// dropped; of none left `unreachable`, of one a branch.
fn simplify_indirect_br(f: &mut Function, b: BlockId, taken: &Taken<'_, '_>) -> bool {
    let Some(t) = f.terminator(b) else { return false };
    let Op::IndirectBr(dests) = f.inst(t).op.clone() else { return false };
    let mut kept: Vec<BlockId> = Vec::new();
    for d in dests.iter().copied() {
        if !taken.block(f, d) || kept.contains(&d) {
            remove_predecessor(f, d, b);
        } else {
            kept.push(d);
        }
    }
    let changed = kept.len() != dests.len();
    let args = f.inst(t).args.clone();
    match kept[..] {
        [] => {
            set_terminator(f, b, Op::Unreachable, Vec::new());
            delete_dead(f, &args[0]);
            true
        }
        [d] => {
            set_terminator(f, b, Op::Br(d), Vec::new());
            delete_dead(f, &args[0]);
            true
        }
        _ => {
            if changed {
                f.inst_mut(t).op = Op::IndirectBr(kept);
            }
            changed | indirect_br_on_select(f, b)
        }
    }
}

/// LLVM's `simplifyIndirectBrOnSelect`: an indirectbr on a select of two blockaddresses a
/// branch on its condition (`simplifyTerminatorOnSelect`).
fn indirect_br_on_select(f: &mut Function, b: BlockId) -> bool {
    let Some(t) = f.terminator(b) else { return false };
    let Value::Inst(s) = f.inst(t).args[0].clone() else { return false };
    if !matches!(f.inst(s).op, Op::Select(_)) {
        return false;
    }
    let block_of = |v: &Value| match v.as_const().map(|c| &c.kind) {
        Some(ConstKind::BlockAddress(func, name)) if *func == f.name => f.layout.iter().copied().find(|&x| f.block(x).name.as_deref() == Some(name.as_str())),
        _ => None,
    };
    let (Some(tb), Some(fb)) = (block_of(&f.inst(s).args[1]), block_of(&f.inst(s).args[2])) else { return false };
    let cond = f.inst(s).args[0].clone();
    let (mut keep1, mut keep2) = (Some(tb), (tb != fb).then_some(fb));
    for succ in f.successors(b) {
        if Some(succ) == keep1 {
            keep1 = None;
        } else if Some(succ) == keep2 {
            keep2 = None;
        } else {
            remove_predecessor_keeping(f, succ, b, true);
        }
    }
    match (keep1, keep2) {
        (None, None) if tb == fb => set_terminator(f, b, Op::Br(tb), Vec::new()),
        (None, None) => set_terminator(f, b, Op::CondBr(tb, fb), vec![cond]),
        (Some(_), k2) if k2.is_some() || tb == fb => set_terminator(f, b, Op::Unreachable, Vec::new()),
        (None, _) => set_terminator(f, b, Op::Br(tb), Vec::new()),
        (Some(_), _) => set_terminator(f, b, Op::Br(fb), Vec::new()),
    }
    delete_dead(f, &Value::Inst(s));
    true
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
        // indirectbr blockaddress(@f, %bb): br %bb (`unreachable` if not a destination)
        Op::IndirectBr(dests) => {
            let Some(Constant { kind: ConstKind::BlockAddress(func, name), .. }) = inst.args[0].as_const() else { return false };
            if *func != f.name {
                return false;
            }
            let only = dests.iter().copied().find(|&d| f.block(d).name.as_deref() == Some(name.as_str()));
            let mut keep = only;
            for d in dests {
                if Some(d) == keep {
                    keep = None;
                } else {
                    remove_predecessor(f, d, b);
                }
            }
            match only {
                Some(d) => set_terminator(f, b, Op::Br(d), Vec::new()),
                None => set_terminator(f, b, Op::Unreachable, Vec::new()),
            }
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

/// LLVM's `GetIfCondition`: the block whose conditional branch `b` joins the two ways of, and
/// the blocks `b` is reached from when it goes the true and the false way.
fn if_condition(f: &Function, b: BlockId, cache: &mut Preds) -> Option<(BlockId, BlockId, BlockId)> {
    let first = *f.block(b).insts.first()?;
    let (mut p1, mut p2) = match &f.inst(first).op {
        Op::Phi { blocks, .. } if blocks.len() == 2 => (blocks[0], blocks[1]),
        Op::Phi { .. } => return None,
        _ => match cache.of(f, b)[..] {
            [x, y] => (x, y),
            _ => return None,
        },
    };
    let term = |f: &Function, x: BlockId| f.terminator(x).map(|t| f.inst(t).op.clone());
    let (mut t1, mut t2) = (term(f, p1)?, term(f, p2)?);
    if matches!(t2, Op::CondBr(..)) {
        if matches!(t1, Op::CondBr(..)) {
            return None;
        }
        core::mem::swap(&mut p1, &mut p2);
        core::mem::swap(&mut t1, &mut t2);
    }
    if !matches!(t2, Op::Br(_)) {
        return None;
    }
    if let Op::CondBr(x, y) = t1 {
        cache.single(f, p2)?;
        return if x == b && y == p2 {
            Some((p1, p1, p2))
        } else if x == p2 && y == b {
            Some((p1, p2, p1))
        } else {
            None
        };
    }
    if !matches!(t1, Op::Br(_)) {
        return None;
    }
    let common = cache.single(f, p1)?;
    if cache.single(f, p2) != Some(common) {
        return None;
    }
    let Op::CondBr(x, _) = term(f, common)? else { return None };
    Some(if x == p1 { (common, p1, p2) } else { (common, p2, p1) })
}

/// What speculating an instruction costs (LLVM's `computeSpeculationCost`, roughly: a
/// constant `getelementptr`, a `bitcast` and a `trunc` free, a division `TCC_Expensive`, the
/// rest one).
fn speculation_cost(i: &Inst) -> u32 {
    match &i.op {
        Op::Gep { .. } if i.args[1..].iter().all(|a| a.as_const().is_some()) => 0,
        Op::Cast(CastOp::BitCast | CastOp::Trunc, _) => 0,
        Op::Bin(BinOp::UDiv | BinOp::URem | BinOp::SDiv | BinOp::SRem | BinOp::FDiv | BinOp::FRem, _) => 4,
        _ => 1,
    }
}

/// LLVM's `isSafeToSpeculativelyExecute`, for what this pass speculates: no side effect, no
/// trap (a division only by a constant that is neither 0 nor, signed, -1).
pub(super) fn safe_to_speculate(i: &Inst) -> bool {
    match &i.op {
        Op::Bin(op @ (BinOp::UDiv | BinOp::URem | BinOp::SDiv | BinOp::SRem), _) => {
            let Some((w, c)) = i.args[1].as_const().and_then(super::fold::int) else { return false };
            c != 0 && (matches!(op, BinOp::UDiv | BinOp::URem) || c != crate::ir::truncate(u128::MAX, w))
        }
        Op::Bin(..) | Op::FNeg(_) | Op::ICmp(..) | Op::FCmp(..) | Op::Cast(..) | Op::Select(_) | Op::Gep { .. } | Op::Freeze => true,
        Op::ExtractValue(_) | Op::InsertValue(_) | Op::ShuffleVector(_) | Op::InsertElement | Op::ExtractElement => true,
        _ => false,
    }
}

/// LLVM's `MaxSpeculationDepth`.
const MAX_SPECULATION_DEPTH: u32 = 10;
/// LLVM's `TwoEntryPHINodeFoldingThreshold` (times `TCC_Basic`).
const TWO_ENTRY_PHI_BUDGET: u32 = 4;

/// What `dominatesMergePoint` keeps: the instructions to hoist, what they cost; and the
/// blocks it looks in (the join, its two predecessors).
struct Speculation {
    insts: Vec<InstId>,
    cost: u32,
    blocks: [BlockId; 3],
}

impl Speculation {
    /// LLVM's `dominatesMergePoint`: whether `v` is available before `b`'s `phi`s, or could be
    /// made so by hoisting it (and what it uses) from an arm within the budget.
    fn dominates(&mut self, f: &Function, v: &Value, b: BlockId, depth: u32) -> bool {
        if depth == MAX_SPECULATION_DEPTH {
            return false;
        }
        let Value::Inst(i) = v else { return true };
        // a predecessor of `b` jumping only there is one of `blocks`: elsewhere `v` dominates
        let Some(&pb) = self.blocks.iter().find(|&&x| f.block(x).insts.contains(i)) else { return true };
        if pb == b {
            return false;
        }
        match f.terminator(pb).map(|t| &f.inst(t).op) {
            Some(Op::Br(s)) if *s == b => {}
            _ => return true,
        }
        if self.insts.contains(i) {
            return true;
        }
        let inst = f.inst(*i);
        if !safe_to_speculate(inst) {
            return false;
        }
        self.cost += speculation_cost(inst);
        // SpeculateOneExpensiveInst
        if self.cost > TWO_ENTRY_PHI_BUDGET && (!self.insts.is_empty() || depth > 0) {
            return false;
        }
        for a in &inst.args {
            if !self.dominates(f, a, b, depth + 1) {
                return false;
            }
        }
        self.insts.push(*i);
        true
    }
}

/// LLVM's `foldTwoEntryPHINode`: the `phi`s of a block two arms of a branch join made `select`s
/// of the branch's condition, the arms' instructions hoisted above the branch, which becomes a
/// jump. Whether it changed something, and whether it folded.
fn fold_two_entry_phi(f: &mut Function, b: BlockId, cache: &mut Preds) -> (bool, bool) {
    let Some((dom, if_true, if_false)) = if_condition(f, b, cache) else { return (false, false) };
    let Some(dbi) = f.terminator(dom) else { return (false, false) };
    let cond = f.inst(dbi).args[0].clone();
    if cond.as_const().is_some() {
        return (false, false);
    }
    let phis0 = phis(f, b);
    if let Value::Inst(c) = &cond
        && phis0.contains(c)
    {
        return (false, false);
    }
    if phis0.len() > 3 {
        return (false, false);
    }
    let if_blocks: Vec<BlockId> = phi_blocks(f.inst(phis0[0])).iter().copied().filter(|&x| matches!(f.terminator(x).map(|t| &f.inst(t).op), Some(Op::Br(_)))).collect();
    let pb = phi_blocks(f.inst(phis0[0]));
    let mut sp = Speculation { insts: Vec::new(), cost: 0, blocks: [b, pb[0], pb[1]] };
    let mut changed = false;
    // what simplifying a `phi` needs dominance for: an `undef` or `poison` incoming value
    let undef = |a: &Value| a.as_const().is_some_and(|c| super::fold::is_undef(c) || super::fold::is_poison(c));
    let dt = phis0.iter().any(|&p| f.inst(p).args.iter().any(undef)).then(|| super::dom::DomTree::of(f));
    for phi in phis0 {
        let simple = match &dt {
            Some(dt) => super::simplify::simplify(&super::simplify::Query { f, dt, at: phi }, phi),
            None => {
                let [x, y] = &f.inst(phi).args[..] else { unreachable!() };
                let me = Value::Inst(phi);
                if x == y || *y == me {
                    Some(x.clone())
                } else if *x == me {
                    Some(y.clone())
                } else {
                    None
                }
            }
        };
        if let Some(v) = simple {
            replace_and_erase(f, b, phi, &v);
            changed = true;
            continue;
        }
        let args = f.inst(phi).args.clone();
        if !sp.dominates(f, &args[0], b, 0) || !sp.dominates(f, &args[1], b, 0) {
            return (changed, false);
        }
    }
    let phis1 = phis(f, b);
    let Some(&pn) = phis1.first() else { return (true, false) };
    // an i1 phi of an equality compare and something: left for other folds
    let eq_binop = |v: &Value| {
        let Value::Inst(i) = v else { return false };
        let inst = f.inst(*i);
        let is_eq = |a: &Value| matches!(a.as_inst().map(|d| &f.inst(d).op), Some(Op::ICmp(crate::ir::IPred::Eq | crate::ir::IPred::Ne, _)) | Some(Op::FCmp(crate::ir::FPred::Oeq | crate::ir::FPred::Ueq | crate::ir::FPred::One | crate::ir::FPred::Une, _)));
        let is_cmp = |a: &Value| matches!(a.as_inst().map(|d| &f.inst(d).op), Some(Op::ICmp(..) | Op::FCmp(..)));
        match &inst.op {
            Op::Bin(..) => (is_cmp(&inst.args[0]) && is_eq(&inst.args[0])) || (!is_cmp(&inst.args[0]) && is_eq(&inst.args[1])),
            Op::Select(_) => {
                let (t, e) = (&inst.args[1], &inst.args[2]);
                (t.as_const().is_some() && is_eq(e)) || (e.as_const().is_some() && is_eq(t))
            }
            _ => false,
        }
    };
    let pargs = f.inst(pn).args.clone();
    if f.inst(pn).ty == Type::I1 && (eq_binop(&pargs[0]) || eq_binop(&pargs[1]) || eq_binop(&cond)) {
        return (changed, false);
    }
    for &ib in &if_blocks {
        let insts = &f.block(ib).insts;
        if insts[..insts.len() - 1].iter().any(|i| !sp.insts.contains(i)) {
            return (changed, false);
        }
    }
    // hoist the arms' instructions above the branch
    for &ib in &if_blocks {
        let insts = f.block(ib).insts.clone();
        let (body, last) = insts.split_at(insts.len() - 1);
        f.block_mut(ib).insts = last.to_vec();
        let at = f.block(dom).insts.len() - 1;
        f.block_mut(dom).insts.splice(at..at, body.iter().copied());
    }
    while let Some(&pn) = phis(f, b).first() {
        let inst = f.inst(pn).clone();
        let blocks = phi_blocks(&inst);
        let tv = inst.args[blocks.iter().position(|&x| x == if_true).unwrap()].clone();
        let fv = inst.args[blocks.iter().position(|&x| x == if_false).unwrap()].clone();
        let fmf = match inst.op {
            Op::Phi { fmf, .. } => fmf,
            _ => Default::default(),
        };
        let sel = f.new_inst(Inst { op: Op::Select(fmf), ty: inst.ty.clone(), args: vec![cond.clone(), tv, fv], name: inst.name.clone() });
        let at = f.block(dom).insts.len() - 1;
        f.block_mut(dom).insts.insert(at, sel);
        f.remove(b, pn);
        f.replace_all_uses(&Value::Inst(pn), &Value::Inst(sel));
    }
    let br = f.new_inst(Inst { op: Op::Br(b), ty: Type::Void, args: Vec::new(), name: None });
    let insts = &mut f.block_mut(dom).insts;
    insts.pop();
    insts.push(br);
    (true, true)
}

/// LLVM's `areIdenticalUpToCommutativity`.
fn identical_commuted(a: &Inst, b: &Inst) -> bool {
    use super::earlycse::unflagged;
    if a.ty != b.ty {
        return false;
    }
    let (oa, ob) = (unflagged(&a.op), unflagged(&b.op));
    if oa == ob && a.args == b.args {
        return true;
    }
    let crossed = a.args.len() == 2 && b.args.len() == 2 && a.args[0] == b.args[1] && a.args[1] == b.args[0];
    match (&oa, &ob) {
        (Op::ICmp(p, _), Op::ICmp(q, _)) => *p == q.swapped() && crossed,
        (Op::Bin(x, _), Op::Bin(y, _)) => x == y && x.is_commutative() && crossed,
        _ => false,
    }
}

/// The name LLVM's `getName` gives `v`: an instruction's or a parameter's (empty if it is
/// numbered), a global's, else empty.
pub(super) fn value_name(f: &Function, v: &Value) -> String {
    match v {
        Value::Inst(i) => f.inst(*i).name.clone().unwrap_or_default(),
        Value::Arg(n) => f.params[*n as usize].name.clone().unwrap_or_default(),
        Value::Const(c) => match &c.kind {
            crate::ir::ConstKind::Global(g) => g.clone(),
            _ => String::new(),
        },
    }
}

/// LLVM's `hoistCommonCodeFromSuccessors` with its default `AllInstsEqOnly`: the two arms of
/// `b`'s conditional branch (each reached only from `b`), instruction for instruction the
/// same, hoisted into `b`, their common terminator too (`hoistSuccIdenticalTerminatorToSwitchOrIf`),
/// the `phi`s after made `select`s of the condition. Whether it changed something.
fn hoist_common(f: &mut Function, b: BlockId, s0: BlockId, s1: BlockId) -> bool {
    if s0 == s1 {
        return false;
    }
    let (i0, i1) = (f.block(s0).insts.clone(), f.block(s1).insts.clone());
    if i0.len() != i1.len() || i0.is_empty() || f.is_phi(i0[0]) || f.is_phi(i1[0]) {
        return false;
    }
    let (t0, t1) = (f.inst(*i0.last().unwrap()), f.inst(*i1.last().unwrap()));
    if super::earlycse::unflagged(&t0.op) != super::earlycse::unflagged(&t1.op) || t0.args != t1.args {
        return false;
    }
    if i0.iter().zip(&i1).any(|(&x, &y)| !identical_commuted(f.inst(x), f.inst(y))) {
        return false;
    }
    let Some(bi) = f.terminator(b) else { return false };
    let n = i0.len() - 1;
    let mut changed = false;
    for k in 0..n {
        let (x, y) = (i0[k], i1[k]);
        // isSafeToHoistInstr (nothing skipped) and shouldHoistCommonInstructions
        let in_arm = |f: &Function, i: InstId, arm: BlockId| f.inst(i).args.iter().any(|a| matches!(a, Value::Inst(d) if f.block(arm).insts.contains(d)));
        // (llvm.experimental.deoptimize goes with its return only)
        let unmergeable = |i: &Inst| match &i.op {
            Op::Call(c) => c.attrs.func.iter().any(|a| a == "nomerge" || a == "convergent") || deoptimizes(i),
            _ => false,
        };
        let tails = |i: &Inst| matches!(&i.op, Op::Call(c) if c.tail == crate::ir::Tail::MustTail);
        if in_arm(f, x, s0) || in_arm(f, y, s1) || unmergeable(f.inst(x)) || unmergeable(f.inst(y)) || tails(f.inst(x)) != tails(f.inst(y)) {
            return changed;
        }
        f.remove(s0, x);
        let at = f.block(b).insts.len() - 1;
        f.block_mut(b).insts.insert(at, x);
        let other = f.inst(y).op.clone();
        super::earlycse::and_flags(&mut f.inst_mut(x).op, &other);
        f.replace_all_uses(&Value::Inst(y), &Value::Inst(x));
        f.remove(s1, y);
        changed = true;
    }
    // hoistSuccIdenticalTerminatorToSwitchOrIf
    let t0 = *i0.last().unwrap();
    if matches!(f.inst(t0).op, Op::Invoke { .. }) {
        return changed;
    }
    let succs = f.inst(t0).op.successors();
    for &sc in &succs {
        for pn in phis(f, sc) {
            let inst = f.inst(pn);
            let (v0, v1) = (incoming(inst, s0).unwrap(), incoming(inst, s1).unwrap());
            if v0 != v1 && (always_undefined(f, v0, pn, sc) || always_undefined(f, v1, pn, sc)) {
                return changed;
            }
        }
    }
    let nt = f.new_inst(f.inst(t0).clone());
    let at = f.block(b).insts.len() - 1;
    f.block_mut(b).insts.insert(at, nt);
    let cond = f.inst(bi).args[0].clone();
    let mut names: Option<BTreeSet<String>> = None;
    let mut inserted: Vec<((Value, Value), InstId)> = Vec::new();
    let mut done: Vec<BlockId> = Vec::new();
    for &sc in &succs {
        if done.contains(&sc) {
            continue;
        }
        done.push(sc);
        for pn in phis(f, sc) {
            let inst = f.inst(pn).clone();
            let (v0, v1) = (incoming(&inst, s0).unwrap().clone(), incoming(&inst, s1).unwrap().clone());
            let mut v = v0.clone();
            if v0 != v1 {
                let key = (v0.clone(), v1.clone());
                let sel = match inserted.iter().find(|(k, _)| *k == key) {
                    Some(&(_, sel)) => sel,
                    None => {
                        let fmf = match inst.op {
                            Op::Phi { fmf, .. } if super::earlycse::fp_math(&inst) => fmf,
                            _ => Default::default(),
                        };
                        let base = alloc::format!("{}.{}", value_name(f, &v0), value_name(f, &v1));
                        let names = names.get_or_insert_with(|| f.names());
                        let name = f.unique_name(&base, names);
                        let sel = f.new_inst(Inst { op: Op::Select(fmf), ty: inst.ty.clone(), args: vec![cond.clone(), v0, v1], name: Some(name) });
                        let at = f.block(b).insts.len() - 2;
                        f.block_mut(b).insts.insert(at, sel);
                        inserted.push((key, sel));
                        sel
                    }
                };
                v = Value::Inst(sel);
                let blocks = phi_blocks(&inst).to_vec();
                let phi = f.inst_mut(pn);
                for (k, &x) in blocks.iter().enumerate() {
                    if x == s0 || x == s1 {
                        phi.args[k] = v.clone();
                    }
                }
            }
            // addPredecessorToBlock
            let phi = f.inst_mut(pn);
            if let Op::Phi { blocks, .. } = &mut phi.op {
                blocks.push(b);
            }
            phi.args.push(v);
        }
    }
    // EraseTerminatorAndDCECond
    f.remove(b, bi);
    if let Value::Inst(c) = cond
        && f.walk().all(|(_, u)| !f.inst(u).args.contains(&Value::Inst(c)))
        && removable(f.inst(c))
    {
        let cb = f.walk().find(|&(_, i)| i == c).map(|(x, _)| x);
        if let Some(cb) = cb {
            f.remove(cb, c);
        }
    }
    true
}

/// LLVM's `PHINodeFoldingThreshold` (times `TCC_Basic`).
const PHI_FOLDING_BUDGET: u32 = 2;

/// LLVM's `passingValueIsAlwaysUndefined`, the part of it there is: `v` (`undef`, `poison` or
/// null) flowing through `phi` into a use in its block that would make it undefined behavior
/// (the pointer of a memory access, a divisor).
fn always_undefined(f: &Function, v: &Value, phi: InstId, b: BlockId) -> bool {
    let Some(c) = v.as_const() else { return false };
    let null = super::fold::is_undef(c) || super::fold::is_poison(c) || matches!(c.kind, crate::ir::ConstKind::Zero | crate::ir::ConstKind::Null) || super::fold::int(c).is_some_and(|(_, x)| x == 0);
    if !null {
        return false;
    }
    let me = Value::Inst(phi);
    f.block(b).insts.iter().any(|&u| {
        let i = f.inst(u);
        match &i.op {
            Op::Load { .. } => i.args[0] == me,
            Op::Store { .. } => i.args[1] == me,
            Op::Bin(BinOp::UDiv | BinOp::SDiv | BinOp::URem | BinOp::SRem, _) => i.args[1] == me,
            _ => false,
        }
    })
}

/// LLVM's `SpeculativelyExecuteBB`: `then`, an arm of `b`'s conditional branch of one cheap
/// instruction that jumps to the other successor, hoisted into `b`; the successor's `phi`s
/// given `select`s of the condition from both ways. Whether it did.
fn speculatively_execute(f: &mut Function, b: BlockId, then: BlockId) -> bool {
    let Some(bi) = f.terminator(b) else { return false };
    let Op::CondBr(s0, _) = f.inst(bi).op else { return false };
    let invert = then != s0;
    let Some(Op::Br(end)) = f.terminator(then).map(|t| f.inst(t).op.clone()) else { return false };
    let body: Vec<InstId> = f.block(then).insts[..f.block(then).insts.len() - 1].to_vec();
    if body.len() > 1 {
        return false;
    }
    let mut speculated = body.len();
    if let Some(&i) = body.first() {
        let inst = f.inst(i);
        if !safe_to_speculate(inst) || speculation_cost(inst) > PHI_FOLDING_BUDGET {
            return false;
        }
        // an operand defined in `b` for nothing but this is as good as speculated too
        let mut counts: Vec<(InstId, usize)> = Vec::new();
        for a in &inst.args {
            if let Value::Inst(d) = a
                && f.block(b).insts.contains(d)
            {
                match counts.iter_mut().find(|(x, _)| x == d) {
                    Some(c) => c.1 += 1,
                    None => counts.push((*d, 1)),
                }
            }
        }
        for (d, n) in counts {
            let uses: usize = f.walk().map(|(_, u)| f.inst(u).args.iter().filter(|a| **a == Value::Inst(d)).count()).sum();
            if uses == n {
                speculated += 1;
                if speculated > 1 {
                    return false;
                }
            }
        }
    }
    // validateAndCostRequiredSelects
    let mut cost = 0;
    let mut rewritable = false;
    for pn in phis(f, end) {
        let inst = f.inst(pn);
        let (Some(orig), Some(tv)) = (incoming(inst, b), incoming(inst, then)) else { return false };
        if orig == tv {
            continue;
        }
        cost += 1;
        if always_undefined(f, orig, pn, end) || always_undefined(f, tv, pn, end) {
            return false;
        }
        rewritable = true;
    }
    if !rewritable || cost > PHI_FOLDING_BUDGET {
        return false;
    }
    let cond = f.inst(bi).args[0].clone();
    let at = f.block(b).insts.len() - 1;
    f.block_mut(b).insts.splice(at..at, body.iter().copied());
    f.block_mut(then).insts.drain(..body.len());
    let mut names = f.names();
    for pn in phis(f, end) {
        let inst = f.inst(pn).clone();
        let (orig, tv) = (incoming(&inst, b).unwrap().clone(), incoming(&inst, then).unwrap().clone());
        if orig == tv {
            continue;
        }
        let (t, e) = if invert { (orig, tv) } else { (tv, orig) };
        let name = f.unique_name("spec.select", &mut names);
        let sel = f.new_inst(Inst { op: Op::Select(Default::default()), ty: inst.ty.clone(), args: vec![cond.clone(), t, e], name: Some(name) });
        let at = f.block(b).insts.len() - 1;
        f.block_mut(b).insts.insert(at, sel);
        let blocks = phi_blocks(&inst).to_vec();
        let phi = f.inst_mut(pn);
        for (k, &x) in blocks.iter().enumerate() {
            if x == b || x == then {
                phi.args[k] = Value::Inst(sel);
            }
        }
    }
    true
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
    // isSpecialTerminator
    if matches!(f.inst(pt).op, Op::Invoke { .. } | Op::CatchSwitch { .. } | Op::CatchRet(_) | Op::CleanupRet(_) | Op::Resume) {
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
            // gatherIncomingValuesToPhi: the value each of b's predecessors already gives
            let mut known: Vec<(BlockId, Option<Value>)> = Vec::new();
            for &p in &order {
                if !known.iter().any(|k| k.0 == p) {
                    known.push((p, None));
                }
            }
            for (&ib, v) in phi_blocks(f.inst(pn)).iter().zip(&f.inst(pn).args) {
                if !undef(v)
                    && let Some(k) = known.iter_mut().find(|k| k.0 == ib)
                {
                    k.1 = Some(v.clone());
                }
            }
            // selectIncomingValueForBlock: an undef from a block with a value takes it
            let mut added = Vec::new();
            for (v, p) in add {
                let slot = known.iter_mut().find(|k| k.0 == p);
                let v = match slot {
                    Some(k) if !undef(&v) => {
                        k.1 = Some(v.clone());
                        v
                    }
                    Some(k) => k.1.clone().unwrap_or(v),
                    None => v,
                };
                added.push((v, p));
            }
            let pn_inst = f.inst_mut(pn);
            for (v, p) in added {
                pn_inst.args.push(v);
                if let Op::Phi { blocks, .. } = &mut pn_inst.op {
                    blocks.push(p);
                }
            }
            // replaceUndefValuesInPhi: the undefs of those blocks their value; undef and poison
            // both left of the others, all undef
            let blocks_now = phi_blocks(f.inst(pn)).to_vec();
            let mut true_undef = Vec::new();
            for (k, ib) in blocks_now.iter().enumerate() {
                if !undef(&f.inst(pn).args[k]) {
                    continue;
                }
                match known.iter().find(|x| x.0 == *ib) {
                    Some((_, Some(v))) => f.inst_mut(pn).args[k] = v.clone(),
                    Some((_, None)) => true_undef.push(k),
                    None => {}
                }
            }
            let poisons = true_undef.iter().filter(|&&k| f.inst(pn).args[k].as_const().is_some_and(super::fold::is_poison)).count();
            if poisons != 0 && poisons != true_undef.len() {
                let ty = f.inst(pn).ty.clone();
                for k in true_undef {
                    f.inst_mut(pn).args[k] = Value::Const(Constant::undef(ty.clone()));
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
    fn undef_from_a_block_with_a_value() {
        check("simplifycfg", include_str!("../../tests/opt/simplifycfg/undefmerge.ll"), include_str!("../../tests/opt/simplifycfg/undefmerge.expected.ll"));
    }

    #[test]
    fn invoke_of_nounwind() {
        check("simplifycfg", include_str!("../../tests/opt/simplifycfg/invoke.ll"), include_str!("../../tests/opt/simplifycfg/invoke.expected.ll"));
    }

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

    #[test]
    fn selects() {
        check("simplifycfg", include_str!("../../tests/opt/simplifycfg/select.ll"), include_str!("../../tests/opt/simplifycfg/select.expected.ll"));
    }

    #[test]
    fn hoisting() {
        check("simplifycfg", include_str!("../../tests/opt/simplifycfg/hoist.ll"), include_str!("../../tests/opt/simplifycfg/hoist.expected.ll"));
    }

    #[test]
    fn common_dest() {
        check("simplifycfg", include_str!("../../tests/opt/simplifycfg/common.ll"), include_str!("../../tests/opt/simplifycfg/common.expected.ll"));
    }

    #[test]
    fn indirect_branches() {
        check("simplifycfg", include_str!("../../tests/opt/simplifycfg/indirectbr.ll"), include_str!("../../tests/opt/simplifycfg/indirectbr.expected.ll"));
    }

    #[test]
    fn deoptimize() {
        check("simplifycfg", include_str!("../../tests/opt/simplifycfg/deoptimize.ll"), include_str!("../../tests/opt/simplifycfg/deoptimize.expected.ll"));
    }
}
