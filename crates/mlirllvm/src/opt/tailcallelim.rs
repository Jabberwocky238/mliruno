//! `tailcallelim` (LLVM's `TailCallElimPass`): a function calling itself just before it returns
//! jumps back to its start instead.
//!
//! First calls that cannot touch the function's stack (no `alloca` or `byval` argument reaches
//! them, none has escaped before them) are marked `tail` (LLVM's `markTails`). Then each `tail`
//! call of the function itself followed only by its return (or by what can go before it, or by
//! one associative operation on its result, which then accumulates in a `phi`) becomes a branch
//! to the old entry, now `tailrecurse`, its arguments `phi`s (`<arg>.tr`) of the call's.
//!
//! What is known of a call is what is written on it and on its callee's parameters (attribute
//! groups are not kept): a call does not capture an argument marked `nocapture` /
//! `captures(none)` there, and only reads memory when marked `readonly` / `readnone` /
//! `memory(read)` / `memory(none)` on the call.
//! Not: `byval` arguments of an eliminated call (left alone).

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::dom::DomTree;
use super::simplify::{Query, simplify};
use super::simplifycfg::{delete_block, phis, remove_predecessor};
use super::{Context, FunctionPass};
use crate::ir::{Attr, BinOp, BlockId, CastOp, ConstKind, Constant, Function, Inst, InstId, Module, Op, ParamAttrs, Tail, Type, Value};

pub struct TailCallElim;

impl FunctionPass for TailCallElim {
    fn name(&self) -> &str {
        "tailcallelim"
    }

    fn run(&self, f: &mut Function, cx: &Context<'_>) -> bool {
        run(f, cx.module)
    }
}

pub fn run(f: &mut Function, module: &Module) -> bool {
    if f.is_declaration() {
        return false;
    }
    let mut changed = mark_tails(f, module);
    if f.vararg || !static_allocas(f) {
        return changed;
    }
    let mut tre = Eliminator::default();
    let mut k = 0;
    while k < f.layout.len() {
        let b = f.layout[k];
        changed |= tre.process_block(f, b);
        k = f.layout.iter().position(|&x| x == b).map_or(k, |p| p + 1);
    }
    tre.finalize(f);
    changed
}

/// The call's callee, if a function named.
fn callee(inst: &Inst) -> Option<&str> {
    let Op::Call(_) = inst.op else { return None };
    match &inst.args[0] {
        Value::Const(Constant { kind: ConstKind::Global(n), .. }) => Some(n),
        _ => None,
    }
}

/// Whether call `i` has one of the function attributes `attrs`, on it or on its callee (LLVM's
/// `CallBase::hasFnAttr`).
fn call_has(module: &Module, f: &Function, i: InstId, attrs: &[&str]) -> bool {
    attrs.iter().any(|a| module.call_has(f, i, a))
}

/// Whether every `alloca` is in the entry block with a constant count (LLVM's `canTRE`).
fn static_allocas(f: &Function) -> bool {
    let entry = f.entry();
    f.walk().all(|(b, i)| {
        let inst = f.inst(i);
        !matches!(inst.op, Op::Alloca { .. }) || (Some(b) == entry && inst.args.first().is_none_or(|a| a.as_const().is_some_and(|c| matches!(c.kind, ConstKind::Int(_)))))
    })
}

/// What the function's stack reaches (LLVM's `AllocaDerivedValueTracker`): the calls given an
/// address of it, the instructions after which it may be reached from elsewhere.
#[derive(Default)]
struct Tracker {
    users: BTreeSet<InstId>,
    escapes: BTreeSet<InstId>,
}

