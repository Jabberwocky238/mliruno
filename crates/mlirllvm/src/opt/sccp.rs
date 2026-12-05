//! `sccp` (LLVM's `SCCPPass`): sparse conditional constant propagation. Each value is found to
//! be a constant, in a range of integers, not some constant, or anything (LLVM's
//! `ValueLatticeElement`), only over the edges that can be taken; then what is constant is
//! replaced by it, blocks that cannot run are dropped, branches that cannot be taken go, and
//! what the ranges prove is written down (`nuw` / `nsw` / `nneg`, signed operations made
//! unsigned, a function's result `range`).
//!
//! As LLVM, a value compared or switched on is copied on the edges the comparison decides
//! (LLVM's `PredicateInfo`, `bitcast`s to the same type), so that what is known of it there is
//! known; the copies go at the end.
//!
//! Not (yet): `llvm.assume`, aggregates (each is anything), constant `getelementptr`s, calls
//! folded on constants but those of the intrinsics LLVM works out ranges of (min / max, `abs`,
//! saturating arithmetic), loads but of a `constant` global's whole initializer, `!range`.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering as Ord;

use super::dom::DomTree;
use super::fold;
use super::instcombine::canonical;
use super::range::Range;
use super::simplify::{Query, RECURSION, removable};
use super::simplifycfg::{phis, remove_predecessor};
use super::uses::Uses;
use crate::codegen::Layout;
use super::{Context, FunctionPass};
use crate::ir::{Attr, BinOp, BlockId, CastOp, ConstKind, Constant, Flags, Function, IPred, Inst, InstId, Module, Op, Tail, Type, Value};

pub struct Sccp;

impl FunctionPass for Sccp {
    fn name(&self) -> &str {
        "sccp"
    }

    fn run(&self, f: &mut Function, cx: &Context<'_>) -> bool {
        run(f, cx)
    }
}

// ---------------------------------------------------------------- the lattice

#[derive(Clone, Debug, PartialEq)]
enum Lattice {
    Unknown,
    Undef,
    Const(Constant),
    NotConst(Constant),
    /// A range; `undef` it may also be; how many times it grew.
    Range { r: Range, undef: bool, ext: u32 },
    Over,
}

#[derive(Clone, Copy, Default)]
struct Merge {
    may_undef: bool,
    check_widen: bool,
    max_steps: u32,
}

impl Merge {
    fn widen(steps: u32) -> Merge {
        Merge { may_undef: false, check_widen: true, max_steps: steps }
    }
}

const MAX_RANGE_EXTENSIONS: u32 = 10;

/// An integer constant's width and value.
fn int_of(c: &Constant) -> Option<(u32, u128)> {
    if !c.ty.is_int() {
        return None;
    }
    fold::int(c)
}

fn is_undef(c: &Constant) -> bool {
    matches!(c.kind, ConstKind::Undef | ConstKind::Poison)
}

/// LLVM's `Constant::toConstantRange` of an integer constant.
fn const_range(c: &Constant, w: u32) -> Range {
    match int_of(c) {
        Some((_, v)) => Range::single(w, v),
        None => Range::full(w),
    }
}

impl Lattice {
    fn of_const(c: &Constant) -> Lattice {
        let mut l = Lattice::Unknown;
        l.mark_constant(c, false);
        l
    }

    fn range(r: Range, may_undef: bool) -> Lattice {
        if r.is_full() {
            return Lattice::Over;
        }
        if r.is_empty() {
            return if may_undef { Lattice::Undef } else { Lattice::Unknown };
        }
        let mut l = Lattice::Unknown;
        l.mark_range(r, Merge { may_undef, ..Merge::default() });
        l
    }

    fn is_unknown_or_undef(&self) -> bool {
        matches!(self, Lattice::Unknown | Lattice::Undef)
    }

    fn is_range(&self, undef_allowed: bool) -> bool {
        match self {
            Lattice::Range { r, undef, .. } => !*undef || undef_allowed || r.single_element().is_some(),
            _ => false,
        }
    }

    fn get_range(&self) -> Option<&Range> {
        match self {
            Lattice::Range { r, .. } => Some(r),
            _ => None,
        }
    }

    fn ext(&self) -> u32 {
        match self {
            Lattice::Range { ext, .. } => *ext,
            _ => 0,
        }
    }

    fn set_ext(&mut self, n: u32) {
        if let Lattice::Range { ext, .. } = self {
            *ext = n;
        }
    }

    /// SCCP's `isConstant`: a constant, or a range of one value.
    fn is_constant(&self) -> bool {
        match self {
            Lattice::Const(_) => true,
            Lattice::Range { r, .. } => r.single_element().is_some(),
            _ => false,
        }
    }

    /// SCCP's `isOverdefined`.
    fn is_overdefined(&self) -> bool {
        !self.is_unknown_or_undef() && !self.is_constant()
    }

    fn as_range(&self, w: u32, undef_allowed: bool) -> Range {
        if self.is_range(undef_allowed) {
            return *self.get_range().expect("a range");
        }
        match self {
            Lattice::Const(c) => const_range(c, w),
            Lattice::Unknown => Range::empty(w),
            _ => Range::full(w),
        }
    }

    /// SCCP's `getConstant`.
    fn constant(&self, ty: &Type) -> Option<Constant> {
        match self {
            Lattice::Const(c) => Some(c.clone()),
            Lattice::Range { r, .. } => r.single_element().map(|v| Constant::int(r.width(), v)).filter(|_| ty.is_int()),
            _ => None,
        }
    }

    fn mark_overdefined(&mut self) -> bool {
        if *self == Lattice::Over {
            return false;
        }
        *self = Lattice::Over;
        true
    }

    fn mark_undef(&mut self) -> bool {
        if *self == Lattice::Undef {
            return false;
        }
        *self = Lattice::Undef;
        true
    }

    fn mark_constant(&mut self, c: &Constant, may_undef: bool) -> bool {
        if is_undef(c) {
            return self.mark_undef();
        }
        if matches!(self, Lattice::Const(_)) {
            return false;
        }
        if let Some((w, v)) = int_of(c) {
            return self.mark_range(Range::single(w, v), Merge { may_undef, ..Merge::default() });
        }
        *self = Lattice::Const(c.clone());
        true
    }

    fn mark_not_constant(&mut self, c: &Constant) -> bool {
        if let Some((w, v)) = int_of(c) {
            return self.mark_range(Range::new(w, v.wrapping_add(1), v), Merge::default());
        }
        if is_undef(c) {
            return false;
        }
        if matches!(self, Lattice::NotConst(_)) {
            return false;
        }
        *self = Lattice::NotConst(c.clone());
        true
    }

    fn mark_range(&mut self, new: Range, o: Merge) -> bool {
        if new.is_full() {
            return self.mark_overdefined();
        }
        let incl = matches!(self, Lattice::Undef | Lattice::Range { undef: true, .. }) || o.may_undef;
        if let Lattice::Range { r, undef, ext } = self {
            let old = *undef;
            *undef = incl;
            if *r == new {
                return *undef != old;
            }
            *ext += 1;
            if o.check_widen && *ext > o.max_steps {
                return self.mark_overdefined();
            }
            *r = new;
            return true;
        }
        *self = Lattice::Range { r: new, undef: incl, ext: 0 };
        true
    }

    fn merge_in(&mut self, rhs: &Lattice, mut o: Merge) -> bool {
        if *rhs == Lattice::Unknown || *self == Lattice::Over {
            return false;
        }
        if *rhs == Lattice::Over {
            self.mark_overdefined();
            return true;
        }
        if *self == Lattice::Undef {
            return match rhs {
                Lattice::Undef => false,
                Lattice::Const(c) => self.mark_constant(&c.clone(), true),
                Lattice::Range { r, .. } => {
                    o.may_undef = true;
                    self.mark_range(*r, o)
                }
                _ => self.mark_overdefined(),
            };
        }
        if *self == Lattice::Unknown {
            *self = rhs.clone();
            return true;
        }
        match self {
            Lattice::Const(c) => {
                if matches!(rhs, Lattice::Const(d) if d == c) || *rhs == Lattice::Undef {
                    return false;
                }
                self.mark_overdefined();
                true
            }
            Lattice::NotConst(c) => {
                if matches!(rhs, Lattice::NotConst(d) if d == c) {
                    return false;
                }
                self.mark_overdefined();
                true
            }
            Lattice::Range { r, undef, .. } => {
                if *rhs == Lattice::Undef {
                    let old = *undef;
                    *undef = true;
                    return !old;
                }
                let l = *r;
                let new = l.union(&rhs.as_range(l.width(), true));
                o.may_undef = matches!(rhs, Lattice::Range { undef: true, .. });
                self.mark_range(new, o)
            }
            _ => unreachable!("handled above"),
        }
    }

    /// LLVM's `getCompare`: the constant `self pred other` is, if one.
    fn compare(&self, op: &Op, other: &Lattice) -> Option<Constant> {
        if self.is_unknown_or_undef() || other.is_unknown_or_undef() {
            return None;
        }
        if let (Lattice::Const(a), Lattice::Const(b)) = (self, other) {
            return match op {
                Op::ICmp(p, _) => fold::icmp(*p, a, b),
                Op::FCmp(p, _) => fold::fcmp(*p, a, b),
                _ => None,
            };
        }
        let Op::ICmp(pred, _) = op else { return None };
        if matches!(pred, IPred::Eq | IPred::Ne) {
            let hit = matches!((self, other), (Lattice::NotConst(a), Lattice::Const(b)) | (Lattice::Const(a), Lattice::NotConst(b)) if a == b);
            if hit {
                return Some(Constant::bool(*pred == IPred::Ne));
            }
        }
        if !self.is_range(true) || !other.is_range(true) {
            return None;
        }
        let (a, b) = (self.get_range().expect("a range"), other.get_range().expect("a range"));
        if a.icmp(*pred, b) {
            return Some(Constant::bool(true));
        }
        if a.icmp(pred.inverse(), b) {
            return Some(Constant::bool(false));
        }
        None
    }
}