impl Tracker {
    fn walk(&mut self, f: &Function, module: &Module, root: Value, uses: &[Vec<(InstId, usize)>], seen: &mut BTreeSet<(InstId, usize)>) {
        let mut work: Vec<(InstId, usize)> = Vec::new();
        let add = |v: &Value, work: &mut Vec<(InstId, usize)>, seen: &mut BTreeSet<(InstId, usize)>| {
            let list: &[(InstId, usize)] = match v {
                Value::Inst(i) => &uses[i.0 as usize],
                Value::Arg(n) => &uses[f.insts.len() + *n as usize],
                Value::Const(_) => &[],
            };
            for &u in list {
                if seen.insert(u) {
                    work.push(u);
                }
            }
        };
        add(&root, &mut work, seen);
        while let Some((i, n)) = work.pop() {
            let inst = f.inst(i);
            match &inst.op {
                Op::Call(c) | Op::Invoke { call: c, .. } => {
                    let arg = n.checked_sub(1);
                    let attrs = arg.and_then(|k| c.attrs.args.get(k));
                    if attrs.is_some_and(|a| a.byval().is_some()) {
                        continue;
                    }
                    // on the call, or on the callee's declaration (LLVM's `doesNotCapture`)
                    let declared = callee(inst).and_then(|name| module.functions.iter().find(|g| g.name == name)).and_then(|g| arg.and_then(|k| g.params.get(k))).map(|p| &p.attrs);
                    let no_capture = |a: &ParamAttrs| a.0.iter().any(|x| matches!(x, Attr::Other(s) if s == "nocapture" || s == "captures(none)"));
                    let nocapture = attrs.is_some_and(no_capture) || declared.is_some_and(no_capture);
                    self.users.insert(i);
                    if !nocapture && !call_has(module, f, i, &["readonly", "readnone", "memory(read)", "memory(none)"]) {
                        self.escapes.insert(i);
                    }
                    if nocapture {
                        continue;
                    }
                }
                Op::Load { .. } => continue,
                Op::Store { .. } => {
                    if n == 0 {
                        self.escapes.insert(i);
                    }
                    continue;
                }
                Op::Cast(CastOp::BitCast | CastOp::AddrSpaceCast, _) | Op::Gep { .. } | Op::Phi { .. } | Op::Select(_) => {}
                _ => {
                    self.escapes.insert(i);
                }
            }
            add(&Value::Inst(i), &mut work, seen);
        }
    }
}

/// LLVM's `markTails`.
fn mark_tails(f: &mut Function, module: &Module) -> bool {
    if f.walk().any(|(_, i)| call_has(module, f, i, &["returns_twice"])) {
        return false;
    }
    // each value's uses: instructions' by id, then the parameters'
    let mut uses: Vec<Vec<(InstId, usize)>> = vec![Vec::new(); f.insts.len() + f.params.len()];
    for (_, i) in f.walk() {
        for (n, a) in f.inst(i).args.iter().enumerate() {
            match a {
                Value::Inst(d) => uses[d.0 as usize].push((i, n)),
                Value::Arg(k) => uses[f.insts.len() + *k as usize].push((i, n)),
                Value::Const(_) => {}
            }
        }
    }
    let mut tracker = Tracker::default();
    let mut seen = BTreeSet::new();
    for (k, p) in f.params.iter().enumerate() {
        if p.attrs.byval().is_some() {
            tracker.walk(f, module, Value::Arg(k as u32), &uses, &mut seen);
        }
    }
    for (_, i) in f.walk().collect::<Vec<_>>() {
        if matches!(f.inst(i).op, Op::Alloca { .. }) {
            tracker.walk(f, module, Value::Inst(i), &uses, &mut seen);
        }
    }
    // each block: 0 not visited, 1 visited with nothing escaped, 2 after an escape
    let mut visited = vec![0u8; f.blocks.len()];
    let (mut unescaped, mut escaped_list): (Vec<BlockId>, Vec<BlockId>) = (Vec::new(), Vec::new());
    let mut deferred: Vec<(BlockId, InstId)> = Vec::new();
    let mut b = f.entry();
    let mut escaped = 1u8;
    while let Some(bb) = b {
        for &i in &f.block(bb).insts {
            if tracker.escapes.contains(&i) {
                escaped = 2;
            }
            let inst = f.inst(i);
            let Op::Call(c) = &inst.op else { continue };
            if matches!(c.tail, Tail::Tail | Tail::MustTail) || callee(inst).is_some_and(|n| n.starts_with("llvm.stackrestore")) {
                continue;
            }
            if c.tail != Tail::NoTail && escaped == 1 && !tracker.users.contains(&i) {
                deferred.push((bb, i));
            }
        }
        for s in f.successors(bb) {
            if visited[s.0 as usize] < escaped {
                visited[s.0 as usize] = escaped;
                if escaped == 2 { escaped_list.push(s) } else { unescaped.push(s) }
            }
        }
        b = None;
        if let Some(s) = escaped_list.pop() {
            b = Some(s);
            escaped = 2;
        } else {
            while let Some(s) = unescaped.pop() {
                if visited[s.0 as usize] == 1 {
                    b = Some(s);
                    escaped = 1;
                    break;
                }
            }
        }
    }
    let mut changed = false;
    for (bb, i) in deferred {
        if visited[bb.0 as usize] != 2 {
            if let Op::Call(c) = &mut f.inst_mut(i).op {
                c.tail = Tail::Tail;
            }
            changed = true;
        }
    }
    changed
}

/// Whether `inst` may write memory, throw or not return (LLVM's `mayHaveSideEffects`).
fn side_effects(inst: &Inst) -> bool {
    match &inst.op {
        Op::Store { .. } | Op::Call(_) | Op::Invoke { .. } | Op::AtomicRmw { .. } | Op::CmpXchg { .. } | Op::Fence(_) | Op::VaArg | Op::Resume | Op::Unreachable => true,
        Op::Load { volatile, atomic, .. } => *volatile || atomic.is_some(),
        _ => false,
    }
}

/// LLVM's `canMoveAboveCall`: a load not (the call may write what it reads).
fn can_move_above(f: &Function, i: InstId, call: InstId) -> bool {
    let inst = f.inst(i);
    if callee(inst).is_some_and(|n| n.starts_with("llvm.lifetime.end")) {
        return true;
    }
    if side_effects(inst) || matches!(inst.op, Op::Load { .. }) {
        return false;
    }
    !inst.args.contains(&Value::Inst(call))
}

/// Whether `a op b` is `(a op b) op c` regrouped (LLVM's `isAssociative`, with commutative).
fn associative(inst: &Inst) -> bool {
    match inst.op {
        Op::Bin(BinOp::Add | BinOp::Mul | BinOp::And | BinOp::Or | BinOp::Xor, _) => true,
        Op::Bin(BinOp::FAdd | BinOp::FMul, fl) => fl.fmf.reassoc && fl.fmf.nsz,
        _ => false,
    }
}

/// The value `x op it` is `x` for (LLVM's `ConstantExpr::getIdentity`: `fadd`'s is `-0.0`).
fn identity(inst: &Inst) -> Constant {
    let Op::Bin(op, _) = inst.op else { unreachable!("an associative operation") };
    // of a vector, each element's
    let ty = inst.ty.scalar();
    let w = ty.int_bits().unwrap_or(0);
    let e = match op {
        BinOp::Mul => Constant::int(w, 1),
        BinOp::And => Constant::int(w, u128::MAX),
        BinOp::FAdd => super::fold::make_float(ty, -0.0).expect("a float"),
        BinOp::FMul => super::fold::make_float(ty, 1.0).expect("a float"),
        _ => Constant::int(w, 0),
    };
    match &inst.ty {
        Type::Vector { .. } => Constant { ty: inst.ty.clone(), kind: crate::ir::ConstKind::Splat(alloc::boxed::Box::new(e)) }.canonical(),
        _ => e,
    }
}

/// LLVM's `canTransformAccumulatorRecursion`.
fn accumulates(f: &Function, i: InstId, call: InstId) -> bool {
    let inst = f.inst(i);
    if !associative(inst) {
        return false;
    }
    let c = Value::Inst(call);
    if (inst.args[0] == c) == (inst.args[1] == c) {
        return false;
    }
    let users = f.users(&Value::Inst(i));
    let uses: usize = users.iter().map(|&u| f.inst(u).args.iter().filter(|a| **a == Value::Inst(i)).count()).sum();
    uses == 1 && matches!(f.inst(users[0]).op, Op::Ret)
}

/// LLVM's `TailRecursionEliminator`: what the eliminations so far made.
#[derive(Default)]
struct Eliminator {
    header: Option<BlockId>,
    /// The blocks that branch to the header, in the order their branches were made.
    header_preds: Vec<BlockId>,
    args: Vec<InstId>,
    /// `ret.tr` and `ret.known.tr`
    ret: Option<(InstId, InstId)>,
    selects: Vec<InstId>,
    acc: Option<InstId>,
    acc_inst: Option<InstId>,
    names: BTreeSet<String>,
}