// ---------------------------------------------------------------- predicate info

/// A value known more of on an edge (LLVM's `PredicateBranch` / `PredicateSwitch`).
struct Pred {
    from: BlockId,
    to: BlockId,
    /// The branch's condition (part of it), or the switch's value.
    cond: Value,
    true_edge: bool,
    case: Option<Constant>,
    /// What the copy copies, as LLVM's `RenamedOp` has it.
    renamed: Value,
}

/// A use or a copy, in the order the renaming walks them (LLVM's `ValueDFS`).
struct Dfs {
    din: u32,
    dout: u32,
    /// 0 first, 1 middle, 2 last
    local: u8,
    /// a use: its instruction and operand
    use_: Option<(InstId, usize)>,
    pred: Option<usize>,
}

/// The dominator tree's depth-first numbers (LLVM's `updateDFSNumbers`).
fn dfs_numbers(f: &Function, dt: &DomTree) -> Vec<(u32, u32)> {
    let mut children: Vec<Vec<BlockId>> = vec![Vec::new(); f.blocks.len()];
    for &b in dt.rpo() {
        if let Some(d) = dt.idom(b) {
            children[d.0 as usize].push(b);
        }
    }
    let mut num = vec![(0u32, 0u32); f.blocks.len()];
    let Some(entry) = f.entry() else { return num };
    let mut n = 0;
    let mut stack: Vec<(BlockId, usize)> = vec![(entry, 0)];
    num[entry.0 as usize].0 = n;
    n += 1;
    while let Some((b, k)) = stack.last_mut() {
        let b = *b;
        if let Some(&c) = children[b.0 as usize].get(*k) {
            *k += 1;
            num[c.0 as usize].0 = n;
            n += 1;
            stack.push((c, 0));
        } else {
            num[b.0 as usize].1 = n;
            n += 1;
            stack.pop();
        }
    }
    num
}

fn is_struct(ty: &Type) -> bool {
    matches!(ty, Type::Struct { .. } | Type::Named(_))
}

fn callee(inst: &Inst) -> Option<&str> {
    match (&inst.op, inst.args.first()) {
        (Op::Call(_) | Op::Invoke { .. }, Some(Value::Const(Constant { kind: ConstKind::Global(n), .. }))) => Some(n),
        _ => None,
    }
}

/// Each instruction's and parameter's uses, the latest made first (LLVM's use lists, as
/// parsed): instructions by id, then parameters.
fn all_uses(f: &Function) -> Vec<Vec<(InstId, usize)>> {
    let mut out: Vec<Vec<(InstId, usize)>> = vec![Vec::new(); f.insts.len() + f.params.len()];
    for (_, i) in f.walk() {
        for (n, a) in f.inst(i).args.iter().enumerate() {
            if let Some(k) = use_slot(f.insts.len(), a) {
                out[k].push((i, n));
            }
        }
    }
    for l in &mut out {
        l.reverse();
    }
    out
}

/// Where `v`'s uses are in [`all_uses`] of a function of `n` instructions.
fn use_slot(n: usize, v: &Value) -> Option<usize> {
    match v {
        Value::Inst(i) => Some(i.0 as usize),
        Value::Arg(a) => Some(n + *a as usize),
        Value::Const(_) => None,
    }
}

/// `a and b` / `a or b` of `i1`s, as `and` / `or` or `select` (LLVM's `m_LogicalAnd` /
/// `m_LogicalOr`).
fn logical(f: &Function, v: &Value, and: bool) -> Option<(Value, Value)> {
    let i = f.inst(v.as_inst()?);
    if !matches!(i.ty.scalar(), Type::Int(1)) {
        return None;
    }
    match &i.op {
        Op::Bin(BinOp::And, _) if and => Some((i.args[0].clone(), i.args[1].clone())),
        Op::Bin(BinOp::Or, _) if !and => Some((i.args[0].clone(), i.args[1].clone())),
        Op::Select(_) => {
            let c = i.args[if and { 2 } else { 1 }].as_const().and_then(int_of)?;
            (c.1 == u128::from(!and)).then(|| (i.args[0].clone(), i.args[if and { 1 } else { 2 }].clone()))
        }
        _ => None,
    }
}

/// `trunc nuw x to i1`: `x`.
fn nuw_trunc(f: &Function, v: &Value) -> Option<Value> {
    let i = f.inst(v.as_inst()?);
    match &i.op {
        Op::Cast(CastOp::Trunc, fl) if fl.int.nuw => Some(i.args[0].clone()),
        _ => None,
    }
}