impl Eliminator {
    /// LLVM's `findTRECandidate`: the last call of the function itself in `b`, if `tail`.
    fn candidate(f: &Function, b: BlockId) -> Option<InstId> {
        let insts = &f.block(b).insts;
        if insts.len() < 2 {
            return None;
        }
        let call = insts.iter().rev().copied().find(|&i| callee(f.inst(i)) == Some(f.name.as_str()))?;
        let Op::Call(c) = &f.inst(call).op else { return None };
        matches!(c.tail, Tail::Tail | Tail::MustTail).then_some(call)
    }

    fn new_phi(&mut self, f: &mut Function, ty: Type, base: &str) -> InstId {
        let name = f.unique_name(base, &mut self.names);
        f.new_inst(Inst { op: Op::Phi { blocks: Vec::new(), fmf: Default::default() }, ty, args: Vec::new(), name: Some(name) })
    }

    /// LLVM's `createTailRecurseLoopHeader`.
    fn create_header(&mut self, f: &mut Function) {
        self.names = f.names();
        let header = f.entry().expect("a body");
        let name = f.block_mut(header).name.take();
        let entry = f.new_block(name);
        f.layout.insert(0, entry);
        let tr = f.unique_name("tailrecurse", &mut self.names);
        f.block_mut(header).name = Some(tr);
        for i in f.block(header).insts.clone() {
            let inst = f.inst(i);
            if matches!(inst.op, Op::Alloca { .. }) && inst.args.first().is_none_or(|a| a.as_const().is_some()) {
                f.remove(header, i);
                f.block_mut(entry).insts.push(i);
            }
        }
        f.push(entry, Inst { op: Op::Br(header), ty: Type::Void, args: Vec::new(), name: None });
        self.header_preds.push(entry);
        let mut at = 0;
        for k in 0..f.params.len() {
            let base = alloc::format!("{}.tr", f.params[k].name.as_deref().unwrap_or(""));
            let phi = self.new_phi(f, f.params[k].ty.clone(), &base);
            f.block_mut(header).insts.insert(at, phi);
            at += 1;
            f.replace_all_uses(&Value::Arg(k as u32), &Value::Inst(phi));
            add_incoming(f, phi, Value::Arg(k as u32), entry);
            self.args.push(phi);
        }
        if !f.ret.is_void() {
            let ret = self.new_phi(f, f.ret.clone(), "ret.tr");
            let known = self.new_phi(f, Type::Int(1), "ret.known.tr");
            f.block_mut(header).insts.insert(at, ret);
            f.block_mut(header).insts.insert(at + 1, known);
            add_incoming(f, ret, Value::Const(Constant::poison(f.ret.clone())), entry);
            add_incoming(f, known, Value::Const(Constant::bool(false)), entry);
            self.ret = Some((ret, known));
        }
        self.header = Some(header);
    }

    /// LLVM's `insertAccumulator`.
    fn insert_accumulator(&mut self, f: &mut Function, acc_inst: InstId) {
        self.acc_inst = Some(acc_inst);
        let header = self.header.expect("a header");
        let acc = self.new_phi(f, f.ret.clone(), "accumulator.tr");
        f.block_mut(header).insts.insert(0, acc);
        // the header's predecessors, the latest edge first (LLVM's use-list order); not yet `b`,
        // whose edge is not made
        let preds: Vec<BlockId> = self.header_preds.iter().rev().copied().collect();
        let entry = f.entry().expect("a body");
        for p in preds {
            let v = if p == entry { Value::Const(identity(f.inst(acc_inst))) } else { Value::Inst(acc) };
            add_incoming(f, acc, v, p);
        }
        self.acc = Some(acc);
    }

    /// LLVM's `eliminateCall`.
    fn eliminate(&mut self, f: &mut Function, call: InstId) -> bool {
        let b = f.walk().find(|&(_, i)| i == call).map(|(b, _)| b).expect("in a block");
        let ret = f.terminator(b).expect("a return");
        let insts = f.block(b).insts.clone();
        let pos = insts.iter().position(|&i| i == call).expect("in its block");
        let mut acc_inst = None;
        for &i in &insts[pos + 1..insts.len() - 1] {
            if can_move_above(f, i, call) {
                continue;
            }
            if self.acc.is_some() || !accumulates(f, i, call) {
                return false;
            }
            acc_inst = Some(i);
        }
        if self.header.is_none() {
            self.create_header(f);
        }
        let header = self.header.expect("a header");
        let call_args: Vec<Value> = f.inst(call).call_args().to_vec();
        for (k, a) in call_args.into_iter().enumerate() {
            add_incoming(f, self.args[k], a, b);
        }
        if let Some(ai) = acc_inst {
            self.insert_accumulator(f, ai);
            let acc = self.acc.expect("an accumulator");
            let inst = f.inst_mut(ai);
            let k = usize::from(inst.args[0] != Value::Inst(call));
            inst.args[k] = Value::Inst(acc);
            if let Op::Bin(_, fl) = &mut inst.op {
                fl.int = Default::default();
                fl.fmf.nnan = false;
                fl.fmf.ninf = false;
            }
        }
        if let Some((rp, known)) = self.ret {
            let rv = f.inst(ret).args[0].clone();
            if rv == Value::Inst(call) || acc_inst.is_some() {
                add_incoming(f, rp, Value::Inst(rp), b);
                add_incoming(f, known, Value::Inst(known), b);
            } else {
                let name = f.unique_name("current.ret.tr", &mut self.names);
                let ty = f.ret.clone();
                let si = f.new_inst(Inst { op: Op::Select(Default::default()), ty, args: vec![Value::Inst(known), Value::Inst(rp), rv], name: Some(name) });
                let at = f.block(b).insts.len() - 1;
                f.block_mut(b).insts.insert(at, si);
                self.selects.push(si);
                add_incoming(f, rp, Value::Inst(si), b);
                add_incoming(f, known, Value::Const(Constant::bool(true)), b);
            }
            if let Some(acc) = self.acc {
                add_incoming(f, acc, Value::Inst(acc_inst.unwrap_or(acc)), b);
            }
        }
        f.remove(b, ret);
        f.remove(b, call);
        f.push(b, Inst { op: Op::Br(header), ty: Type::Void, args: Vec::new(), name: None });
        self.header_preds.push(b);
        true
    }

    /// LLVM's `processBlock`.
    fn process_block(&mut self, f: &mut Function, b: BlockId) -> bool {
        let Some(t) = f.terminator(b) else { return false };
        match f.inst(t).op {
            Op::Br(succ) => {
                let first = f.block(succ).insts.iter().copied().find(|&i| !f.is_phi(i));
                let Some(ret) = first.filter(|&r| matches!(f.inst(r).op, Op::Ret)) else { return false };
                let Some(call) = Self::candidate(f, b) else { return false };
                fold_return(f, ret, succ, b);
                if f.layout.iter().all(|&p| !f.successors(p).contains(&succ)) {
                    delete_block(f, succ);
                }
                self.eliminate(f, call);
                true
            }
            Op::Ret => match Self::candidate(f, b) {
                Some(call) => self.eliminate(f, call),
                None => false,
            },
            _ => false,
        }
    }

    /// LLVM's `cleanupAndFinalize`.
    fn finalize(&mut self, f: &mut Function) {
        if !self.args.is_empty() {
            let dt = DomTree::of(f);
            let header = self.header.expect("a header");
            for &phi in &self.args {
                let v = simplify(&Query { f, dt: &dt, at: phi }, phi);
                if let Some(v) = v {
                    f.replace_all_uses(&Value::Inst(phi), &v);
                    f.remove(header, phi);
                }
            }
        }
        let Some((rp, known)) = self.ret else { return };
        let header = self.header.expect("a header");
        let rets: Vec<(BlockId, InstId)> = f.layout.iter().filter_map(|&b| f.terminator(b).filter(|&t| matches!(f.inst(t).op, Op::Ret)).map(|t| (b, t))).collect();
        if self.selects.is_empty() {
            f.remove(header, rp);
            f.remove(header, known);
            let (Some(acc), Some(ai)) = (self.acc, self.acc_inst) else { return };
            for (b, r) in rets {
                let rv = f.inst(r).args[0].clone();
                let new = self.clone_acc(f, ai, acc, rv);
                let at = f.block(b).insts.len() - 1;
                f.block_mut(b).insts.insert(at, new);
                f.inst_mut(r).args[0] = Value::Inst(new);
            }
        } else {
            for (b, r) in rets {
                let rv = f.inst(r).args[0].clone();
                let name = f.unique_name("current.ret.tr", &mut self.names);
                let si = f.new_inst(Inst { op: Op::Select(Default::default()), ty: f.ret.clone(), args: vec![Value::Inst(known), Value::Inst(rp), rv], name: Some(name) });
                let at = f.block(b).insts.len() - 1;
                f.block_mut(b).insts.insert(at, si);
                self.selects.push(si);
                f.inst_mut(r).args[0] = Value::Inst(si);
            }
            let (Some(acc), Some(ai)) = (self.acc, self.acc_inst) else { return };
            for si in self.selects.clone() {
                let fv = f.inst(si).args[2].clone();
                let new = self.clone_acc(f, ai, acc, fv);
                let (b, _) = f.walk().find(|&(_, i)| i == si).expect("in a block");
                let at = f.block(b).insts.iter().position(|&i| i == si).expect("in its block");
                f.block_mut(b).insts.insert(at, new);
                f.inst_mut(si).args[2] = Value::Inst(new);
            }
        }
    }