/// LLVM's `PredicateInfo`: the copies made, each with what it knows.
fn predicate_info(f: &mut Function, dt: &DomTree, names: &mut BTreeSet<String>) -> BTreeMap<InstId, Pred> {
    let uses = all_uses(f);
    let n_insts = f.insts.len();
    let num_uses = |_: &Function, v: &Value| use_slot(n_insts, v).map_or(0, |k| uses[k].len());
    let rename = |f: &Function, v: &Value| matches!(v, Value::Inst(_) | Value::Arg(_)) && num_uses(f, v) != 1;
    let mut block_of: Vec<Option<BlockId>> = vec![None; f.insts.len()];
    let mut pos: Vec<usize> = vec![0; f.insts.len()];
    for &b in &f.layout {
        for (k, &i) in f.block(b).insts.iter().enumerate() {
            block_of[i.0 as usize] = Some(b);
            pos[i.0 as usize] = k;
        }
    }
    let mut preds: Vec<Pred> = Vec::new();
    // each value to rename, in order, with its predicates
    let mut ops: Vec<(Value, Vec<usize>)> = Vec::new();
    let mut index: BTreeMap<Key, usize> = BTreeMap::new();
    let mut add = |ops: &mut Vec<(Value, Vec<usize>)>, v: Value, p: usize| {
        let k = key(&v).expect("an instruction or a parameter");
        match index.get(&k) {
            Some(&n) => ops[n].1.push(p),
            None => {
                index.insert(k, ops.len());
                ops.push((v, vec![p]));
            }
        }
    };
    for &b in &f.layout.clone() {
        if !dt.is_reachable(b) {
            continue;
        }
        let Some(t) = f.terminator(b) else { continue };
        let inst = f.inst(t).clone();
        match &inst.op {
            Op::CondBr(t1, t2) if t1 != t2 => {
                for (succ, taken) in [(*t1, true), (*t2, false)] {
                    if succ == b {
                        continue;
                    }
                    let mut work = vec![inst.args[0].clone()];
                    let mut seen: Vec<Value> = Vec::new();
                    while let Some(cond) = work.pop() {
                        if seen.contains(&cond) {
                            continue;
                        }
                        seen.push(cond.clone());
                        if seen.len() > 8 {
                            break;
                        }
                        if let Some((a, c)) = logical(f, &cond, taken) {
                            work.push(c);
                            work.push(a);
                        }
                        let mut values = vec![cond.clone()];
                        if let Some(ci) = cond.as_inst()
                            && matches!(f.inst(ci).op, Op::ICmp(..) | Op::FCmp(..))
                        {
                            let (a0, a1) = (f.inst(ci).args[0].clone(), f.inst(ci).args[1].clone());
                            if a0 != a1 {
                                values.push(a0);
                                values.push(a1);
                            }
                        } else if let Some(x) = nuw_trunc(f, &cond) {
                            values.push(x);
                        }
                        for v in values {
                            if rename(f, &v) {
                                preds.push(Pred { from: b, to: succ, cond: cond.clone(), true_edge: taken, case: None, renamed: v.clone() });
                                add(&mut ops, v, preds.len() - 1);
                            }
                        }
                    }
                }
            }
            Op::Switch { cases, .. } => {
                let v = inst.args[0].clone();
                if !matches!(v, Value::Inst(_) | Value::Arg(_)) || num_uses(f, &v) == 1 {
                    continue;
                }
                let succs = f.successors(b);
                for (c, target) in cases {
                    if succs.iter().filter(|&&s| s == *target).count() == 1 {
                        preds.push(Pred { from: b, to: *target, cond: v.clone(), true_edge: true, case: Some(c.clone()), renamed: v.clone() });
                        add(&mut ops, v.clone(), preds.len() - 1);
                    }
                }
            }
            _ => {}
        }
    }
    let num = dfs_numbers(f, dt);
    let single_pred = |b: BlockId| dt.preds(b).len() == 1;
    let mut copies: BTreeMap<InstId, usize> = BTreeMap::new();
    for (op, infos) in &ops {
        let mut counter = 0;
        let mut ordered: Vec<Dfs> = Vec::new();
        for &p in infos {
            let pr = &preds[p];
            let (b, local) = if single_pred(pr.to) { (pr.to, 0) } else { (pr.from, 2) };
            let (din, dout) = num[b.0 as usize];
            ordered.push(Dfs { din, dout, local, use_: None, pred: Some(p) });
        }
        for &(u, n) in use_slot(n_insts, op).map_or(&[][..], |k| &uses[k][..]) {
            let inst = f.inst(u);
            if callee(inst).is_some_and(|c| c.starts_with("llvm.lifetime.")) {
                continue;
            }
            let Some(ub) = block_of[u.0 as usize] else { continue };
            let (b, local) = match &inst.op {
                Op::Phi { blocks, .. } => (blocks[n], 2),
                _ => (ub, 1),
            };
            if !dt.is_reachable(b) {
                continue;
            }
            let (din, dout) = num[b.0 as usize];
            ordered.push(Dfs { din, dout, local, use_: Some((u, n)), pred: None });
        }
        let edge_of = |d: &Dfs, f: &Function| -> (BlockId, BlockId) {
            match d.use_ {
                Some((u, n)) => {
                    let ub = block_of[u.0 as usize].expect("in a block");
                    let Op::Phi { blocks, .. } = &f.inst(u).op else { unreachable!("a phi") };
                    (blocks[n], ub)
                }
                None => {
                    let p = &preds[d.pred.expect("a def")];
                    (p.from, p.to)
                }
            }
        };
        ordered.sort_by(|a, b| {
            if a.din != b.din {
                return a.din.cmp(&b.din);
            }
            if a.local != b.local {
                return a.local.cmp(&b.local);
            }
            match a.local {
                2 => {
                    let (ea, eb) = (edge_of(a, f), edge_of(b, f));
                    (num[ea.1 .0 as usize].0, a.use_.is_some()).cmp(&(num[eb.1 .0 as usize].0, b.use_.is_some()))
                }
                1 => pos[a.use_.expect("a use").0 .0 as usize].cmp(&pos[b.use_.expect("a use").0 .0 as usize]),
                _ => Ord::Equal,
            }
        });
        let mut stack: Vec<(usize, Option<InstId>)> = Vec::new();
        for (k, vd) in ordered.iter().enumerate() {
            // pop what is out of scope
            while let Some(&(top, _)) = stack.last() {
                let t = &ordered[top];
                let in_scope = if t.local == 2 {
                    let tp = &preds[t.pred.expect("a def")];
                    match vd.use_ {
                        None => vd.local == 2 && {
                            let vp = &preds[vd.pred.expect("a def")];
                            (tp.from, tp.to) == (vp.from, vp.to)
                        },
                        Some((u, n)) => match &f.inst(u).op {
                            // a `phi` at the edge's end, of it, the edge dominates (LLVM's
                            // `DominatorTree::dominates(BasicBlockEdge, Use)`)
                            Op::Phi { blocks, .. } => {
                                blocks[n] == tp.from
                                    && (block_of[u.0 as usize] == Some(tp.to) || edge_dominates(dt, tp.from, tp.to, blocks[n]))
                            }
                            _ => false,
                        },
                    }
                } else {
                    vd.din >= t.din && vd.dout <= t.dout
                };
                if in_scope {
                    break;
                }
                stack.pop();
            }
            if vd.pred.is_some() {
                stack.push((k, None));
                continue;
            }
            if stack.is_empty() {
                continue;
            }
            if stack.last().expect("not empty").1.is_none() {
                // LLVM's `materializeStack`
                let start = stack.iter().rposition(|e| e.1.is_some()).map_or(0, |p| p + 1);
                let renamed = if start == 0 { op.clone() } else { Value::Inst(stack[start - 1].1.expect("made")) };
                for s in start..stack.len() {
                    let from = if s == 0 { op.clone() } else { Value::Inst(stack[s - 1].1.expect("made")) };
                    let p = ordered[stack[s].0].pred.expect("a def");
                    preds[p].renamed = renamed.clone();
                    let base = match &from {
                        Value::Inst(i) => f.inst(*i).name.clone().unwrap_or_default(),
                        Value::Arg(a) => f.params[*a as usize].name.clone().unwrap_or_default(),
                        Value::Const(_) => String::new(),
                    };
                    let name = f.unique_name(&format!("{base}.{counter}"), names);
                    counter += 1;
                    let ty = f.value_type(&from);
                    let copy = f.new_inst(Inst { op: Op::Cast(CastOp::BitCast, Flags::default()), ty, args: vec![from], name: Some(name) });
                    let from_b = preds[p].from;
                    let at = f.block(from_b).insts.len() - 1;
                    f.block_mut(from_b).insts.insert(at, copy);
                    copies.insert(copy, p);
                    stack[s].1 = Some(copy);
                }
            }
            let def = stack.last().expect("not empty").1.expect("made");
            let (u, n) = vd.use_.expect("a use");
            f.inst_mut(u).args[n] = Value::Inst(def);
        }
    }
    let mut out = BTreeMap::new();
    let mut slots: Vec<Option<Pred>> = preds.into_iter().map(Some).collect();
    for (c, p) in copies {
        // each predicate has one copy
        if let Some(pr) = slots[p].take() {
            out.insert(c, pr);
        }
    }
    out
}

/// Whether the edge `from -> to` dominates a use in `b` (LLVM's `dominates(BasicBlockEdge,
/// BasicBlock)`).
fn edge_dominates(dt: &DomTree, from: BlockId, to: BlockId, b: BlockId) -> bool {
    if !dt.dominates(to, b) {
        return false;
    }
    let preds = dt.preds(to);
    if preds.len() == 1 {
        return true;
    }
    let mut dup = 0;
    for &p in preds {
        if p == from {
            dup += 1;
            if dup > 1 {
                return false;
            }
            continue;
        }
        if !dt.dominates(to, p) {
            return false;
        }
    }
    true
}

// ---------------------------------------------------------------- the solver

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    I(u32),
    A(u32),
    /// the function itself (its result)
    F,
}

fn key(v: &Value) -> Option<Key> {
    match v {
        Value::Inst(i) => Some(Key::I(i.0)),
        Value::Arg(a) => Some(Key::A(*a)),
        Value::Const(_) => None,
    }
}

struct Solver<'s> {
    f: &'s Function,
    m: &'s Module,
    layout: &'s Layout,
    copies: &'s BTreeMap<InstId, Pred>,
    dt: &'s DomTree,
    insts: Vec<Lattice>,
    args: Vec<Lattice>,
    /// The function's result, if tracked.
    ret: Option<Lattice>,
    executable: Vec<bool>,
    visited: Vec<bool>,
    feasible: BTreeSet<(BlockId, BlockId)>,
    inst_work: Vec<InstId>,
    in_work: Vec<bool>,
    bb_work: Vec<BlockId>,
    cur: Option<InstId>,
    users: BTreeMap<Key, Vec<InstId>>,
    additional: BTreeMap<Key, Vec<InstId>>,
    block_of: Vec<Option<BlockId>>,
    pos: Vec<usize>,
}