    /// A copy of the accumulating instruction (`accumulator.ret.tr`), its operand other than
    /// the accumulator `v`; in no block.
    fn clone_acc(&mut self, f: &mut Function, ai: InstId, acc: InstId, v: Value) -> InstId {
        let mut inst = f.inst(ai).clone();
        let k = usize::from(inst.args[0] == Value::Inst(acc));
        inst.args[k] = v;
        inst.name = Some(f.unique_name("accumulator.ret.tr", &mut self.names));
        f.new_inst(inst)
    }
}

fn add_incoming(f: &mut Function, phi: InstId, v: Value, b: BlockId) {
    let inst = f.inst_mut(phi);
    if let Op::Phi { blocks, .. } = &mut inst.op {
        blocks.push(b);
    }
    inst.args.push(v);
}

/// LLVM's `FoldReturnIntoUncondBranch`: `pred`'s branch to `b` becomes a copy of `b`'s return,
/// its value through `b`'s phis.
fn fold_return(f: &mut Function, ret: InstId, b: BlockId, pred: BlockId) {
    let mut new = f.inst(ret).clone();
    let ps = phis(f, b);
    for a in &mut new.args {
        if let Value::Inst(p) = a
            && ps.contains(p)
        {
            let inst = f.inst(*p);
            let Op::Phi { blocks, .. } = &inst.op else { continue };
            let k = blocks.iter().position(|&x| x == pred).expect("an entry for each predecessor");
            *a = inst.args[k].clone();
        }
    }
    let t = f.terminator(pred).expect("a branch");
    remove_predecessor(f, b, pred);
    f.remove(pred, t);
    f.push(pred, new);
}

#[cfg(test)]
mod tests {
    use super::super::check;

    #[test]
    fn recursion() {
        check("tailcallelim", include_str!("../../tests/opt/tailcallelim/recursion.ll"), include_str!("../../tests/opt/tailcallelim/recursion.expected.ll"));
    }

    #[test]
    fn vector_and_no_argument_accumulators() {
        check("tailcallelim", include_str!("../../tests/opt/tailcallelim/vectoracc.ll"), include_str!("../../tests/opt/tailcallelim/vectoracc.expected.ll"));
    }

    #[test]
    fn accumulator() {
        check("tailcallelim", include_str!("../../tests/opt/tailcallelim/accumulator.ll"), include_str!("../../tests/opt/tailcallelim/accumulator.expected.ll"));
    }

    #[test]
    fn marks() {
        check("tailcallelim", include_str!("../../tests/opt/tailcallelim/marks.ll"), include_str!("../../tests/opt/tailcallelim/marks.expected.ll"));
    }

    #[test]
    fn declared() {
        check("tailcallelim", include_str!("../../tests/opt/tailcallelim/declared.ll"), include_str!("../../tests/opt/tailcallelim/declared.expected.ll"));
    }

    #[test]
    fn attribute_groups() {
        check("tailcallelim", include_str!("../../tests/opt/tailcallelim/groups.ll"), include_str!("../../tests/opt/tailcallelim/groups.expected.ll"));
    }
}