impl<'s> Solver<'s> {
    fn new(f: &'s Function, m: &'s Module, layout: &'s Layout, copies: &'s BTreeMap<InstId, Pred>, dt: &'s DomTree) -> Solver<'s> {
        let mut users: BTreeMap<Key, Vec<InstId>> = BTreeMap::new();
        let mut block_of = vec![None; f.insts.len()];
        let mut pos = vec![0; f.insts.len()];
        for &b in &f.layout {
            for (k, &i) in f.block(b).insts.iter().enumerate() {
                block_of[i.0 as usize] = Some(b);
                pos[i.0 as usize] = k;
            }
        }
        for (_, i) in f.walk() {
            for a in &f.inst(i).args {
                let k = match a {
                    Value::Const(Constant { kind: ConstKind::Global(n), .. }) if *n == f.name => Some(Key::F),
                    v => key(v),
                };
                if let Some(k) = k {
                    users.entry(k).or_default().push(i);
                }
            }
        }
        for l in users.values_mut() {
            l.reverse();
        }
        let tracked = exact_definition(f) && !f.ret.is_void() && !is_struct(&f.ret);
        Solver {
            f,
            m,
            layout,
            copies,
            dt,
            insts: vec![Lattice::Unknown; f.insts.len()],
            args: vec![Lattice::Unknown; f.params.len()],
            ret: tracked.then_some(Lattice::Unknown),
            executable: vec![false; f.blocks.len()],
            visited: vec![false; f.blocks.len()],
            feasible: BTreeSet::new(),
            inst_work: Vec::new(),
            in_work: vec![false; f.insts.len()],
            bb_work: Vec::new(),
            cur: None,
            users,
            additional: BTreeMap::new(),
            block_of,
            pos,
        }
    }

    fn state(&self, v: &Value) -> Lattice {
        match v {
            Value::Inst(i) => self.insts[i.0 as usize].clone(),
            Value::Arg(a) => self.args[*a as usize].clone(),
            Value::Const(c) => Lattice::of_const(c),
        }
    }

    fn slot(&mut self, k: Key) -> &mut Lattice {
        match k {
            Key::I(i) => &mut self.insts[i as usize],
            Key::A(a) => &mut self.args[a as usize],
            Key::F => self.ret.as_mut().expect("tracked"),
        }
    }

    fn push(&mut self, i: InstId) {
        let Some(b) = self.block_of[i.0 as usize] else { return };
        if let Some(c) = self.cur
            && self.block_of[c.0 as usize] == Some(b)
            && self.pos[c.0 as usize] < self.pos[i.0 as usize]
        {
            return;
        }
        if self.visited[b.0 as usize] && !self.in_work[i.0 as usize] {
            self.in_work[i.0 as usize] = true;
            self.inst_work.push(i);
        }
    }

    fn push_users(&mut self, k: Key) {
        let mut list = self.users.get(&k).cloned().unwrap_or_default();
        list.extend(self.additional.get(&k).cloned().unwrap_or_default());
        for u in list {
            self.push(u);
        }
    }

    fn mark_overdefined(&mut self, k: Key) -> bool {
        let changed = self.slot(k).mark_overdefined();
        if changed {
            self.push_users(k);
        }
        changed
    }

    fn mark_constant(&mut self, k: Key, c: &Constant) {
        if self.slot(k).mark_constant(c, false) {
            self.push_users(k);
        }
    }

    fn merge(&mut self, k: Key, v: &Lattice, o: Merge) -> bool {
        let changed = self.slot(k).merge_in(v, o);
        if changed {
            self.push_users(k);
        }
        changed
    }

    fn mark_block(&mut self, b: BlockId) -> bool {
        if self.executable[b.0 as usize] {
            return false;
        }
        self.executable[b.0 as usize] = true;
        self.bb_work.push(b);
        true
    }

    fn mark_edge(&mut self, from: BlockId, to: BlockId) {
        if !self.feasible.insert((from, to)) {
            return;
        }
        if !self.mark_block(to) {
            for p in phis(self.f, to) {
                self.push(p);
            }
        }
    }

    fn solve(&mut self) {
        while !self.bb_work.is_empty() || !self.inst_work.is_empty() {
            while let Some(i) = self.inst_work.pop() {
                self.in_work[i.0 as usize] = false;
                self.visit(i);
            }
            while let Some(b) = self.bb_work.pop() {
                self.visited[b.0 as usize] = true;
                for &i in &self.f.block(b).insts {
                    self.cur = Some(i);
                    self.visit(i);
                }
                self.cur = None;
            }
        }
    }

    fn resolved_undefs(&mut self) -> bool {
        let mut changed = false;
        for &b in &self.f.layout {
            if !self.executable[b.0 as usize] {
                continue;
            }
            for &i in &self.f.block(b).insts {
                let inst = self.f.inst(i);
                if inst.ty.is_void() {
                    continue;
                }
                if is_struct(&inst.ty) {
                    if matches!(inst.op, Op::ExtractValue(_) | Op::InsertValue(_)) {
                        continue;
                    }
                    if self.insts[i.0 as usize] == Lattice::Unknown {
                        self.mark_overdefined(Key::I(i.0));
                        changed = true;
                    }
                    continue;
                }
                if self.insts[i.0 as usize] != Lattice::Unknown {
                    continue;
                }
                if self.ret.is_some() && callee(inst) == Some(self.f.name.as_str()) {
                    continue;
                }
                if matches!(inst.op, Op::Load { .. }) {
                    continue;
                }
                self.mark_overdefined(Key::I(i.0));
                changed = true;
            }
        }
        changed
    }

    fn visit(&mut self, i: InstId) {
        let f = self.f;
        let inst = f.inst(i);
        let k = Key::I(i.0);
        // integers of more than 128 bits: no constant, no range is known of them
        if wide(f, inst) && !inst.op.is_terminator() {
            self.mark_overdefined(k);
            return;
        }
        match &inst.op {
            Op::Phi { .. } => self.visit_phi(i),
            Op::Ret => self.visit_ret(i),
            Op::Br(_) | Op::CondBr(..) | Op::Switch { .. } | Op::IndirectBr(_) | Op::CatchRet(_) | Op::CleanupRet(_) => self.visit_terminator(i),
            Op::CatchSwitch { .. } => {
                self.mark_overdefined(Key::I(i.0));
                self.visit_terminator(i);
            }
            Op::Invoke { .. } => {
                self.visit_call(i);
                self.visit_terminator(i);
            }
            Op::Cast(..) => self.visit_cast(i),
            Op::Select(_) => self.visit_select(i),
            Op::FNeg(_) => {
                let v0 = self.state(&inst.args[0]);
                if self.insts[i.0 as usize] == Lattice::Over {
                    self.mark_overdefined(k);
                    return;
                }
                if v0.is_unknown_or_undef() {
                    return;
                }
                if v0.is_constant()
                    && let Some(c) = v0.constant(&inst.ty).and_then(|c| fold::fneg(&c))
                {
                    self.mark_constant(k, &c);
                    return;
                }
                self.mark_overdefined(k);
            }
            Op::Freeze => {
                if is_struct(&inst.ty) {
                    self.mark_overdefined(k);
                    return;
                }
                let v0 = self.state(&inst.args[0]);
                if self.insts[i.0 as usize] == Lattice::Over {
                    self.mark_overdefined(k);
                    return;
                }
                if v0.is_unknown_or_undef() {
                    return;
                }
                if v0.is_constant()
                    && let Some(c) = v0.constant(&inst.ty)
                    && !has_undef(&c)
                {
                    self.mark_constant(k, &c);
                    return;
                }
                self.mark_overdefined(k);
            }
            Op::Bin(..) => self.visit_bin(i),
            Op::ICmp(..) | Op::FCmp(..) => self.visit_cmp(i),
            Op::Gep { flags, .. } => {
                if self.insts[i.0 as usize] == Lattice::Over {
                    self.mark_overdefined(k);
                    return;
                }
                let ptr = self.state(&inst.args[0]);
                if ptr.is_unknown_or_undef() {
                    return;
                }
                if matches!(&ptr, Lattice::NotConst(c) if matches!(c.kind, ConstKind::Null | ConstKind::Zero)) {
                    if flags.nuw || (flags.inbounds && address_space(&inst.ty) == 0) {
                        let null = Constant::null(address_space(&inst.ty));
                        if self.slot(k).mark_not_constant(&null) {
                            self.push_users(k);
                        }
                        return;
                    }
                    self.mark_overdefined(k);
                    return;
                }
                // all constants: the constant expression (LLVM's `ConstantFoldInstOperands`,
                // `SymbolicallyEvaluateGEP`)
                let mut ops = Vec::new();
                for a in &inst.args {
                    let s = self.state(a);
                    if s.is_unknown_or_undef() {
                        return;
                    }
                    match s.constant(&f.value_type(a)) {
                        Some(c) if s.is_constant() => ops.push(c),
                        _ => {
                            self.mark_overdefined(k);
                            return;
                        }
                    }
                }
                let Op::Gep { elem, .. } = &inst.op else { unreachable!() };
                // no constant getelementptr of a scalable type (`isSupportedGetElementPtr`)
                if elem.is_scalable() {
                    self.mark_overdefined(k);
                    return;
                }
                let base = ops.remove(0);
                let c = Constant { ty: inst.ty.clone(), kind: ConstKind::Expr(alloc::boxed::Box::new(crate::ir::ConstExpr::Gep { flags: *flags, elem: elem.clone(), base, indices: ops })) };
                let c = canonical(self.m, self.layout, &c).unwrap_or(c);
                self.mark_constant(k, &c);
            }
            Op::Alloca { addrspace, .. } => {
                if *addrspace == 0 {
                    if self.slot(k).mark_not_constant(&Constant::null(0)) {
                        self.push_users(k);
                    }
                    return;
                }
                self.mark_overdefined(k);
            }
            Op::Store { .. } | Op::Unreachable | Op::Resume | Op::Fence(_) => {}
            Op::Load { volatile, .. } => {
                if is_struct(&inst.ty) || *volatile || self.insts[i.0 as usize] == Lattice::Over {
                    self.mark_overdefined(k);
                    return;
                }
                let p = self.state(&inst.args[0]);
                if p.is_unknown_or_undef() {
                    return;
                }
                if p.is_constant() {
                    let c = p.constant(&f.value_type(&inst.args[0])).expect("a constant");
                    if matches!(c.kind, ConstKind::Null | ConstKind::Zero) {
                        if address_space(&c.ty) != 0 {
                            self.mark_overdefined(k);
                        }
                        return;
                    }
                    if let Some(v) = self.load_constant(&c, &inst.ty) {
                        self.mark_constant(k, &v);
                        return;
                    }
                }
                self.merge(k, &Lattice::Over, Merge::default());
            }
            Op::Call(_) => self.visit_call(i),
            _ => {
                self.mark_overdefined(k);
            }
        }
    }

    /// LLVM's `ConstantFoldLoadFromConstPtr`, of a `constant` global's whole initializer.
    fn load_constant(&self, p: &Constant, ty: &Type) -> Option<Constant> {
        let ConstKind::Global(n) = &p.kind else { return None };
        let g = self.m.global(n)?;
        let linkage_ok = g.linkage.as_deref().is_none_or(|l| matches!(l, "internal" | "private"));
        if !g.constant || !linkage_ok || g.ty != *ty {
            return None;
        }
        let init = g.init.as_ref()?;
        if matches!(init.kind, ConstKind::Zero) && ty.is_int() {
            return Some(Constant::int(ty.int_bits().expect("an integer"), 0));
        }
        (init.ty == *ty && matches!(init.kind, ConstKind::Int(_) | ConstKind::Float(_) | ConstKind::Null)).then(|| init.clone())
    }

    fn visit_phi(&mut self, i: InstId) {
        let inst = self.f.inst(i);
        let k = Key::I(i.0);
        if inst.args.len() > 64 {
            self.mark_overdefined(k);
            return;
        }
        if self.insts[i.0 as usize] == Lattice::Over || is_struct(&inst.ty) {
            self.mark_overdefined(k);
            return;
        }
        let Op::Phi { blocks, .. } = &inst.op else { return };
        let b = self.block_of[i.0 as usize].expect("in a block");
        let feasible: Vec<usize> = (0..blocks.len()).filter(|&n| self.feasible.contains(&(blocks[n], b))).collect();
        let mut st = self.insts[i.0 as usize].clone();
        for &n in &feasible {
            let iv = self.state(&inst.args[n]);
            st.merge_in(&iv, Merge::default());
            if st == Lattice::Over {
                break;
            }
        }
        self.merge(k, &st, Merge::widen(feasible.len() as u32 + 1));
        let slot = &mut self.insts[i.0 as usize];
        let e = (feasible.len() as u32).max(slot.ext());
        slot.set_ext(e);
    }

    fn visit_ret(&mut self, i: InstId) {
        let inst = self.f.inst(i);
        let Some(v) = inst.args.first() else { return };
        if self.ret.is_some() && !is_struct(&self.f.ret) {
            let s = self.state(v);
            self.merge(Key::F, &s, Merge::default());
        }
    }

    fn visit_terminator(&mut self, i: InstId) {
        let inst = self.f.inst(i);
        let b = self.block_of[i.0 as usize].expect("in a block");
        let succs = inst.op.successors();
        let mut ok = vec![false; succs.len()];
        match &inst.op {
            Op::Br(_) => ok[0] = true,
            Op::CondBr(..) => {
                let c = self.state(&inst.args[0]);
                match c.constant(&Type::I1).and_then(|c| int_of(&c)) {
                    Some((_, v)) => ok[usize::from(v == 0)] = true,
                    None => {
                        if !c.is_unknown_or_undef() {
                            ok[0] = true;
                            ok[1] = true;
                        }
                    }
                }
            }
            // (every successor of any other terminator)
            Op::Invoke { .. } | Op::CatchSwitch { .. } | Op::CatchRet(_) | Op::CleanupRet(_) => ok.iter_mut().for_each(|x| *x = true),
            // the block of a known address only (none if it is not one of them); every one
            // else, unless the address is unknown
            Op::IndirectBr(bs) => {
                let s = self.state(&inst.args[0]);
                match s.constant(&Type::PTR).map(|c| c.kind) {
                    Some(ConstKind::BlockAddress(func, name)) if func == self.f.name => {
                        if let Some(k) = bs.iter().position(|&x| self.f.block(x).name.as_deref() == Some(name.as_str())) {
                            ok[k] = true;
                        }
                    }
                    _ if !s.is_unknown_or_undef() => ok.iter_mut().for_each(|x| *x = true),
                    _ => {}
                }
            }
            Op::Switch { cases, .. } => {
                if cases.is_empty() {
                    ok[0] = true;
                } else {
                    let ty = self.f.value_type(&inst.args[0]);
                    let s = self.state(&inst.args[0]);
                    if let Some((_, v)) = s.constant(&ty).and_then(|c| int_of(&c)) {
                        let k = cases.iter().position(|(c, _)| int_of(c).map(|x| x.1) == Some(v)).map_or(0, |p| p + 1);
                        ok[k] = true;
                    } else if s.is_range(false) {
                        let r = *s.get_range().expect("a range");
                        let mut n = 0;
                        for (k, (c, _)) in cases.iter().enumerate() {
                            if int_of(c).is_some_and(|(_, v)| r.contains_value(v)) {
                                ok[k + 1] = true;
                                n += 1;
                            }
                        }
                        ok[0] = r.size_larger_than(n);
                    } else if !s.is_unknown_or_undef() {
                        ok.iter_mut().for_each(|x| *x = true);
                    }
                }
            }
            _ => {}
        }
        for (n, s) in succs.into_iter().enumerate() {
            if ok[n] {
                self.mark_edge(b, s);
            }
        }
    }

    /// A cast of a constant address (`ConstantFoldCastOperand`): `ptrtoint` of one a constant
    /// expression, `inttoptr` of that the address again where the integer holds a pointer.
    fn cast_expr(&self, op: CastOp, c: &Constant, ty: &Type) -> Option<Constant> {
        match (op, &c.kind) {
            (CastOp::PtrToInt, ConstKind::Global(_) | ConstKind::BlockAddress(..)) if ty.int_bits().is_some() => {
                Some(Constant { ty: ty.clone(), kind: ConstKind::Expr(alloc::boxed::Box::new(crate::ir::ConstExpr::Cast { op, v: c.clone() })) })
            }
            (CastOp::IntToPtr, ConstKind::Expr(e)) => match &**e {
                crate::ir::ConstExpr::Cast { op: CastOp::PtrToInt, v } if v.ty == *ty && c.ty.int_bits()? >= self.layout.bits(ty).ok()? => Some(v.clone()),
                _ => None,
            },
            _ => None,
        }
    }

    fn visit_cast(&mut self, i: InstId) {
        let inst = self.f.inst(i);
        let k = Key::I(i.0);
        if self.insts[i.0 as usize] == Lattice::Over {
            return;
        }
        let Op::Cast(op, fl) = &inst.op else { return };
        if let Some(p) = self.copies.get(&i) {
            self.handle_predicate(i, &inst.args[0], p);
            return;
        }
        let st = self.state(&inst.args[0]);
        if st.is_unknown_or_undef() {
            return;
        }
        let src = self.f.value_type(&inst.args[0]);
        if let Some(c) = st.constant(&src)
            && let Some(r) = fold::cast(*op, &c, &inst.ty).or_else(|| self.cast_expr(*op, &c, &inst.ty))
        {
            self.merge(k, &Lattice::of_const(&r), Merge::default());
            return;
        }
        if let (Some(sw), Some(dw)) = (src.int_bits(), inst.ty.int_bits())
            && *op != CastOp::BitCast
        {
            let r = st.as_range(sw, false);
            let res = match op {
                CastOp::Trunc => r.truncate(dw, fl.int.nuw, fl.int.nsw),
                CastOp::ZExt => r.zext(dw),
                CastOp::SExt => r.sext(dw),
                _ => Range::full(dw),
            };
            self.merge(k, &Lattice::range(res, false), Merge::default());
            return;
        }
        self.mark_overdefined(k);
    }

    fn handle_predicate(&mut self, i: InstId, copy_of: &Value, p: &Pred) {
        let k = Key::I(i.0);
        let cv = self.state(copy_of);
        let Some((pred, other)) = constraint(self.f, p) else {
            self.merge(k, &cv, Merge::default());
            return;
        };
        let ok = key(&other);
        if self.state(&other) == Lattice::Unknown {
            if let Some(ok) = ok {
                self.add_user(ok, i);
            }
            return;
        }
        let cond = self.state(&other);
        if cond.is_range(true) || cv.is_range(true) {
            let w = self.f.value_type(copy_of).int_bits().unwrap_or(64);
            let mut imposed = Range::full(w);
            if cond.is_range(true) {
                imposed = Range::allowed_icmp(pred, cond.get_range().expect("a range"));
            }
            let mut copy_cr = cv.as_range(w, true);
            if copy_cr.is_empty() {
                copy_cr = Range::full(w);
            }
            let mut new = imposed.intersect(&copy_cr);
            if !copy_cr.contains(&new) && copy_cr.single_missing().is_some() {
                new = copy_cr;
            }
            if let Some(ok) = ok {
                self.add_user(ok, i);
            }
            self.merge(k, &Lattice::range(new, false), Merge::default());
            return;
        }
        if pred == IPred::Eq && matches!(cond, Lattice::Const(_) | Lattice::NotConst(_)) {
            if let Some(ok) = ok {
                self.add_user(ok, i);
            }
            self.merge(k, &cond, Merge::default());
            return;
        }
        if pred == IPred::Ne
            && let Lattice::Const(c) = &cond
        {
            if let Some(ok) = ok {
                self.add_user(ok, i);
            }
            let mut n = Lattice::Unknown;
            n.mark_not_constant(c);
            self.merge(k, &n, Merge::default());
            return;
        }
        self.merge(k, &cv, Merge::default());
    }

    fn add_user(&mut self, k: Key, i: InstId) {
        let l = self.additional.entry(k).or_default();
        if !l.contains(&i) {
            l.push(i);
        }
    }

    fn visit_select(&mut self, i: InstId) {
        let inst = self.f.inst(i);
        let k = Key::I(i.0);
        if is_struct(&inst.ty) || self.insts[i.0 as usize] == Lattice::Over {
            self.mark_overdefined(k);
            return;
        }
        let c = self.state(&inst.args[0]);
        if c.is_unknown_or_undef() {
            return;
        }
        if let Some((_, v)) = c.constant(&self.f.value_type(&inst.args[0])).and_then(|c| int_of(&c)) {
            let s = self.state(&inst.args[if v == 0 { 2 } else { 1 }]);
            self.merge(k, &s, Merge::default());
            return;
        }
        let (t, fv) = (self.state(&inst.args[1]), self.state(&inst.args[2]));
        let st = &mut self.insts[i.0 as usize];
        let mut changed = st.merge_in(&t, Merge::default());
        changed |= st.merge_in(&fv, Merge::default());
        if changed {
            self.push_users(k);
        }
    }

    fn visit_bin(&mut self, i: InstId) {
        let f = self.f;
        let inst = f.inst(i);
        let k = Key::I(i.0);
        let Op::Bin(op, fl) = &inst.op else { return };
        let (v1, v2) = (self.state(&inst.args[0]), self.state(&inst.args[1]));
        if self.insts[i.0 as usize] == Lattice::Over {
            return;
        }
        if v1.is_unknown_or_undef() || v2.is_unknown_or_undef() {
            return;
        }
        if v1 == Lattice::Over && v2 == Lattice::Over {
            self.mark_overdefined(k);
            return;
        }
        if matches!(v1, Lattice::Const(_)) || matches!(v2, Lattice::Const(_)) {
            let sub = |s: &Lattice, v: &Value| if s.is_constant() { s.constant(&f.value_type(v)).map(Value::Const).unwrap_or_else(|| v.clone()) } else { v.clone() };
            let (a, b) = (sub(&v1, &inst.args[0]), sub(&v2, &inst.args[1]));
            let q = Query { f, dt: self.dt, at: i };
            if let Some(Value::Const(c)) = q.bin(*op, a, b, *fl, RECURSION) {
                let mut n = Lattice::Unknown;
                n.mark_constant(&c, true);
                self.merge(k, &n, Merge::default());
                return;
            }
        }
        let Some(w) = inst.ty.int_bits() else {
            self.mark_overdefined(k);
            return;
        };
        let (a, b) = (v1.as_range(w, false), v2.as_range(w, false));
        let r = a.binary(*op, &b, fl.int.nuw, fl.int.nsw);
        self.merge(k, &Lattice::range(r, false), Merge::default());
    }

    fn visit_cmp(&mut self, i: InstId) {
        let inst = self.f.inst(i);
        let k = Key::I(i.0);
        if self.insts[i.0 as usize] == Lattice::Over {
            self.mark_overdefined(k);
            return;
        }
        let (v1, v2) = (self.state(&inst.args[0]), self.state(&inst.args[1]));
        if let Some(c) = v1.compare(&inst.op, &v2) {
            let mut cv = Lattice::Unknown;
            cv.mark_constant(&c, false);
            self.merge(k, &cv, Merge::default());
            return;
        }
        if (v1.is_unknown_or_undef() || v2.is_unknown_or_undef()) && !self.insts[i.0 as usize].is_constant() {
            return;
        }
        self.mark_overdefined(k);
    }

    fn visit_call(&mut self, i: InstId) {
        let f = self.f;
        let inst = f.inst(i);
        let k = Key::I(i.0);
        let name = callee(inst);
        if let Some(n) = name
            && let Some(op) = range_intrinsic(n)
        {
            let mut ranges = Vec::new();
            for a in inst.call_args() {
                let s = self.state(a);
                if s.is_unknown_or_undef() {
                    return;
                }
                let w = f.value_type(a).int_bits().unwrap_or(1);
                ranges.push(s.as_range(w, false));
            }
            let r = intrinsic_range(op, &ranges);
            self.merge(k, &Lattice::range(r, false), Merge::default());
            return;
        }
        if name == Some(f.name.as_str())
            && let Some(ret) = self.ret.clone()
            && !is_struct(&inst.ty)
        {
            self.merge(k, &ret, Merge::widen(MAX_RANGE_EXTENSIONS));
            return;
        }
        // LLVM's `handleCallOverdefined`
        if inst.ty.is_void() {
            return;
        }
        if is_struct(&inst.ty) {
            self.mark_overdefined(k);
            return;
        }
        let md = match &inst.op {
            Op::Call(c) | Op::Invoke { call: c, .. } if inst.ty.is_ptr() && c.attrs.ret.0.iter().any(|a| matches!(a, Attr::Other(s) if s == "nonnull")) => {
                let mut n = Lattice::Unknown;
                n.mark_not_constant(&Constant::null(address_space(&inst.ty)));
                n
            }
            _ => Lattice::Over,
        };
        self.merge(k, &md, Merge::default());
    }
}

fn address_space(ty: &Type) -> u32 {
    match ty.scalar() {
        Type::Ptr(a) => *a,
        _ => 0,
    }
}

/// Whether a constant is or holds `undef` / `poison`.
fn has_undef(c: &Constant) -> bool {
    match &c.kind {
        ConstKind::Undef | ConstKind::Poison => true,
        ConstKind::Aggregate(es) => es.iter().any(has_undef),
        ConstKind::Splat(e) => has_undef(e),
        _ => false,
    }
}

/// Whether the function is the one that runs (LLVM's `hasExactDefinition`), and not `naked`.
fn exact_definition(f: &Function) -> bool {
    let exact = f.linkage.as_deref().is_none_or(|l| matches!(l, "internal" | "private" | "external"));
    exact && !f.suffix.iter().any(|s| s == "naked")
}

#[derive(Clone, Copy)]
enum RangeOp {
    UMin,
    UMax,
    SMin,
    SMax,
    Abs,
}

fn range_intrinsic(name: &str) -> Option<RangeOp> {
    let base = name.strip_prefix("llvm.")?;
    let op = base.split('.').next()?;
    Some(match op {
        "umin" => RangeOp::UMin,
        "umax" => RangeOp::UMax,
        "smin" => RangeOp::SMin,
        "smax" => RangeOp::SMax,
        "abs" => RangeOp::Abs,
        _ => return None,
    })
}

fn intrinsic_range(op: RangeOp, r: &[Range]) -> Range {
    let (a, b) = (r[0], r[1]);
    match op {
        RangeOp::Abs => a.abs(b.single_element() == Some(1)),
        RangeOp::UMax => a.umax_of(&b),
        RangeOp::UMin => a.umin_of(&b),
        RangeOp::SMax => a.smax_of(&b),
        RangeOp::SMin => a.smin_of(&b),
    }
}

/// LLVM's `PredicateBase::getConstraint`: the copy is `pred other`.
fn constraint(f: &Function, p: &Pred) -> Option<(IPred, Value)> {
    if let Some(c) = &p.case {
        return (p.cond == p.renamed).then(|| (IPred::Eq, Value::Const(c.clone())));
    }
    if p.cond == p.renamed {
        return Some((IPred::Eq, Value::Const(Constant::bool(p.true_edge))));
    }
    if nuw_trunc(f, &p.cond).is_some_and(|x| x == p.renamed) {
        let ty = f.value_type(&p.renamed);
        return Some((if p.true_edge { IPred::Ne } else { IPred::Eq }, Value::Const(zero_of(&ty))));
    }
    let ci = p.cond.as_inst()?;
    let inst = f.inst(ci);
    let Op::ICmp(pred, _) = inst.op else { return None };
    let (mut pr, other) = if inst.args[0] == p.renamed {
        (pred, inst.args[1].clone())
    } else if inst.args[1] == p.renamed {
        (pred.swapped(), inst.args[0].clone())
    } else {
        return None;
    };
    if !p.true_edge {
        pr = pr.inverse();
    }
    Some((pr, other))
}

fn zero_of(ty: &Type) -> Constant {
    match ty.int_bits() {
        Some(w) => Constant::int(w, 0),
        None => Constant::zero(ty.clone()),
    }
}

// ---------------------------------------------------------------- the pass

pub fn run(f: &mut Function, cx: &super::Context<'_>) -> bool {
    let (m, layout) = (cx.module, cx.layout);
    if f.is_declaration() {
        return false;
    }
    let dt = DomTree::of(f);
    let mut names = f.names();
    let copies = predicate_info(f, &dt, &mut names);
    let (insts, args, ret, executable, feasible) = {
        let mut s = Solver::new(f, m, layout, &copies, &dt);
        if let Some(e) = f.entry() {
            s.mark_block(e);
        }
        for (k, p) in f.params.iter().enumerate() {
            // getArgAttributeVL: what the parameter's attributes say
            let v = if is_struct(&p.ty) {
                Lattice::Over
            } else if let Some(r) = p.ty.int_bits().and_then(|w| attr_range(&p.attrs, w)) {
                Lattice::range(r, false)
            } else if p.ty.is_ptr() && p.attrs.0.iter().any(|a| matches!(a, Attr::Other(x) if x == "nonnull")) {
                let mut n = Lattice::Unknown;
                n.mark_not_constant(&Constant::null(address_space(&p.ty)));
                n
            } else {
                Lattice::Over
            };
            s.merge(Key::A(k as u32), &v, Merge::default());
        }
        loop {
            s.solve();
            if !s.resolved_undefs() {
                break;
            }
        }
        (s.insts, s.args, s.ret, s.executable, s.feasible)
    };
    let _ = args;
    let mut changed = false;
    let mut states = insts;
    let mut inserted: BTreeSet<InstId> = BTreeSet::new();
    let mut dead: Vec<BlockId> = Vec::new();
    let mut uses = Uses::of(f);
    for b in f.layout.clone() {
        if !executable[b.0 as usize] {
            dead.push(b);
            changed = true;
            continue;
        }
        for i in f.block(b).insts.clone() {
            if uses.is_dead(i) || f.inst(i).ty.is_void() {
                continue;
            }
            changed |= simplify_inst(f, &mut uses, b, i, &mut states, &mut inserted);
        }
    }
    // dead blocks: `unreachable` after their phis
    for &b in &dead {
        for s in f.successors(b) {
            remove_predecessor(f, s, b);
        }
        let first = f.block(b).insts.iter().position(|&i| !f.is_phi(i)).unwrap_or(f.block(b).insts.len());
        let tail = f.block_mut(b).insts.split_off(first);
        for i in tail {
            if !f.inst(i).ty.is_void() {
                let p = Value::Const(Constant::poison(f.inst(i).ty.clone()));
                uses.replace(f, i, &p);
            }
            uses.erase(f, i);
        }
        f.push(b, Inst { op: Op::Unreachable, ty: Type::Void, args: Vec::new(), name: None });
    }
    let mut unreachable_block: Option<BlockId> = None;
    for b in f.layout.clone() {
        changed |= remove_infeasible(f, b, &feasible, &mut unreachable_block, &mut names);
    }
    // (one whose address is taken stays, `unreachable`)
    let taken = if dead.is_empty() { Vec::new() } else { cx.addresses_taken(f) };
    let kept: Vec<BlockId> = dead.iter().copied().filter(|&b| f.block(b).name.as_ref().is_some_and(|n| taken.contains(n))).collect();
    dead.retain(|b| !kept.contains(b));
    for &b in &dead {
        for i in f.block(b).insts.clone() {
            if !f.inst(i).ty.is_void() {
                let p = Value::Const(Constant::poison(f.inst(i).ty.clone()));
                uses.replace(f, i, &p);
            }
            uses.erase(f, i);
        }
        f.block_mut(b).insts.clear();
        f.layout.retain(|&x| x != b);
    }
    // the copies go (the edges' removal changed uses behind `uses`' back)
    let mut uses = Uses::of(f);
    for &i in copies.keys() {
        if uses.is_dead(i) {
            continue;
        }
        let v = f.inst(i).args[0].clone();
        uses.replace(f, i, &v);
        uses.erase(f, i);
    }
    // the result's range
    if let Some(Lattice::Range { r, undef: false, .. }) = ret
        && r.single_element().is_none()
        && let Some(w) = f.ret.int_bits()
        && !f.ret_attrs.0.iter().any(|a| matches!(a, Attr::Other(s) if s.starts_with("range(")))
    {
        let s = |v: u128| crate::ir::sign_extend(v, w);
        f.ret_attrs.0.push(Attr::Other(format!("range(i{w} {}, {})", s(r.lower()), s(r.upper()))));
    } else if let Some(Lattice::NotConst(c)) = &ret
        && f.ret.is_ptr()
        && matches!(c.kind, ConstKind::Null | ConstKind::Zero)
        && !f.ret_attrs.0.iter().any(|a| matches!(a, Attr::Other(s) if s == "nonnull"))
    {
        f.ret_attrs.0.push(Attr::Other(String::from("nonnull")));
    }
    changed
}

/// The range of a `range(iW lo, hi)` attribute of `attrs`, of `w` bits.
fn attr_range(attrs: &crate::ir::ParamAttrs, w: u32) -> Option<Range> {
    let Some(Attr::Other(s)) = attrs.get("range") else {
        return None;
    };
    let (lo, hi) = s.strip_prefix("range(")?.strip_suffix(')')?.split_once(' ')?.1.split_once(',')?;
    let (lo, hi): (i128, i128) = (lo.trim().parse().ok()?, hi.trim().parse().ok()?);
    let t = |v: i128| crate::ir::truncate(v as u128, w);
    Some(Range::new(w, t(lo), t(hi)))
}

/// What the solver found of an operand (LLVM's `getRange` in SCCP).
fn range_of(f: &Function, v: &Value, states: &[Lattice], inserted: &BTreeSet<InstId>) -> Range {
    let w = f.value_type(v).scalar().int_bits().unwrap_or(1);
    match v {
        Value::Const(c) => const_range(c, w),
        Value::Inst(i) if inserted.contains(i) => Range::full(w),
        Value::Inst(i) => states[i.0 as usize].as_range(w, false),
        Value::Arg(_) => Range::full(w),
    }
}

/// LLVM's `simplifyInstsInBlock` on one instruction.
fn simplify_inst(f: &mut Function, uses: &mut Uses, b: BlockId, i: InstId, states: &mut [Lattice], inserted: &mut BTreeSet<InstId>) -> bool {
    let inst = f.inst(i).clone();
    if wide(f, &inst) {
        return false;
    }
    // tryToReplaceWithConstant
    let lv = if inserted.contains(&i) { Lattice::Over } else { states[i.0 as usize].clone() };
    let konst = if is_struct(&inst.ty) || lv.is_overdefined() {
        None
    } else if lv.is_constant() {
        lv.constant(&inst.ty)
    } else {
        Some(Constant::undef(inst.ty.clone()))
    };
    let musttail = matches!(&inst.op, Op::Call(c) if c.tail == Tail::MustTail);
    if let Some(c) = konst
        && !musttail
    {
        uses.replace(f, i, &Value::Const(c));
        if removable(&inst) {
            uses.erase(f, i);
        }
        return true;
    }
    if replace_signed(f, uses, b, i, states, inserted) {
        return true;
    }
    if refine(f, i, states, inserted) {
        return true;
    }
    if let Some(v) = simplify_with_ranges(f, uses, b, i, states, inserted) {
        uses.replace(f, i, &v);
        uses.erase(f, i);
        return true;
    }
    false
}

/// Whether `inst` is of or on integers of more than 128 bits (or vectors of them), which are not
/// all here.
fn wide(f: &Function, inst: &Inst) -> bool {
    let big = |t: &Type| t.scalar().int_bits().is_some_and(|w| w > 128);
    big(&inst.ty) || inst.args.iter().any(|a| big(&f.value_type(a)))
}

fn nonneg(f: &Function, v: &Value, states: &[Lattice], inserted: &BTreeSet<InstId>) -> bool {
    range_of(f, v, states, inserted).all_non_negative()
}

/// LLVM's `replaceSignedInst`.
fn replace_signed(f: &mut Function, uses: &mut Uses, b: BlockId, i: InstId, states: &[Lattice], inserted: &mut BTreeSet<InstId>) -> bool {
    let inst = f.inst(i).clone();
    let a = &inst.args;
    let new = match &inst.op {
        Op::Cast(op @ (CastOp::SExt | CastOp::SIToFP), _) => {
            if !inst.ty.scalar().is_int() && *op == CastOp::SExt || !nonneg(f, &a[0], states, inserted) {
                return false;
            }
            let nop = if *op == CastOp::SExt { CastOp::ZExt } else { CastOp::UIToFP };
            Inst { op: Op::Cast(nop, Flags { nneg: true, ..Flags::default() }), ty: inst.ty.clone(), args: vec![a[0].clone()], name: inst.name.clone() }
        }
        Op::Bin(BinOp::AShr, fl) => {
            if !nonneg(f, &a[0], states, inserted) {
                return false;
            }
            let mut nf = Flags::default();
            nf.int.exact = fl.int.exact;
            Inst { op: Op::Bin(BinOp::LShr, nf), ty: inst.ty.clone(), args: a.clone(), name: inst.name.clone() }
        }
        Op::Bin(op @ (BinOp::SDiv | BinOp::SRem), fl) => {
            if !nonneg(f, &a[0], states, inserted) || !nonneg(f, &a[1], states, inserted) {
                return false;
            }
            let mut nf = Flags::default();
            if *op == BinOp::SDiv {
                nf.int.exact = fl.int.exact;
            }
            let nop = if *op == BinOp::SDiv { BinOp::UDiv } else { BinOp::URem };
            Inst { op: Op::Bin(nop, nf), ty: inst.ty.clone(), args: a.clone(), name: inst.name.clone() }
        }
        _ => return false,
    };
    let ni = f.new_inst(new);
    let at = f.block(b).insts.iter().position(|&x| x == i).expect("in its block");
    f.block_mut(b).insts.insert(at, ni);
    uses.insert(f, ni, b);
    inserted.insert(ni);
    uses.replace(f, i, &Value::Inst(ni));
    uses.erase(f, i);
    true
}

/// LLVM's `refineInstruction`.
fn refine(f: &mut Function, i: InstId, states: &[Lattice], inserted: &BTreeSet<InstId>) -> bool {
    let inst = f.inst(i).clone();
    let a = &inst.args;
    match &inst.op {
        Op::Bin(op @ (BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Shl), fl) => {
            if fl.int.nuw && fl.int.nsw {
                return false;
            }
            if !inst.ty.is_int() {
                return false;
            }
            let ra = range_of(f, &a[0], states, inserted);
            let rb = range_of(f, &a[1], states, inserted);
            let mut nf = *fl;
            let mut changed = false;
            if !fl.int.nuw && Range::no_wrap_region(*op, &rb, true).contains(&ra) {
                nf.int.nuw = true;
                changed = true;
            }
            if !fl.int.nsw && Range::no_wrap_region(*op, &rb, false).contains(&ra) {
                nf.int.nsw = true;
                changed = true;
            }
            if changed {
                f.inst_mut(i).op = Op::Bin(*op, nf);
            }
            changed
        }
        Op::Cast(op @ (CastOp::ZExt | CastOp::UIToFP), fl) if !fl.nneg => {
            if !f.value_type(&a[0]).is_int() || !range_of(f, &a[0], states, inserted).all_non_negative() {
                return false;
            }
            let mut nf = *fl;
            nf.nneg = true;
            f.inst_mut(i).op = Op::Cast(*op, nf);
            true
        }
        Op::Cast(CastOp::Trunc, fl) => {
            if fl.int.nuw && fl.int.nsw || !inst.ty.is_int() {
                return false;
            }
            let r = range_of(f, &a[0], states, inserted);
            let dw = inst.ty.int_bits().expect("an integer");
            let mut nf = *fl;
            let mut changed = false;
            if !fl.int.nuw && r.active_bits() <= dw {
                nf.int.nuw = true;
                changed = true;
            }
            if !fl.int.nsw && r.min_signed_bits() <= dw {
                nf.int.nsw = true;
                changed = true;
            }
            if changed {
                f.inst_mut(i).op = Op::Cast(CastOp::Trunc, nf);
            }
            changed
        }
        Op::Gep { elem, flags } => {
            if flags.nuw || !(flags.inbounds || flags.nusw) {
                return false;
            }
            if !a[1..].iter().all(|v| f.value_type(v).is_int() && range_of(f, v, states, inserted).all_non_negative()) {
                return false;
            }
            let mut nf = *flags;
            nf.nuw = true;
            f.inst_mut(i).op = Op::Gep { elem: elem.clone(), flags: nf };
            true
        }
        _ => false,
    }
}

/// LLVM's `simplifyInstruction` in SCCP.
fn simplify_with_ranges(f: &mut Function, uses: &mut Uses, b: BlockId, i: InstId, states: &[Lattice], inserted: &mut BTreeSet<InstId>) -> Option<Value> {
    let inst = f.inst(i).clone();
    let a = &inst.args;
    match &inst.op {
        Op::Bin(BinOp::And, _) => {
            let (w, c) = a[1].as_const().and_then(int_of)?;
            // a mask of the low bits
            if c == 0 || (c & c.wrapping_add(1)) != 0 && c != crate::ir::truncate(u128::MAX, w) {
                return None;
            }
            (range_of(f, &a[0], states, inserted).umax() <= c).then(|| a[0].clone())
        }
        Op::ICmp(pred, _) => {
            let (w, rhs) = a[1].as_const().and_then(int_of)?;
            let lhs = a[0].clone();
            let li = lhs.as_inst()?;
            let linst = f.inst(li).clone();
            let one_use = uses.count(li) == 1;
            let (x, cr) = match &linst.op {
                Op::Bin(BinOp::Add, _) | Op::Bin(BinOp::Or, Flags { int: crate::ir::IntFlags { disjoint: true, .. }, .. }) if one_use => {
                    let (_, off) = linst.args[1].as_const().and_then(int_of)?;
                    (linst.args[0].clone(), Range::exact_icmp(*pred, w, rhs).sub(&Range::single(w, off)))
                }
                Op::Bin(BinOp::And, _) if one_use && matches!(pred, IPred::Eq | IPred::Ne) => {
                    let (_, msk) = linst.args[1].as_const().and_then(int_of)?;
                    // a negated power of two
                    let negm = msk.wrapping_neg() & crate::ir::truncate(u128::MAX, w);
                    if negm == 0 || negm & (negm - 1) != 0 || rhs.trailing_zeros().min(w) < msk.trailing_zeros().min(w) {
                        return None;
                    }
                    let r = Range::new(w, rhs, rhs.wrapping_sub(msk));
                    (linst.args[0].clone(), if *pred == IPred::Eq { r } else { r.inverse() })
                }
                _ => return None,
            };
            let lr = range_of(f, &x, states, inserted);
            if lr.is_full() {
                return None;
            }
            for cand in [cr.exact_intersect(&lr), cr.exact_union(&lr.inverse())] {
                let Some((p, c)) = cand.and_then(|r| r.equivalent_icmp()) else { continue };
                let ni = f.new_inst(Inst { op: Op::ICmp(p, false), ty: inst.ty.clone(), args: vec![x.clone(), Value::Const(Constant::int(w, c))], name: None });
                let at = f.block(b).insts.iter().position(|&y| y == i).expect("in its block");
                f.block_mut(b).insts.insert(at, ni);
                uses.insert(f, ni, b);
                inserted.insert(ni);
                return Some(Value::Inst(ni));
            }
            None
        }
        _ => None,
    }
}

/// LLVM's `removeNonFeasibleEdges` of one block.
fn remove_infeasible(f: &mut Function, b: BlockId, feasible: &BTreeSet<(BlockId, BlockId)>, unreachable: &mut Option<BlockId>, names: &mut BTreeSet<String>) -> bool {
    let succs = f.successors(b);
    let mut ok: Vec<BlockId> = Vec::new();
    let mut any_bad = false;
    for &s in &succs {
        if feasible.contains(&(b, s)) {
            if !ok.contains(&s) {
                ok.push(s);
            }
        } else {
            any_bad = true;
        }
    }
    if !any_bad {
        return false;
    }
    let t = f.terminator(b).expect("a terminator");
    match ok.len() {
        0 => {
            for s in succs {
                remove_predecessor(f, s, b);
            }
            f.remove(b, t);
            f.push(b, Inst { op: Op::Unreachable, ty: Type::Void, args: Vec::new(), name: None });
        }
        1 => {
            let only = ok[0];
            let mut seen = false;
            for s in succs {
                if s == only && !seen {
                    seen = true;
                    continue;
                }
                remove_predecessor(f, s, b);
            }
            f.remove(b, t);
            f.push(b, Inst { op: Op::Br(only), ty: Type::Void, args: Vec::new(), name: None });
        }
        _ => {
            let Op::Switch { default, .. } = f.inst(t).op.clone() else { return false };
            if !ok.contains(&default) {
                let ub = match *unreachable {
                    Some(u) => u,
                    None => {
                        let name = f.unique_name("default.unreachable", names);
                        let u = f.new_block(Some(name));
                        let at = f.layout.iter().position(|&x| x == default).expect("in the layout");
                        f.layout.insert(at, u);
                        f.push(u, Inst { op: Op::Unreachable, ty: Type::Void, args: Vec::new(), name: None });
                        *unreachable = Some(u);
                        u
                    }
                };
                remove_predecessor(f, default, b);
                if let Op::Switch { default: d, .. } = &mut f.inst_mut(t).op {
                    *d = ub;
                }
            }
            let mut k = 0;
            while let Op::Switch { cases, .. } = &f.inst(t).op {
                if k >= cases.len() {
                    break;
                }
                let s = cases[k].1;
                if ok.contains(&s) {
                    k += 1;
                    continue;
                }
                remove_predecessor(f, s, b);
                if let Op::Switch { cases, .. } = &mut f.inst_mut(t).op {
                    cases.swap_remove(k);
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::check;

    #[test]
    fn constants() {
        check("sccp", include_str!("../../tests/opt/sccp/constants.ll"), include_str!("../../tests/opt/sccp/constants.expected.ll"));
    }

    #[test]
    fn ranges() {
        check("sccp", include_str!("../../tests/opt/sccp/ranges.ll"), include_str!("../../tests/opt/sccp/ranges.expected.ll"));
    }

    #[test]
    fn parameter_ranges() {
        check("sccp", include_str!("../../tests/opt/sccp/params.ll"), include_str!("../../tests/opt/sccp/params.expected.ll"));
    }

    #[test]
    fn loops() {
        check("sccp", include_str!("../../tests/opt/sccp/loops.ll"), include_str!("../../tests/opt/sccp/loops.expected.ll"));
    }

    #[test]
    fn phi_of_edge() {
        check("sccp", include_str!("../../tests/opt/sccp/phiedge.ll"), include_str!("../../tests/opt/sccp/phiedge.expected.ll"));
    }

    #[test]
    fn constant_geps() {
        check("sccp", include_str!("../../tests/opt/sccp/constgep.ll"), include_str!("../../tests/opt/sccp/constgep.expected.ll"));
    }

    #[test]
    fn scalable_geps_not_folded() {
        check("sccp", include_str!("../../tests/opt/sccp/scalablegep.ll"), include_str!("../../tests/opt/sccp/scalablegep.expected.ll"));
    }

    #[test]
    fn misc() {
        check("sccp", include_str!("../../tests/opt/sccp/misc.ll"), include_str!("../../tests/opt/sccp/misc.expected.ll"));
    }

    #[test]
    fn branches() {
        check("sccp", include_str!("../../tests/opt/sccp/branches.ll"), include_str!("../../tests/opt/sccp/branches.expected.ll"));
    }

    /// Integers of more than 128 bits are not all here: neither SCCP nor InstCombine folds them or
    /// knows anything of their bits (`-1 lshr 33` of an i133 is not 2^95 - 1, nor is a trunc of
    /// one of 175 bits `nuw`).
    #[test]
    fn wide_integers_left_alone() {
        let src = "define i100 @f(i133 %a) {\n  %b = or i133 -1, %a\n  %c = lshr i133 %b, 33\n  %d = trunc i133 %c to i100\n  ret i100 %d\n}\n\ndefine i167 @g(i167 %a) {\n  %b = zext i167 %a to i577\n  %c = shl i577 %b, 8\n  %d = trunc i577 %c to i167\n  ret i167 %d\n}\n";
        for pass in ["sccp", "instcombine"] {
            let mut m = crate::ir::parse(src).unwrap();
            super::super::Passes::builtin().parse(pass).unwrap().run(&mut m, &moremath::ThreadSingle);
            let out = alloc::string::ToString::to_string(&m);
            assert!(!out.contains("39614081257132168796771975167") && !out.contains("trunc nuw") && !out.contains("trunc nsw"), "{pass}:\n{out}");
        }
    }

    #[test]
    fn half_casts() {
        check("sccp", include_str!("../../tests/opt/sccp/halfcast.ll"), include_str!("../../tests/opt/sccp/halfcast.expected.ll"));
    }

    #[test]
    fn funclets() {
        check("sccp", include_str!("../../tests/opt/sccp/funclet.ll"), include_str!("../../tests/opt/sccp/funclet.expected.ll"));
    }

    #[test]
    fn indirect_branches() {
        check("sccp", include_str!("../../tests/opt/sccp/indirectbr.ll"), include_str!("../../tests/opt/sccp/indirectbr.expected.ll"));
    }
}
